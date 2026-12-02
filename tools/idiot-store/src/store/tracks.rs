//! A snap's tracks: the dashboard's channel map (publishers and
//! collaborators), the endpoint `snapcraft list-tracks` reads, with each
//! track's status, creation date and version-pattern guardrail; else the
//! tracks named in the public channel map.

use super::explore::{releases_refusal, HistoryRefusal};
use super::query::{client, info_request, rejected_or, send, text, Auth, Reply, DASHBOARD};
use crate::error::StoreError;
use reqwest::StatusCode;
use serde_json::Value;

/// One track. Empty fields are unknown (the public channel map has only
/// names).
#[derive(Debug, PartialEq, Clone)]
pub struct Track {
    pub name: String,
    pub status: String,
    pub created: String,
    pub pattern: String,
}

#[derive(Debug, PartialEq, Clone, Default)]
pub struct Tracks {
    pub default: Option<String>,
    pub tracks: Vec<Track>,
}

/// Where the tracks came from.
#[derive(Debug, PartialEq)]
pub enum Source {
    Dashboard,
    /// The public channel map, and why not the dashboard.
    Public(HistoryRefusal),
}

/// The tracks of a dashboard channel-map reply.
pub fn parse_tracks(json: &Value) -> Tracks {
    let snap = &json["snap"];
    let default = snap["default-track"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let tracks: Vec<Track> = snap["tracks"]
        .as_array()
        .map(|ts| {
            ts.iter()
                .map(|t| Track {
                    name: text(t, "name"),
                    status: text(t, "status"),
                    created: text(t, "creation-date"),
                    // documented as pattern; version-pattern is what comes back
                    pattern: {
                        let p = text(t, "version-pattern");
                        if p.is_empty() {
                            text(t, "pattern")
                        } else {
                            p
                        }
                    },
                })
                .filter(|t| !t.name.is_empty())
                .collect()
        })
        .unwrap_or_default();
    // default-track is null for a snap that never set one: then the track
    // whose status is default, else latest (the store's own default)
    let default = default
        .or_else(|| {
            tracks
                .iter()
                .find(|t| t.status == "default")
                .map(|t| t.name.clone())
        })
        .or_else(|| {
            tracks
                .iter()
                .any(|t| t.name == "latest")
                .then(|| "latest".to_string())
        });
    Tracks { default, tracks }
}

/// The tracks named in a public info reply's channel map, in the order
/// they first appear; the default from its `default-track`, else `latest`
/// when it is there.
pub fn public_tracks(json: &Value) -> Tracks {
    let mut tracks: Vec<Track> = Vec::new();
    for e in json["channel-map"].as_array().into_iter().flatten() {
        let name = text(&e["channel"], "track");
        if !name.is_empty() && !tracks.iter().any(|t| t.name == name) {
            tracks.push(Track {
                name,
                status: String::new(),
                created: String::new(),
                pattern: String::new(),
            });
        }
    }
    let default = json["default-track"]
        .as_str()
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            tracks
                .iter()
                .any(|t| t.name == "latest")
                .then(|| "latest".to_string())
        });
    Tracks { default, tracks }
}

/// The dashboard's channel map reply, or why it was refused.
pub fn parse_dashboard(reply: &Reply) -> Result<Result<Tracks, HistoryRefusal>, StoreError> {
    if let Some(r) = releases_refusal(reply)? {
        return Ok(Err(r));
    }
    Ok(Ok(parse_tracks(&reply.json())))
}

/// The dashboard's tracks of `snap`, or why the credential can't read them.
pub fn dashboard_tracks(
    auth: &mut Auth,
    snap: &str,
) -> Result<Result<Tracks, HistoryRefusal>, StoreError> {
    let c = client()?;
    let reply = send(&c, Some(auth), || {
        c.get(format!("{DASHBOARD}/api/v2/snaps/{snap}/channel-map"))
            .header("Accept", "application/json")
    })?;
    parse_dashboard(&reply)
}

/// `snap`'s tracks from the dashboard when the credential may read them,
/// else from the channel map the store shows; None when it doesn't show
/// the snap.
pub fn tracks(
    mut auth: Option<&mut Auth>,
    snap: &str,
    store: Option<&str>,
) -> Result<Option<(Source, Tracks)>, StoreError> {
    let why = match auth.as_deref_mut() {
        Some(a) => match dashboard_tracks(a, snap)? {
            Ok(t) => return Ok(Some((Source::Dashboard, t))),
            Err(r) => r,
        },
        None => HistoryRefusal::NoCredential,
    };
    let c = client()?;
    let reply = send(&c, auth, || info_request(&c, snap, store))?;
    match reply.status {
        StatusCode::NOT_FOUND => Ok(None),
        s if s.is_success() => Ok(Some((Source::Public(why), public_tracks(&reply.json())))),
        _ => Err(rejected_or(&reply)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> Value {
        let path = format!("{}/src/testdata/store/{name}", env!("CARGO_MANIFEST_DIR"));
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    #[test]
    fn dashboard_tracks_with_guardrails() {
        let t = parse_tracks(&fixture("channel-map-tracks.json"));
        assert_eq!(t.default.as_deref(), Some("latest"));
        let names: Vec<&str> = t.tracks.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(names, ["latest", "2.0", "3.0"]);
        assert_eq!(t.tracks[1].pattern, "2.0.*");
        assert_eq!(t.tracks[0].created, "");
        assert_eq!(t.tracks[2].pattern, "");
    }

    #[test]
    fn default_without_default_track() {
        // as the dashboard answered for a snap that never set one (2026-12-02)
        let j = serde_json::json!({"snap": {"default-track": null, "tracks": [
            {"name": "latest", "status": "default", "creation-date": null, "version-pattern": null}]}});
        assert_eq!(parse_tracks(&j).default.as_deref(), Some("latest"));
    }

    #[test]
    fn public_fallback() {
        let t = public_tracks(&fixture("info-default-track.json"));
        assert_eq!(t.default.as_deref(), Some("24"));
        assert!(t.tracks.iter().any(|t| t.name == "22"));
        assert!(t.tracks.iter().all(|t| t.status.is_empty()));
        // no default-track: latest when present
        let t = public_tracks(&fixture("channel-map.json"));
        assert!(t.tracks.iter().any(|t| t.name == "latest"));
        assert_eq!(t.default.as_deref(), Some("latest"));
    }

    #[test]
    fn refusals() {
        let r = |status: u16, body: &str| Reply {
            status: StatusCode::from_u16(status).unwrap(),
            body: body.into(),
            wants_refresh: false,
        };
        assert_eq!(
            parse_dashboard(&r(403, r#"{"error-list": [{"code": "macaroon-permission-required", "extra": {"permission": "package_access"}}]}"#)).unwrap(),
            Err(HistoryRefusal::Permission("package_access".into()))
        );
        assert_eq!(
            parse_dashboard(&r(404, "{}")).unwrap(),
            Err(HistoryRefusal::NotCollaborator)
        );
        assert_eq!(parse_dashboard(&r(401, "{}")).unwrap_err().exit_code(), 2);
    }
}
