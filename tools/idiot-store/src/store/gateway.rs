//! The Model Service (snapmodels) behind the publisher gateway: a brand's
//! registered models and signing keys.
//!
//! Getting in: `POST https://api.charmhub.io/v1/tokens/dashboard/exchange`
//! swaps a dashboard login for a gateway token (`Authorization: Macaroon
//! <token>`, about 24 hours). The exchange takes only a login issued
//! moments ago, and each login only once, so it is done straight after
//! logging in and the token is kept: mode 0600, never on stdout or in argv.
//! The lookups take the brand's account ID (a store's `brand-id`), not the
//! store ID, and always name the fields they want: a model's `api-key` and
//! the people who made an entry are never asked for.

use super::query::{admin_refusal, client, reply, send, text, Auth, Refusal, Reply, DASHBOARD};
use super::{credential, SendRetrying};
use crate::error::StoreError;
use reqwest::StatusCode;
use serde_json::json;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;

pub(crate) const GATEWAY: &str = "https://api.charmhub.io";

/// Swap a freshly issued dashboard login for a gateway token.
pub fn exchange(cred: &str) -> Result<String, StoreError> {
    let c = client()?;
    let header = credential::auth_header(cred)?;
    let r = reply(
        c.post(format!("{GATEWAY}/v1/tokens/dashboard/exchange"))
            .header("Authorization", header)
            .header("Accept", "application/json")
            .json(&json!({}))
            .send_retrying()?,
    );
    parse_exchange(&r)
}

/// The token from an exchange's reply.
pub fn parse_exchange(r: &Reply) -> Result<String, StoreError> {
    let json = r.json();
    if r.status.is_success() {
        return json["macaroon"]
            .as_str()
            .filter(|t| !t.is_empty())
            .map(str::to_string)
            .ok_or_else(|| StoreError::Store("the exchange gave no token".into()));
    }
    let msg = json["error-list"][0]["message"]
        .as_str()
        .unwrap_or("the exchange was refused")
        .to_string();
    match r.status {
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
            Err(StoreError::AuthenticationFailed(msg))
        }
        _ => Err(StoreError::Store(msg)),
    }
}

/// When a token stops working: its `time-before` caveat, as Unix time.
pub fn token_expiry(token: &str) -> Option<i64> {
    let m = macaroon::Macaroon::deserialize(token).ok()?;
    m.first_party_caveats().iter().find_map(|cv| {
        let macaroon::Caveat::FirstParty(fp) = cv else {
            return None;
        };
        let p = String::from_utf8_lossy(&fp.predicate().0).to_string();
        p.strip_prefix("time-before ").and_then(unix_time)
    })
}

/// `YYYY-MM-DDTHH:MM:SS[.fff]Z` as Unix seconds.
fn unix_time(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 20 || b[4] != b'-' || b[7] != b'-' || b[10] != b'T' || !s.ends_with(['Z', 'z']) {
        return None;
    }
    let n = |r: std::ops::Range<usize>| s.get(r)?.parse::<i64>().ok();
    let (y, mo, d, h, mi, se) = (
        n(0..4)?,
        n(5..7)?,
        n(8..10)?,
        n(11..13)?,
        n(14..16)?,
        n(17..19)?,
    );
    let (y2, m2) = if mo <= 2 {
        (y - 1, mo + 9)
    } else {
        (y, mo - 3)
    };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + (153 * m2 + 2) / 5 + d - 1;
    Some((era * 146097 + doe - 719468) * 86400 + h * 3600 + mi * 60 + se)
}

/// Write `token` as `<dir>/.gateway.<account>`, mode 0600, through a
/// temporary file, and its expiry (Unix time, or empty) beside it.
pub fn save_token(dir: &std::path::Path, account: &str, token: &str) -> std::io::Result<()> {
    if account.is_empty()
        || !account
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    {
        return Err(std::io::Error::other(
            "an account ID idiot can't use in a file name",
        ));
    }
    let write = |name: String, data: &[u8]| -> std::io::Result<()> {
        let tmp = dir.join(format!(".{name}.tmp{}", std::process::id()));
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(&tmp)?;
        f.write_all(data)?;
        drop(f);
        std::fs::rename(&tmp, dir.join(name))
    };
    write(format!(".gateway.{account}"), token.as_bytes())?;
    let exp = token_expiry(token).map_or(String::new(), |t| t.to_string());
    write(
        format!(".gateway.{account}.expires"),
        format!("{exp}\n").as_bytes(),
    )
}

/// A store's brand account, from the Brand Stores API (store_admin).
pub fn store_brand(auth: &mut Auth, store: &str) -> Result<Result<String, Refusal>, StoreError> {
    let c = client()?;
    let r = send(&c, Some(auth), || {
        c.get(format!("{DASHBOARD}/api/v2/stores/{store}"))
            .header("Accept", "application/json")
    })?;
    parse_store_brand(&r)
}

pub fn parse_store_brand(r: &Reply) -> Result<Result<String, Refusal>, StoreError> {
    let json = r.json();
    if let Some(refusal) = admin_refusal(r, &json)? {
        return Ok(Err(refusal));
    }
    let b = text(&json["store"], "brand-id");
    if b.is_empty() {
        return Err(StoreError::Store(
            "the store's details have no brand".into(),
        ));
    }
    Ok(Ok(b))
}

/// What the Model Service lists.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Listing {
    /// Registered models: name and series.
    Models,
    /// Signing keys: name and SHA3-384.
    SigningKeys,
}

impl Listing {
    fn path(self) -> &'static str {
        match self {
            Listing::Models => "model?fields=name,series",
            Listing::SigningKeys => "signing_key?fields=name,sha3-384",
        }
    }
    fn fields(self) -> (&'static str, &'static str) {
        match self {
            Listing::Models => ("name", "series"),
            Listing::SigningKeys => ("name", "sha3-384"),
        }
    }
}

/// Why a lookup failed.
#[derive(Debug, PartialEq)]
pub enum LookupError {
    /// The token was refused (expired, or another account's): log in again.
    Refused(String),
    /// The brand has no Model Service (or this account can't see it).
    NoModelService(String),
    /// Anything else.
    Store(String),
}

/// The URL a lookup asks.
pub fn lookup_url(kind: Listing, brand: &str) -> String {
    format!("{GATEWAY}/v1/brand/{brand}/{}", kind.path())
}

/// List `kind` for `brand` with gateway token `token`: (name, other) pairs.
pub fn lookup(
    kind: Listing,
    brand: &str,
    token: &str,
) -> Result<Vec<(String, String)>, LookupError> {
    let c = client().map_err(|e| LookupError::Store(e.to_string()))?;
    let r = c
        .get(lookup_url(kind, brand))
        .header("Authorization", format!("Macaroon {token}"))
        .header("Accept", "application/json")
        .send_retrying()
        .map_err(|e| LookupError::Store(e.to_string()))?;
    parse_lookup(kind, &reply(r))
}

pub fn parse_lookup(kind: Listing, r: &Reply) -> Result<Vec<(String, String)>, LookupError> {
    let json = r.json();
    let msg = || {
        json["error-list"][0]["message"]
            .as_str()
            .unwrap_or("")
            .to_string()
    };
    match r.status {
        s if s.is_success() => {}
        StatusCode::UNAUTHORIZED => return Err(LookupError::Refused(msg())),
        StatusCode::NOT_FOUND | StatusCode::FORBIDDEN => {
            return Err(LookupError::NoModelService(msg()))
        }
        s => return Err(LookupError::Store(format!("HTTP {s}: {}", msg()))),
    }
    let (a, b) = kind.fields();
    let mut out: Vec<(String, String)> = json
        .as_array()
        .ok_or_else(|| LookupError::Store("unexpected Model Service response".into()))?
        .iter()
        .map(|e| (text(e, a), text(e, b)))
        .filter(|(n, _)| !n.is_empty())
        .collect();
    out.sort();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn r(status: u16, body: &str) -> Reply {
        Reply {
            status: StatusCode::from_u16(status).unwrap(),
            body: body.into(),
            wants_refresh: false,
        }
    }

    #[test]
    fn exchange_replies() {
        assert_eq!(
            parse_exchange(&r(200, r#"{"macaroon": "tok"}"#)).unwrap(),
            "tok"
        );
        let e = parse_exchange(&r(
            401,
            r#"{"error-list":[{"code":"unauthorized","message":"Exchange window expired"}]}"#,
        ))
        .unwrap_err();
        assert_eq!(e.exit_code(), 2);
        assert!(e.to_string().contains("Exchange window expired"));
        assert!(parse_exchange(&r(200, "{}")).is_err());
    }

    #[test]
    fn the_paths_name_their_fields() {
        assert_eq!(
            lookup_url(Listing::Models, "SgO2"),
            "https://api.charmhub.io/v1/brand/SgO2/model?fields=name,series"
        );
        assert_eq!(
            lookup_url(Listing::SigningKeys, "SgO2"),
            "https://api.charmhub.io/v1/brand/SgO2/signing_key?fields=name,sha3-384"
        );
        for k in [Listing::Models, Listing::SigningKeys] {
            assert!(!lookup_url(k, "b").contains("api-key"));
        }
    }

    #[test]
    fn lookup_replies() {
        let m = parse_lookup(
            Listing::Models,
            &r(
                200,
                r#"[{"name":"nas","series":"16"},{"name":"ls-demo","series":"16"}]"#,
            ),
        )
        .unwrap();
        assert_eq!(
            m,
            vec![("ls-demo".into(), "16".into()), ("nas".into(), "16".into())]
        );
        let k = parse_lookup(
            Listing::SigningKeys,
            &r(200, r#"[{"name":"serial-key","sha3-384":"hQcl"}]"#),
        )
        .unwrap();
        assert_eq!(k, vec![("serial-key".into(), "hQcl".into())]);
        let nf = r#"{"error-list":[{"code":"resource-not-found","message":"Brand and/or user permission record for the brand not found"}]}"#;
        assert!(matches!(
            parse_lookup(Listing::Models, &r(404, nf)),
            Err(LookupError::NoModelService(m)) if m.contains("Brand")
        ));
        assert!(matches!(
            parse_lookup(Listing::Models, &r(401, "{}")),
            Err(LookupError::Refused(_))
        ));
        assert!(matches!(
            parse_lookup(Listing::Models, &r(500, "{}")),
            Err(LookupError::Store(_))
        ));
    }

    #[test]
    fn store_brand_replies() {
        let ok = parse_store_brand(&r(
            200,
            r#"{"store":{"id":"IoTh","name":"IoT Device Inc.","brand-id":"SgO2"}}"#,
        ))
        .unwrap();
        assert_eq!(ok.unwrap(), "SgO2");
        let perm = parse_store_brand(&r(
            403,
            r#"{"error-list":[{"code":"macaroon-permission-required","extra":{"permission":"store_admin"}}]}"#,
        ))
        .unwrap();
        assert!(matches!(perm, Err(Refusal::Permission(p)) if p == "store_admin"));
    }

    #[test]
    fn times() {
        assert_eq!(unix_time("1970-01-02T00:00:00Z"), Some(86400));
        assert_eq!(
            unix_time("2026-12-04T19:30:54.000129Z"),
            Some(1_796_412_654)
        );
        assert_eq!(unix_time("soon"), None);
    }

    #[test]
    fn saved_privately() {
        let dir = std::env::temp_dir().join(format!("idiot-gw-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        save_token(&dir, "SgO2acct", "not-a-macaroon").unwrap();
        let f = dir.join(".gateway.SgO2acct");
        use std::os::unix::fs::PermissionsExt;
        assert_eq!(
            std::fs::metadata(&f).unwrap().permissions().mode() & 0o777,
            0o600
        );
        assert_eq!(std::fs::read_to_string(&f).unwrap(), "not-a-macaroon");
        assert_eq!(
            std::fs::read_to_string(dir.join(".gateway.SgO2acct.expires")).unwrap(),
            "\n"
        );
        assert!(save_token(&dir, "../evil", "t").is_err());
        let _ = std::fs::remove_dir_all(&dir);
    }
}
