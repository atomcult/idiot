//! A snap's store metrics (publishers and collaborators, package_metrics):
//! one metric over a date range, as the dashboard's
//! `POST /dev/api/snaps/metrics` answers it (the call `snapcraft metrics`
//! makes). The snap is named by its ID, which the caller looks up with
//! `query::info` so collaborators' and brand stores' snaps work too.

use super::query::{client, error_codes, rejected_or, send, Auth, Reply, DASHBOARD};
use crate::error::StoreError;
use reqwest::StatusCode;
use serde_json::{json, Value};

/// One metric as the store computed it.
#[derive(Debug, PartialEq)]
pub struct Metric {
    /// `OK`, `NO DATA` or `FAIL`.
    pub status: String,
    /// The dates, one per value in each series.
    pub buckets: Vec<String>,
    pub series: Vec<Series>,
    /// The store's metric object as it came, for `--json`.
    pub raw: Value,
}

/// One series of a metric: a channel, a version, a country, …
#[derive(Debug, PartialEq)]
pub struct Series {
    pub name: String,
    /// `currently_released`, when the store says.
    pub released: Option<bool>,
    /// One per bucket; None for a day with no value.
    pub values: Vec<Option<String>>,
}

/// Why the store wouldn't give the metrics.
#[derive(Debug, PartialEq)]
pub enum MetricsRefusal {
    /// The credential lacks this permission (package_metrics).
    Permission(String),
    /// The account neither publishes nor collaborates on the snap.
    NotCollaborator,
}

/// Whether `s` is a `YYYY-MM-DD` date (the format only; the shell checks
/// that it is a real day).
pub fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// `metric` (the store's name, e.g. installed_base_by_channel) of the snap
/// `snap_id` from `from` to `to` (inclusive, YYYY-MM-DD).
pub fn metrics(
    auth: &mut Auth,
    snap_id: &str,
    metric: &str,
    from: &str,
    to: &str,
) -> Result<Result<Metric, MetricsRefusal>, StoreError> {
    let c = client()?;
    let body = json!({ "filters": [{
        "snap_id": snap_id,
        "metric_name": metric,
        "start": from,
        "end": to,
    }]});
    let reply = send(&c, Some(auth), || {
        c.post(format!("{DASHBOARD}/dev/api/snaps/metrics"))
            .header("Accept", "application/json")
            .json(&body)
    })?;
    parse_metrics(&reply)
}

/// The first metric of a metrics answer, or why it was refused.
pub fn parse_metrics(reply: &Reply) -> Result<Result<Metric, MetricsRefusal>, StoreError> {
    let json = reply.json();
    match reply.status {
        s if s.is_success() => {}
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
                .unwrap_or("package_metrics");
            return Ok(Err(MetricsRefusal::Permission(perm.to_string())));
        }
        StatusCode::NOT_FOUND | StatusCode::FORBIDDEN => {
            return Ok(Err(MetricsRefusal::NotCollaborator))
        }
        _ => return Err(rejected_or(reply)),
    }
    let raw = json["metrics"]
        .as_array()
        .and_then(|m| m.first())
        .cloned()
        .ok_or_else(|| StoreError::Store("no metric in the store's answer".into()))?;
    let text = |v: &Value| match v {
        Value::Null => None,
        Value::String(s) => Some(s.clone()),
        other => Some(other.to_string()),
    };
    let buckets = raw["buckets"]
        .as_array()
        .map(|b| b.iter().filter_map(text).collect())
        .unwrap_or_default();
    let series = raw["series"]
        .as_array()
        .map(|all| {
            all.iter()
                .map(|s| Series {
                    name: s["name"].as_str().unwrap_or("").to_string(),
                    released: s["currently_released"].as_bool(),
                    values: s["values"]
                        .as_array()
                        .map(|v| v.iter().map(text).collect())
                        .unwrap_or_default(),
                })
                .collect()
        })
        .unwrap_or_default();
    Ok(Ok(Metric {
        status: raw["status"].as_str().unwrap_or("").to_string(),
        buckets,
        series,
        raw,
    }))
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

    #[test]
    fn metrics_by_channel() {
        let m = parse_metrics(&fake(200, "metrics-channel.json"))
            .unwrap()
            .unwrap();
        assert_eq!(m.status, "OK");
        assert_eq!(m.buckets, ["2026-11-27", "2026-11-28", "2026-11-29"]);
        assert_eq!(m.series.len(), 3);
        assert_eq!(m.series[0].name, "latest/stable");
        assert_eq!(m.series[0].released, Some(true));
        assert_eq!(
            m.series[1].values,
            [Some("7".into()), None, Some("9".into())]
        );
        assert_eq!(m.series[2].released, Some(false));
        assert_eq!(m.raw["metric_name"], "installed_base_by_channel");
    }

    #[test]
    fn metrics_no_data() {
        let m = parse_metrics(&fake(200, "metrics-no-data.json"))
            .unwrap()
            .unwrap();
        assert_eq!(m.status, "NO DATA");
        assert!(m.buckets.is_empty() && m.series.is_empty());
    }

    #[test]
    fn metrics_missing_permission() {
        assert_eq!(
            parse_metrics(&fake(403, "metrics-403-permission.json")).unwrap(),
            Err(MetricsRefusal::Permission("package_metrics".into()))
        );
    }

    #[test]
    fn metrics_not_collaborator() {
        let bare = Reply {
            status: StatusCode::FORBIDDEN,
            body: "{}".into(),
            wants_refresh: false,
        };
        assert_eq!(
            parse_metrics(&bare).unwrap(),
            Err(MetricsRefusal::NotCollaborator)
        );
        let missing = Reply {
            status: StatusCode::NOT_FOUND,
            ..bare
        };
        assert_eq!(
            parse_metrics(&missing).unwrap(),
            Err(MetricsRefusal::NotCollaborator)
        );
    }

    #[test]
    fn metrics_rejected_and_store_errors() {
        let r = |status| Reply {
            status,
            body: r#"{"error-list": [{"code": "x", "message": "bad range"}]}"#.into(),
            wants_refresh: false,
        };
        assert_eq!(
            parse_metrics(&r(StatusCode::UNAUTHORIZED))
                .unwrap_err()
                .exit_code(),
            2
        );
        let e = parse_metrics(&r(StatusCode::BAD_REQUEST)).unwrap_err();
        assert_eq!(e.exit_code(), 3);
        assert!(e.to_string().contains("bad range"), "{e}");
    }

    #[test]
    fn dates() {
        assert!(is_date("2026-11-30"));
        assert!(!is_date("2026-1-30"));
        assert!(!is_date("2026/11/30"));
        assert!(!is_date("2026-11-3x"));
    }
}
