//! idiot-fetch - download one URL to a file, for `idiot pkg`.
//!
//! A leaf tool: Ubuntu Core has no curl or wget, and idiot-helper has no
//! network code. It never handles credentials. The body goes to
//! `<dest>.part`, which is renamed to `<dest>` only once it is complete and,
//! with `--sha256`, matches; otherwise it is deleted. Messages go to
//! stderr; nothing goes to stdout.
//!
//! Exit status: 0 ok, 1 usage or local error, 2 not found (404/410: the
//! caller may try another mirror), 3 network or server error, 4 SHA256
//! mismatch or larger than `--max-size`.

use sha2::{Digest, Sha256};
use std::fs::File;
use std::io::{Read, Write};
use std::process::ExitCode;
use std::time::Duration;

const USAGE: &str = "usage: idiot-fetch <url> <dest> [--sha256 <hex>] [--max-size <bytes>]";

struct Opts {
    url: String,
    dest: String,
    sha256: Option<String>,
    max_size: Option<u64>,
}

fn parse(args: &[String]) -> Result<Opts, String> {
    let mut pos = Vec::new();
    let (mut sha256, mut max_size) = (None, None);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--sha256" => {
                let v = it.next().ok_or("--sha256 needs a value")?;
                if v.len() != 64 || !v.chars().all(|c| c.is_ascii_hexdigit()) {
                    return Err(format!("--sha256: not a SHA256: {v}"));
                }
                sha256 = Some(v.to_ascii_lowercase());
            }
            "--max-size" => {
                let v = it.next().ok_or("--max-size needs a value")?;
                max_size = Some(
                    v.parse()
                        .map_err(|_| format!("--max-size: not a number: {v}"))?,
                );
            }
            s if s.starts_with('-') => return Err(format!("unknown option: {s}")),
            _ => pos.push(a.clone()),
        }
    }
    let [url, dest] = <[String; 2]>::try_from(pos).map_err(|_| USAGE.to_string())?;
    if !url.starts_with("https://") && !url.starts_with("http://") {
        return Err(format!("not an http(s) URL: {url}"));
    }
    Ok(Opts {
        url,
        dest,
        sha256,
        max_size,
    })
}

enum Fail {
    Local(String),
    NotFound(String),
    Network(String),
    Check(String),
}

fn fetch(o: &Opts) -> Result<(), Fail> {
    let client = reqwest::blocking::Client::builder()
        .user_agent(concat!("idiot-fetch/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(30))
        // the whole transfer; blocking reqwest has no per-read timeout
        .timeout(Duration::from_secs(30 * 60))
        .build()
        .map_err(|e| Fail::Local(e.to_string()))?;
    let mut resp = client
        .get(&o.url)
        .send()
        .map_err(|e| Fail::Network(format!("{}: {e}", o.url)))?;
    let status = resp.status();
    if status.as_u16() == 404 || status.as_u16() == 410 {
        return Err(Fail::NotFound(format!("{}: {status}", o.url)));
    }
    if !status.is_success() {
        return Err(Fail::Network(format!("{}: {status}", o.url)));
    }
    if let (Some(max), Some(len)) = (o.max_size, resp.content_length()) {
        if len > max {
            return Err(Fail::Check(format!(
                "{}: {len} bytes, more than {max}",
                o.url
            )));
        }
    }
    let part = format!("{}.part", o.dest);
    let mut out = File::create(&part).map_err(|e| Fail::Local(format!("{part}: {e}")))?;
    let mut hash = Sha256::new();
    let mut total: u64 = 0;
    let mut buf = vec![0u8; 64 * 1024];
    let result = loop {
        let n = match resp.read(&mut buf) {
            Ok(0) => break Ok(()),
            Ok(n) => n,
            Err(e) => break Err(Fail::Network(format!("{}: {e}", o.url))),
        };
        total += n as u64;
        if o.max_size.is_some_and(|m| total > m) {
            break Err(Fail::Check(format!(
                "{}: more than {} bytes",
                o.url,
                o.max_size.unwrap_or(0)
            )));
        }
        hash.update(&buf[..n]);
        if let Err(e) = out.write_all(&buf[..n]) {
            break Err(Fail::Local(format!("{part}: {e}")));
        }
    };
    let result = result.and_then(|()| {
        out.sync_all()
            .map_err(|e| Fail::Local(format!("{part}: {e}")))
    });
    let result = result.and_then(|()| {
        let got: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
        match &o.sha256 {
            Some(want) if *want != got => Err(Fail::Check(format!(
                "{}: SHA256 {got}, expected {want}",
                o.url
            ))),
            _ => Ok(()),
        }
    });
    drop(out);
    match result {
        Ok(()) => {
            std::fs::rename(&part, &o.dest).map_err(|e| Fail::Local(format!("{}: {e}", o.dest)))
        }
        Err(f) => {
            let _ = std::fs::remove_file(&part);
            Err(f)
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if matches!(
        args.first().map(String::as_str),
        Some("-h" | "--help" | "help")
    ) {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    if matches!(args.first().map(String::as_str), Some("-V" | "--version")) {
        // idiot's version (git describe), from the build
        println!(
            "idiot-fetch {}",
            option_env!("IDIOT_VERSION").unwrap_or("unknown")
        );
        return ExitCode::SUCCESS;
    }
    let o = match parse(&args) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("idiot-fetch: {e}");
            return ExitCode::from(1);
        }
    };
    match fetch(&o) {
        Ok(()) => ExitCode::SUCCESS,
        Err(Fail::Local(e)) => {
            eprintln!("idiot-fetch: {e}");
            ExitCode::from(1)
        }
        Err(Fail::NotFound(e)) => {
            eprintln!("idiot-fetch: {e}");
            ExitCode::from(2)
        }
        Err(Fail::Network(e)) => {
            eprintln!("idiot-fetch: {e}");
            ExitCode::from(3)
        }
        Err(Fail::Check(e)) => {
            eprintln!("idiot-fetch: {e}");
            ExitCode::from(4)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }

    #[test]
    fn args() {
        let o = parse(&s(&[
            "https://a/b.deb",
            "/tmp/b.deb",
            "--sha256",
            &"A".repeat(64),
            "--max-size",
            "10",
        ]))
        .unwrap();
        assert_eq!(o.sha256.unwrap(), "a".repeat(64));
        assert_eq!(o.max_size, Some(10));
        assert!(parse(&s(&["ftp://a", "x"])).is_err());
        assert!(parse(&s(&["https://a", "x", "--sha256", "abc"])).is_err());
        assert!(parse(&s(&["https://a"])).is_err());
    }
}
