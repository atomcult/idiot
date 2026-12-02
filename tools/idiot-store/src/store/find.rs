//! Searching the store: the device API's `/v2/snaps/find`, as snapd asks
//! it (`store/store.go` Find), with the active store's headers so a brand
//! store's own snaps are found too.

use super::query::{client, rejected_or, send, text, Auth, Reply, API};
use crate::error::StoreError;

/// What a search asks for of each result.
const FIND_FIELDS: &str = "title,summary,publisher,version,channel,revision";

/// The characters the store treats specially in a search term (snapd
/// refuses them before sending).
pub const BAD_CHARS: &str = "=&|><!(){}[]^\"~*?:\\/";

/// One search result.
#[derive(Debug, PartialEq)]
pub struct Found {
    pub name: String,
    pub snap_id: String,
    pub publisher: String,
    /// The store verifies the publisher.
    pub verified: bool,
    pub version: String,
    pub channel: String,
    pub summary: String,
}

/// What to search for, and where.
pub struct Query<'a> {
    pub term: &'a str,
    pub store: Option<&'a str>,
    pub arch: Option<&'a str>,
    pub category: Option<&'a str>,
    /// Every risk, not only stable (v2's default; snapd narrows it with
    /// channel=stable unless asked for scope=wide).
    pub all_risks: bool,
    /// Only the credential's private snaps.
    pub private: bool,
}

/// The first character of `term` the store refuses, if any.
pub fn bad_char(term: &str) -> Option<char> {
    term.chars().find(|c| BAD_CHARS.contains(*c))
}

pub fn find(auth: Option<&mut Auth>, q: &Query) -> Result<Vec<Found>, StoreError> {
    let c = client()?;
    let mut params: Vec<(&str, &str)> = vec![("q", q.term), ("fields", FIND_FIELDS)];
    // v2 searches every risk unless asked for one (snapd sends no scope)
    if !q.all_risks {
        params.push(("channel", "stable"));
    }
    if let Some(a) = q.arch {
        params.push(("architecture", a));
    }
    if let Some(cat) = q.category {
        params.push(("category", cat));
    }
    if q.private {
        params.push(("private", "true"));
    }
    let reply = send(&c, auth, || {
        let mut rq = c
            .get(format!("{API}/v2/snaps/find"))
            .query(&params)
            .header("Snap-Device-Series", "16")
            .header("Accept", "application/json");
        if let Some(id) = q.store {
            rq = rq.header("Snap-Device-Store", id);
        }
        rq
    })?;
    parse_find(&reply)
}

/// `s` with tabs and newlines as spaces.
fn flat(s: &str) -> String {
    s.replace(['\t', '\n', '\r'], " ")
}

pub fn parse_find(reply: &Reply) -> Result<Vec<Found>, StoreError> {
    if !reply.status.is_success() {
        return Err(rejected_or(reply));
    }
    Ok(reply.json()["results"]
        .as_array()
        .map(|rs| {
            rs.iter()
                .map(|r| {
                    let snap = &r["snap"];
                    let publisher = &snap["publisher"];
                    Found {
                        name: flat(&text(r, "name")),
                        snap_id: flat(&text(r, "snap-id")),
                        publisher: flat(&text(publisher, "username")),
                        verified: publisher["validation"].as_str() == Some("verified"),
                        version: flat(&text(&r["revision"], "version")),
                        channel: flat(&text(&r["revision"], "channel")),
                        summary: flat(&text(snap, "summary")),
                    }
                })
                .collect()
        })
        .unwrap_or_default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::StatusCode;

    fn fake(name: &str) -> Reply {
        let path = format!("{}/src/testdata/store/{name}", env!("CARGO_MANIFEST_DIR"));
        Reply {
            status: StatusCode::OK,
            body: std::fs::read_to_string(path).unwrap(),
            wants_refresh: false,
        }
    }

    #[test]
    fn find_results() {
        let r = parse_find(&fake("find-hello.json")).unwrap();
        assert_eq!(r[0].name, "hello");
        assert_eq!(r[0].publisher, "canonical");
        assert!(r[0].verified);
        assert_eq!(r[0].channel, "stable");
        assert!(!r[0].version.is_empty());
        assert!(r[0].summary.contains("GNU Hello"));
        assert!(r.iter().any(|f| !f.verified));
        assert!(r.iter().all(|f| !f.summary.contains('\n')));
    }

    #[test]
    fn bad_terms() {
        assert_eq!(bad_char("foo*"), Some('*'));
        assert_eq!(bad_char("a/b"), Some('/'));
        assert_eq!(bad_char("hello world"), None);
        let none = Reply {
            status: StatusCode::OK,
            body: "{}".into(),
            wants_refresh: false,
        };
        assert!(parse_find(&none).unwrap().is_empty());
    }
}
