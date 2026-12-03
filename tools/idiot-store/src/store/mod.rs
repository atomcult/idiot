pub mod assertion;
pub mod credential;
pub mod download;
pub mod explore;
pub mod find;
pub mod gateway;
pub mod login;
pub mod metrics;
pub mod published;
pub mod query;
pub mod tracks;
pub mod whoami;

use crate::error::StoreError;
use reqwest::blocking::{Client, RequestBuilder, Response};
use reqwest::header::RETRY_AFTER;
use reqwest::StatusCode;
use serde_json::Value;
use std::time::{Duration, SystemTime};

/// Our own name: the store doesn't need us to pretend to be snapcraft.
pub const USER_AGENT: &str = concat!("idiot-store/", env!("CARGO_PKG_VERSION"));

pub(crate) fn client() -> Result<Client, StoreError> {
    Ok(Client::builder().user_agent(USER_AGENT).build()?)
}

/// How many times a rate-limited request is tried again, and the longest
/// wait idiot accepts from a Retry-After.
const RETRIES: u32 = 3;
const MAX_WAIT: u64 = 60;

/// Sending with retries: every request to the store, SSO or the CDN goes
/// through this instead of `RequestBuilder::send`.
pub(crate) trait SendRetrying {
    /// Send; on 429 or 503 wait (Retry-After, at most a minute, else 2, 4
    /// and 8 s) and try again up to three times, saying so on stderr. A
    /// request still refused after that is a store error naming the limit.
    fn send_retrying(self) -> Result<Response, StoreError>;
}

impl SendRetrying for RequestBuilder {
    fn send_retrying(self) -> Result<Response, StoreError> {
        send_with(self, &mut |d| std::thread::sleep(d))
    }
}

fn send_with(
    mut rb: RequestBuilder,
    sleep: &mut dyn FnMut(Duration),
) -> Result<Response, StoreError> {
    let mut attempt = 0;
    loop {
        let again = rb.try_clone();
        let resp = rb.send()?;
        let status = resp.status();
        if status != StatusCode::TOO_MANY_REQUESTS && status != StatusCode::SERVICE_UNAVAILABLE {
            return Ok(resp);
        }
        let Some(next) = again.filter(|_| attempt < RETRIES) else {
            return Err(StoreError::Store(format!(
                "the store is rate-limiting requests ({status}) — try again in a few minutes"
            )));
        };
        let wait = retry_wait(
            resp.headers()
                .get(RETRY_AFTER)
                .and_then(|v| v.to_str().ok()),
            attempt,
            SystemTime::now(),
        );
        eprintln!(
            "idiot-store: the store asked idiot to slow down ({status}); retrying in {}s",
            wait.as_secs()
        );
        sleep(wait);
        rb = next;
        attempt += 1;
    }
}

/// How long to wait before retry number `attempt` (0-based): Retry-After in
/// seconds or as an HTTP date, at most MAX_WAIT; else 2, 4, 8 s.
fn retry_wait(header: Option<&str>, attempt: u32, now: SystemTime) -> Duration {
    let backoff = Duration::from_secs(2u64 << attempt.min(5));
    let Some(h) = header.map(str::trim) else {
        return backoff;
    };
    let secs = match h.parse::<u64>() {
        Ok(s) => s,
        Err(_) => match http_date(h) {
            Some(t) => t.duration_since(now).map(|d| d.as_secs()).unwrap_or(0),
            None => return backoff,
        },
    };
    Duration::from_secs(secs.min(MAX_WAIT))
}

/// An IMF-fixdate (`Sun, 06 Nov 1994 08:49:37 GMT`), the form Retry-After
/// dates take.
fn http_date(s: &str) -> Option<SystemTime> {
    let f: Vec<&str> = s.split_whitespace().collect();
    let [_, day, mon, year, time, "GMT"] = f.as_slice() else {
        return None;
    };
    let month = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ]
    .iter()
    .position(|m| m == mon)? as i64
        + 1;
    let (d, y): (i64, i64) = (day.parse().ok()?, year.parse().ok()?);
    let t: Vec<i64> = time
        .split(':')
        .map(|x| x.parse().ok())
        .collect::<Option<_>>()?;
    let [hh, mm, ss] = t.as_slice() else {
        return None;
    };
    // days from the civil date (Howard Hinnant's algorithm)
    let (yy, m) = if month <= 2 {
        (y - 1, month + 9)
    } else {
        (y, month - 3)
    };
    let era = yy.div_euclid(400);
    let yoe = yy - era * 400;
    let doy = (153 * m + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    let secs = days * 86400 + hh * 3600 + mm * 60 + ss;
    u64::try_from(secs)
        .ok()
        .map(|s| SystemTime::UNIX_EPOCH + Duration::from_secs(s))
}

/// Extracts a human-readable message from a store or Ubuntu SSO error body:
/// a top-level `message`, else the first entry of `error_list`.
pub(crate) fn error_message(json: &Value) -> String {
    if let Some(msg) = json.get("message").and_then(Value::as_str) {
        return msg.to_string();
    }
    ["error_list", "error-list"]
        .iter()
        .find_map(|k| json.get(k).and_then(Value::as_array))
        .and_then(|e| e.first())
        .and_then(|first| first.get("message"))
        .and_then(Value::as_str)
        .unwrap_or("unknown error")
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_waits() {
        let now = SystemTime::UNIX_EPOCH + Duration::from_secs(784111777); // Sun, 06 Nov 1994 08:49:37 GMT
        assert_eq!(retry_wait(Some("3"), 0, now), Duration::from_secs(3));
        assert_eq!(retry_wait(Some("600"), 0, now), Duration::from_secs(60));
        assert_eq!(retry_wait(None, 0, now), Duration::from_secs(2));
        assert_eq!(retry_wait(None, 1, now), Duration::from_secs(4));
        assert_eq!(retry_wait(None, 2, now), Duration::from_secs(8));
        assert_eq!(
            retry_wait(Some("Sun, 06 Nov 1994 08:49:47 GMT"), 0, now),
            Duration::from_secs(10)
        );
        assert_eq!(
            retry_wait(Some("Sun, 06 Nov 1994 08:49:00 GMT"), 0, now),
            Duration::ZERO
        );
        assert_eq!(retry_wait(Some("soon"), 1, now), Duration::from_secs(4));
    }

    /// A one-request-at-a-time HTTP server answering each connection with
    /// the next of `replies`; returns its URL.
    fn serve(replies: Vec<&'static str>) -> String {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for r in replies {
                let (mut s, _) = listener.accept().unwrap();
                let mut buf = [0u8; 1024];
                let _ = s.read(&mut buf);
                s.write_all(r.as_bytes()).unwrap();
            }
        });
        format!("http://127.0.0.1:{port}/x")
    }

    const BUSY: &str = "HTTP/1.1 429 Too Many Requests\r\nRetry-After: 3\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    const BUSY_NO_HINT: &str =
        "HTTP/1.1 429 Too Many Requests\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    const OK: &str = "HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok";

    #[test]
    fn retried_then_fine() {
        let url = serve(vec![BUSY, OK]);
        let mut waits = Vec::new();
        let resp = send_with(client().unwrap().get(url), &mut |d| waits.push(d)).unwrap();
        assert_eq!(resp.text().unwrap(), "ok");
        assert_eq!(waits, [Duration::from_secs(3)]);
    }

    #[test]
    fn gives_up_after_three() {
        let url = serve(vec![BUSY_NO_HINT; 4]);
        let mut waits = Vec::new();
        let err = send_with(client().unwrap().get(url), &mut |d| waits.push(d)).unwrap_err();
        assert_eq!(waits, [2, 4, 8].map(Duration::from_secs));
        assert!(err.to_string().contains("rate-limiting"), "{err}");
    }
    use serde_json::json;

    #[test]
    fn message_top_level() {
        assert_eq!(error_message(&json!({"message": "nope"})), "nope");
    }

    #[test]
    fn message_from_error_list() {
        let body =
            json!({"error_list": [{"code": "x", "message": "first"}, {"message": "second"}]});
        assert_eq!(error_message(&body), "first");
    }

    #[test]
    fn message_unknown() {
        assert_eq!(error_message(&json!({})), "unknown error");
    }
}
