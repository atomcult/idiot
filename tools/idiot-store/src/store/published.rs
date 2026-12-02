//! The validation sets and confdb schemas an account has published, and
//! publishing a signed one: the dashboard's `/api/v2/validation-sets` and
//! `/api/v2/confdb-schemas`, as snapcraft's store client calls them. They
//! belong to the account, not to a brand store, so no store ID is sent.

use super::query::{client, error_codes, rejected_or, send, Auth, Reply, DASHBOARD};
use crate::error::StoreError;
use reqwest::StatusCode;
use serde_json::Value;

/// The two kinds the dashboard lists and publishes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    ValidationSet,
    ConfdbSchema,
}

impl Kind {
    pub fn parse(s: &str) -> Option<Kind> {
        match s {
            "validation-set" => Some(Kind::ValidationSet),
            "confdb-schema" => Some(Kind::ConfdbSchema),
            _ => None,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Kind::ValidationSet => "validation-set",
            Kind::ConfdbSchema => "confdb-schema",
        }
    }

    fn path(self) -> &'static str {
        match self {
            Kind::ValidationSet => "validation-sets",
            Kind::ConfdbSchema => "confdb-schemas",
        }
    }
}

/// Why the store wouldn't list or publish.
#[derive(Debug, PartialEq)]
pub enum Refusal {
    /// The credential lacks this permission.
    Permission(String),
    /// Any other 403 or 404, with the store's message.
    Other(String),
}

/// One published assertion: its headers, and a summary line's fields.
#[derive(Debug, PartialEq)]
pub struct Published {
    pub headers: Value,
}

/// A header as text: strings as they are, numbers as digits, else `-`.
fn text(v: &Value) -> String {
    match v {
        Value::String(s) if !s.is_empty() => s.replace(['\t', '\n', '\r'], " "),
        Value::Number(n) => n.to_string(),
        _ => "-".into(),
    }
}

/// How many entries a list or map header has, `-` without one.
fn count(v: &Value) -> String {
    match v {
        Value::Array(a) => a.len().to_string(),
        Value::Object(o) => o.len().to_string(),
        _ => "-".into(),
    }
}

/// A revision header: snapd reads a missing one as 0, and the store leaves
/// it out then.
fn revision(v: &Value) -> String {
    match text(v).as_str() {
        "-" => "0".into(),
        r => r.into(),
    }
}

impl Published {
    /// The `list` line: `validation-set <account> <name> <sequence>
    /// <revision> <timestamp> <snaps>` or `confdb-schema <account> <name>
    /// <revision> <timestamp> <views>`.
    pub fn line(&self, kind: Kind) -> String {
        let h = &self.headers;
        match kind {
            Kind::ValidationSet => format!(
                "validation-set\t{}\t{}\t{}\t{}\t{}\t{}",
                text(&h["account-id"]),
                text(&h["name"]),
                text(&h["sequence"]),
                revision(&h["revision"]),
                text(&h["timestamp"]),
                count(&h["snaps"])
            ),
            Kind::ConfdbSchema => format!(
                "confdb-schema\t{}\t{}\t{}\t{}\t{}",
                text(&h["account-id"]),
                text(&h["name"]),
                revision(&h["revision"]),
                text(&h["timestamp"]),
                count(&h["views"])
            ),
        }
    }

    /// The sequence header as text (`-` without one).
    pub fn sequence(&self) -> String {
        text(&self.headers["sequence"])
    }

    /// The `publish` line: `published <type> <account> <name> <sequence|->
    /// <revision>`.
    pub fn published_line(&self, kind: Kind) -> String {
        let h = &self.headers;
        let seq = match kind {
            Kind::ValidationSet => text(&h["sequence"]),
            Kind::ConfdbSchema => "-".into(),
        };
        format!(
            "published\t{}\t{}\t{}\t{seq}\t{}",
            kind.name(),
            text(&h["account-id"]),
            text(&h["name"]),
            revision(&h["revision"])
        )
    }
}

/// How the dashboard refused, when it did: `Ok(None)` for a success.
fn refusal(reply: &Reply) -> Result<Option<Refusal>, StoreError> {
    let json = reply.json();
    match reply.status {
        s if s.is_success() => Ok(None),
        StatusCode::FORBIDDEN
            if error_codes(&json)
                .iter()
                .any(|c| c == "macaroon-permission-required") =>
        {
            let perm = ["error-list", "error_list"]
                .iter()
                .filter_map(|k| json[k].as_array())
                .flatten()
                .find_map(|e| e["extra"]["permission"].as_str())
                .unwrap_or("package_access");
            Ok(Some(Refusal::Permission(perm.to_string())))
        }
        StatusCode::FORBIDDEN | StatusCode::NOT_FOUND => Ok(Some(Refusal::Other(
            super::error_message(&json).replace(['\t', '\n', '\r'], " "),
        ))),
        _ => Err(rejected_or(reply)),
    }
}

/// The assertions of an answer, in order.
fn assertions(reply: &Reply) -> Vec<Published> {
    reply.json()["assertions"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|x| Published {
                    headers: x["headers"].clone(),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// What the account has published of `kind` (only `name`, with one), the
/// latest sequence of each validation set or every one (`all`).
pub fn published(
    auth: &mut Auth,
    kind: Kind,
    name: Option<&str>,
    all: bool,
) -> Result<Result<Vec<Published>, Refusal>, StoreError> {
    let c = client()?;
    let mut url = format!("{DASHBOARD}/api/v2/{}", kind.path());
    if let Some(n) = name {
        url.push('/');
        url.push_str(n);
    }
    let reply = send(&c, Some(auth), || {
        let rq = c.get(&url).header("Accept", "application/json");
        match (kind, all) {
            (Kind::ValidationSet, true) => rq.query(&[("sequence", "all")]),
            _ => rq,
        }
    })?;
    parse_published(&reply)
}

pub fn parse_published(reply: &Reply) -> Result<Result<Vec<Published>, Refusal>, StoreError> {
    if let Some(r) = refusal(reply)? {
        // a name the account never published is an empty list, not a refusal
        if reply.status == StatusCode::NOT_FOUND {
            return Ok(Ok(Vec::new()));
        }
        return Ok(Err(r));
    }
    Ok(Ok(assertions(reply)))
}

/// Whether `text` is one assertion of `kind`: it starts with its type
/// header and holds no second assertion (an assertion ends with its
/// signature; a stream separates them with a blank line before `type:`).
pub fn check_input(text: &str, kind: Kind) -> Result<(), String> {
    let want = format!("type: {}\n", kind.name());
    if text.trim().is_empty() {
        return Err("no assertion on stdin".into());
    }
    if !text.starts_with(&want) {
        let got = text.lines().next().unwrap_or("");
        return Err(format!("not a {} assertion (starts {got:?})", kind.name()));
    }
    if text.contains("\n\ntype: ") {
        return Err("more than one assertion on stdin: send only one".into());
    }
    Ok(())
}

/// Publish the signed assertion `text` of `kind`.
pub fn publish(
    auth: &mut Auth,
    kind: Kind,
    text: &str,
) -> Result<Result<Published, Refusal>, StoreError> {
    let c = client()?;
    let url = format!("{DASHBOARD}/api/v2/{}", kind.path());
    let body = text.as_bytes().to_vec();
    let reply = send(&c, Some(auth), || {
        c.post(&url)
            .header("Accept", "application/json")
            .header("Content-Type", "application/x.ubuntu.assertion")
            .body(body.clone())
    })?;
    parse_publish(&reply)
}

pub fn parse_publish(reply: &Reply) -> Result<Result<Published, Refusal>, StoreError> {
    if let Some(r) = refusal(reply)? {
        return Ok(Err(r));
    }
    let mut a = assertions(reply);
    if a.len() != 1 {
        return Err(StoreError::Store(format!(
            "the store answered with {} assertions instead of the published one",
            a.len()
        )));
    }
    Ok(Ok(a.remove(0)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake(status: u16, name: &str) -> Reply {
        let path = format!("{}/src/testdata/store/{name}", env!("CARGO_MANIFEST_DIR"));
        Reply {
            status: StatusCode::from_u16(status).unwrap(),
            body: std::fs::read_to_string(path).unwrap(),
            wants_refresh: false,
        }
    }

    fn lines(name: &str, kind: Kind) -> Vec<String> {
        parse_published(&fake(200, name))
            .unwrap()
            .unwrap()
            .iter()
            .map(|p| p.line(kind))
            .collect()
    }

    #[test]
    fn latest_validation_sets() {
        assert_eq!(
            lines("validation-sets.json", Kind::ValidationSet),
            [
                "validation-set\tAcctIdExampleXXXXXXXXXXXXXXXXXXX\tbase-set\t3\t1\t2026-11-20T10:00:00Z\t2",
                "validation-set\tAcctIdExampleXXXXXXXXXXXXXXXXXXX\textras\t1\t0\t2026-10-02T08:30:00Z\t1",
            ]
        );
    }

    #[test]
    fn missing_revision_is_zero() {
        let p = Published {
            headers: serde_json::json!({"account-id": "a", "name": "n", "sequence": "5", "timestamp": "t", "snaps": []}),
        };
        assert_eq!(
            p.line(Kind::ValidationSet),
            "validation-set\ta\tn\t5\t0\tt\t0"
        );
        assert!(p.published_line(Kind::ValidationSet).ends_with("\t5\t0"));
    }

    #[test]
    fn every_sequence() {
        let l = lines("validation-sets-all.json", Kind::ValidationSet);
        assert_eq!(l.len(), 3);
        assert!(l.iter().all(|x| x.contains("\tbase-set\t")));
    }

    #[test]
    fn confdb_schemas_count_views() {
        assert_eq!(
            lines("confdb-schemas.json", Kind::ConfdbSchema),
            ["confdb-schema\tAcctIdExampleXXXXXXXXXXXXXXXXXXX\tnetwork\t2\t2026-11-01T12:00:00Z\t3"]
        );
    }

    #[test]
    fn empty_and_unknown_name() {
        let empty = Reply {
            status: StatusCode::OK,
            body: r#"{"assertions": []}"#.into(),
            wants_refresh: false,
        };
        assert_eq!(parse_published(&empty).unwrap().unwrap(), []);
        let missing = Reply {
            status: StatusCode::NOT_FOUND,
            body: "{}".into(),
            wants_refresh: false,
        };
        assert_eq!(parse_published(&missing).unwrap().unwrap(), []);
    }

    #[test]
    fn refused_for_a_permission() {
        assert_eq!(
            parse_published(&fake(403, "validation-sets-403.json")).unwrap(),
            Err(Refusal::Permission("package_manage".into()))
        );
    }

    #[test]
    fn rejected_credential() {
        let r = Reply {
            status: StatusCode::UNAUTHORIZED,
            body: "{}".into(),
            wants_refresh: false,
        };
        assert_eq!(parse_published(&r).unwrap_err().exit_code(), 2);
    }

    #[test]
    fn published_reply() {
        let p = parse_publish(&fake(200, "validation-set-published.json"))
            .unwrap()
            .unwrap();
        assert_eq!(
            p.published_line(Kind::ValidationSet),
            "published\tvalidation-set\tAcctIdExampleXXXXXXXXXXXXXXXXXXX\tbase-set\t4\t0"
        );
        assert_eq!(
            p.published_line(Kind::ConfdbSchema),
            "published\tconfdb-schema\tAcctIdExampleXXXXXXXXXXXXXXXXXXX\tbase-set\t-\t0"
        );
    }

    #[test]
    fn rejected_publish() {
        let e = parse_publish(&fake(400, "validation-set-rejected.json")).unwrap_err();
        assert_eq!(e.exit_code(), 3);
        assert!(e.to_string().contains("greater than the latest"), "{e}");
        let none = Reply {
            status: StatusCode::OK,
            body: r#"{"assertions": []}"#.into(),
            wants_refresh: false,
        };
        assert_eq!(parse_publish(&none).unwrap_err().exit_code(), 3);
    }

    #[test]
    fn input_checks() {
        let vs = "type: validation-set\nauthority-id: a\n\nSIG\n";
        assert!(check_input(vs, Kind::ValidationSet).is_ok());
        assert!(check_input("", Kind::ValidationSet).is_err());
        assert!(check_input(vs, Kind::ConfdbSchema)
            .unwrap_err()
            .contains("not a confdb-schema"));
        let two = format!("{vs}\ntype: account-key\nx: y\n\nSIG\n");
        assert!(check_input(&two, Kind::ValidationSet)
            .unwrap_err()
            .contains("more than one"));
    }
}
