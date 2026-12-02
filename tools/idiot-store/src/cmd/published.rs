//! `published` and `publish`: the account's validation sets and confdb
//! schemas, and publishing a signed one read on stdin.

use super::query::credential;
use super::Failure;
use crate::{PublishArgs, PublishedArgs};
use idiot_store::store::published::{self, Kind, Refusal};
use idiot_store::store::query::Auth;
use std::io::Read;

fn kind(s: &str) -> Result<Kind, Failure> {
    Kind::parse(s).ok_or_else(|| {
        Failure::local(format!(
            "{s}: not validation-set or confdb-schema (the two the store lists and publishes)"
        ))
    })
}

fn auth(args: &crate::CredArgs) -> Result<Auth, Failure> {
    let cred = credential(args)?
        .ok_or_else(|| Failure::local("UBUNTU_STORE_AUTH is not set (or use --file)"))?;
    Ok(Auth::new(&cred))
}

fn refusal_line(r: Refusal) -> String {
    match r {
        Refusal::Permission(p) => format!("refused\tpermission\t{p}"),
        Refusal::Other(m) => format!("refused\tother\t{m}"),
    }
}

pub fn run_published(args: PublishedArgs) -> Result<(), Failure> {
    let kind = kind(&args.kind)?;
    let only = match args.sequence.as_str() {
        "latest" => None,
        "all" => Some(None),
        n if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) && !n.starts_with('0') => {
            Some(Some(n.to_string()))
        }
        n => {
            return Err(Failure::local(format!(
                "--sequence {n}: latest, all or a sequence number"
            )))
        }
    };
    if kind == Kind::ConfdbSchema && only.is_some() {
        return Err(Failure::local("--sequence is for validation sets"));
    }
    let mut auth = auth(&args.cred)?;
    let answer =
        published::published(&mut auth, kind, args.name.as_deref(), only.is_some())?.map(|list| {
            match &only {
                Some(Some(n)) => list.into_iter().filter(|p| p.sequence() == *n).collect(),
                _ => list,
            }
        });
    match answer {
        Ok(list) if args.json => {
            let headers: Vec<_> = list.into_iter().map(|p| p.headers).collect();
            let out = serde_json::to_string_pretty(&headers)
                .map_err(|e| Failure::local(format!("cannot print the headers: {e}")))?;
            println!("{out}");
        }
        Ok(list) => {
            for p in &list {
                println!("{}", p.line(kind));
            }
        }
        Err(r) => println!("{}", refusal_line(r)),
    }
    Ok(())
}

pub fn run_publish(args: PublishArgs) -> Result<(), Failure> {
    let kind = kind(&args.kind)?;
    let mut text = String::new();
    std::io::stdin()
        .read_to_string(&mut text)
        .map_err(|e| Failure::local(format!("cannot read stdin: {e}")))?;
    published::check_input(&text, kind).map_err(Failure::local)?;
    let mut auth = auth(&args.cred)?;
    match published::publish(&mut auth, kind, &text)? {
        Ok(p) => println!("{}", p.published_line(kind)),
        Err(r) => println!("{}", refusal_line(r)),
    }
    Ok(())
}
