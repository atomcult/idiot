//! The read-only store queries, printed as tab-separated lines on stdout.
//! Credentials come from `--file` or `UBUNTU_STORE_AUTH`, never argv, and
//! are never printed.

use super::Failure;
use crate::{
    AssertionArgs, ChannelMapsArgs, CredArgs, FindArgs, InfoArgs, ProbeArgs, ReleasesArgs,
    StoreSnapsArgs,
};
use idiot_store::store::assertion::{self, Fetcher};
use idiot_store::store::credential::permissions;
use idiot_store::store::explore::{
    self, Endpoints, HistoryRefusal, Release, Revision, SharedAuth, SnapMeta,
};
use idiot_store::store::query::{self, Auth, Channel, Component, Refusal, StoreMember, StoreSnap};
use idiot_store::store::{find, tracks};

/// The credential from --file, else UBUNTU_STORE_AUTH (or the active
/// credential's saved file: `credential::resolve`); None when neither.
pub(super) fn credential(args: &CredArgs) -> Result<Option<String>, Failure> {
    idiot_store::store::credential::resolve(args.file.as_deref()).map_err(Failure::local)
}

fn required(args: &CredArgs) -> Result<String, Failure> {
    credential(args)?.ok_or_else(|| Failure::local("UBUNTU_STORE_AUTH is not set (or use --file)"))
}

fn flag(private: bool) -> &'static str {
    if private {
        "private"
    } else {
        "public"
    }
}

pub fn run_permissions(args: CredArgs) -> Result<(), Failure> {
    for p in permissions(&required(&args)?)? {
        outln!("{p}");
    }
    Ok(())
}

pub fn run_account(args: CredArgs) -> Result<(), Failure> {
    let mut auth = Auth::new(&required(&args)?);
    let (stores, snaps) = query::account(&mut auth)?;
    for s in stores {
        outln!("store\t{}\t{}\t{}", s.id, s.name, s.roles.join(","));
    }
    for s in snaps {
        outln!(
            "snap\t{}\t{}\t{}\t{}",
            s.name,
            s.store,
            flag(s.private),
            s.publisher
        );
    }
    Ok(())
}

pub fn run_keys(args: CredArgs) -> Result<(), Failure> {
    let mut auth = Auth::new(&required(&args)?);
    let (id, keys) = query::account_keys(&mut auth)?;
    outln!("account\t{}", field(&id));
    for k in &keys {
        outln!(
            "key\t{}\t{}\t{}",
            field(&k.sha3_384),
            dash(&k.name),
            dash(&k.since)
        );
    }
    Ok(())
}

pub fn run_register_key(args: CredArgs) -> Result<(), Failure> {
    use std::io::Read;
    let mut request = String::new();
    std::io::stdin()
        .read_to_string(&mut request)
        .map_err(|e| Failure::local(format!("cannot read stdin: {e}")))?;
    if !query::is_key_request(&request) {
        return Err(Failure::local(
            "stdin isn't one account-key-request (snap export-key --account=<id> <name> writes one)",
        ));
    }
    let mut auth = Auth::new(&required(&args)?);
    match query::register_key(&mut auth, &request)? {
        Ok(()) => outln!("registered"),
        Err(why) => outln!("refused\t{why}"),
    }
    Ok(())
}

pub fn run_store_snaps(args: StoreSnapsArgs) -> Result<(), Failure> {
    let mut auth = Auth::new(&required(&args.cred)?);
    match query::store_snaps(&mut auth, &args.store)? {
        Ok(snaps) => {
            for s in &snaps {
                outln!("{}", store_snap_line(s));
            }
        }
        Err(r) => outln!("{}", refusal_line(r)),
    }
    Ok(())
}

/// A `store-snaps` line: the first three fields as they always were, then
/// the snap ID and the latest release (`-` without one).
fn store_snap_line(s: &StoreSnap) -> String {
    let (ch, rev, ver) = match &s.latest {
        Some((c, r, v)) => (dash(c), r.to_string(), dash(v)),
        None => ("-".into(), "-".into(), "-".into()),
    };
    format!(
        "snap\t{}\t{}\t{}\t{}\t{ch}\t{rev}\t{ver}",
        s.name,
        s.owner,
        flag(s.private),
        dash(&s.snap_id)
    )
}

/// `s` as one field, `-` when empty.
fn dash(s: &str) -> String {
    if s.is_empty() {
        "-".into()
    } else {
        field(s)
    }
}

/// `s` with tabs and newlines as spaces, so it stays one field, and any
/// other control character as text (the store's words go to a terminal).
fn field(s: &str) -> String {
    idiot_ui::show_controls(&s.replace(['\t', '\n', '\r'], " "))
}

/// A `member` line: username, roles, display name, email (no account ID).
fn member_line(m: &StoreMember) -> String {
    format!(
        "member\t{}\t{}\t{}\t{}",
        field(&m.username),
        m.roles.join(","),
        field(&m.displayname),
        field(&m.email)
    )
}

fn refusal_line(r: Refusal) -> String {
    match r {
        Refusal::Permission(p) => format!("refused\tpermission\t{p}"),
        Refusal::NotAdmin => "refused\tnot-admin".to_string(),
    }
}

pub fn run_store_members(args: StoreSnapsArgs) -> Result<(), Failure> {
    let mut auth = Auth::new(&required(&args.cred)?);
    match query::store_members(&mut auth, &args.store)? {
        Ok(members) => {
            for m in &members {
                outln!("{}", member_line(m));
            }
        }
        Err(r) => outln!("{}", refusal_line(r)),
    }
    Ok(())
}

pub fn run_info(args: InfoArgs) -> Result<(), Failure> {
    let mut auth = credential(&args.cred)?.map(|c| Auth::new(&c));
    if let Some(dir) = &args.into {
        let mut snaps = vec![args.snap.clone()];
        snaps.extend(args.more.iter().cloned());
        let mut wrote = Ok(());
        query::info_each(
            auth.as_mut(),
            &snaps,
            args.store.as_deref(),
            args.components,
            |snap, answer| {
                if wrote.is_ok() {
                    wrote = write_answer(dir, snap, answer);
                }
            },
        );
        return wrote.map_err(|e| Failure::local(format!("{}: {e}", dir.display())));
    }
    if !args.more.is_empty() {
        return Err(Failure::local("several snaps go with --into <dir>"));
    }
    match query::info_with(
        auth.as_mut(),
        &args.snap,
        args.store.as_deref(),
        args.components,
    )? {
        Some(info) => {
            print!("{}", info_lines(&info));
            Ok(())
        }
        None => Err(Failure::not_found(&args.snap)),
    }
}

/// An info answer as `info` prints it: the snap line, the channel lines,
/// then the component lines.
fn info_lines(info: &query::SnapInfo) -> String {
    let mut out = format!("snap\t{}\t{}\n", info.name, info.id);
    for c in &info.channels {
        out += &info_line(c);
        out.push('\n');
    }
    for c in &info.channels {
        for k in &c.components {
            out += &component_line(c, k);
            out.push('\n');
        }
    }
    out
}

/// Write snap `snap`'s answer into `dir`: info.<snap> (the lines), or
/// info.<snap>.none (not shown), or info.<snap>.fail (the message), each
/// through a temporary file and a rename, so a reader never sees half.
/// A name with a `/` (never a snap's) is refused.
fn write_answer(
    dir: &std::path::Path,
    snap: &str,
    answer: Result<Option<query::SnapInfo>, idiot_store::StoreError>,
) -> std::io::Result<()> {
    if snap.contains('/') || snap.starts_with('.') {
        return Err(std::io::Error::other(format!("{snap}: not a snap name")));
    }
    let (name, body) = match answer {
        Ok(Some(info)) => (format!("info.{snap}"), info_lines(&info)),
        Ok(None) => (format!("info.{snap}.none"), String::new()),
        Err(e) => (format!("info.{snap}.fail"), format!("{e}\n")),
    };
    let tmp = dir.join(format!(".{name}.new"));
    std::fs::write(&tmp, body)?;
    std::fs::rename(&tmp, dir.join(name))
}

/// An `info` line, as `store channels` and `store check` read it.
fn info_line(c: &Channel) -> String {
    format!(
        "channel\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        c.name, c.arch, c.revision, c.version, c.released_at, c.kind, c.confinement
    )
}

/// A `component` line of `info --components`: channel, arch, snap
/// revision, then the component's name, kind, revision, version, created.
fn component_line(c: &Channel, k: &Component) -> String {
    format!(
        "component\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        c.name,
        c.arch,
        c.revision,
        dash(&k.name),
        dash(&k.kind),
        k.revision,
        dash(&k.version),
        dash(&k.created_at)
    )
}

/// A `component` line of `channel-maps`: the snap's name, the `info`
/// fields, then the component's size and sha3-384.
fn map_component_line(name: &str, c: &Channel, k: &Component) -> String {
    format!(
        "component\t{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        c.name,
        c.arch,
        c.revision,
        dash(&k.name),
        dash(&k.kind),
        k.revision,
        dash(&k.version),
        dash(&k.created_at),
        k.size,
        dash(&k.sha3_384)
    )
}

fn snap_line(name: &str, m: &SnapMeta) -> String {
    format!(
        "snap\t{name}\t{}\t{}\t{}\t{}",
        dash(&m.snap_id),
        dash(&m.publisher),
        flag(m.private),
        field(&m.title)
    )
}

fn map_line(name: &str, c: &Channel) -> String {
    format!(
        "channel\t{name}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        c.name,
        c.arch,
        c.revision,
        dash(&c.version),
        dash(&c.released_at),
        dash(&c.created_at),
        dash(&c.kind),
        c.base.as_deref().map_or("-".into(), dash),
        dash(&c.confinement),
        dash(&c.epoch),
        c.size,
        dash(&c.sha3_384)
    )
}

fn revision_line(r: &Revision) -> String {
    format!(
        "revision\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        r.revision,
        dash(&r.version),
        dash(&r.architectures.join(",")),
        dash(&r.status),
        dash(&r.created_at),
        r.base.as_deref().map_or("-".into(), dash),
        dash(&r.confinement),
        dash(&r.grade),
        dash(&r.epoch),
        r.size,
        dash(&r.sha3_384)
    )
}

fn release_line(r: &Release) -> String {
    let pct = r.progressive.map_or("-".into(), |p| {
        if p.fract() == 0.0 {
            format!("{p:.0}")
        } else {
            format!("{p}")
        }
    });
    format!(
        "release\t{}\t{}\t{}\t{}\t{}\t{pct}",
        r.channel,
        dash(&r.arch),
        r.revision.map_or("-".into(), |n| n.to_string()),
        dash(&r.when),
        r.expires.as_deref().map_or("-".into(), dash)
    )
}

pub fn run_channel_maps(args: ChannelMapsArgs) -> Result<(), Failure> {
    let auth = credential(&args.cred)?.map(|c| SharedAuth::new(&c));
    let maps = explore::channel_maps(
        &Endpoints::default(),
        auth.as_ref(),
        &args.snaps,
        args.store.as_deref(),
    )?;
    for (name, got) in args.snaps.iter().zip(maps) {
        match got {
            Some((meta, map)) => {
                outln!("{}", snap_line(name, &meta));
                for c in &map {
                    outln!("{}", map_line(name, c));
                }
                for c in &map {
                    for k in &c.components {
                        outln!("{}", map_component_line(name, c, k));
                    }
                }
            }
            None => outln!("hidden\t{name}"),
        }
    }
    Ok(())
}

pub fn run_releases(args: ReleasesArgs) -> Result<(), Failure> {
    let auth = credential(&args.cred)?.map(|c| SharedAuth::new(&c));
    let answer = explore::releases(&Endpoints::default(), auth.as_ref(), &args.snap)?;
    if let Some(note) = answer.stopped {
        eprintln!("idiot-store: {note}");
    }
    match answer.history {
        Ok(h) => {
            for r in &h.revisions {
                outln!("{}", revision_line(r));
            }
            for r in &h.releases {
                outln!("{}", release_line(r));
            }
            // the tracks, from the channel map the same credential may read
            if let Some(a) = auth.as_ref() {
                if let Some(t) = explore::tracks_shared(&Endpoints::default(), a, &args.snap)? {
                    for l in track_lines(&t) {
                        outln!("{l}");
                    }
                    if let Some(d) = &t.default {
                        outln!("default-track\t{}", field(d));
                    }
                }
            }
        }
        Err(HistoryRefusal::Permission(p)) => outln!("refused\tpermission\t{p}"),
        Err(HistoryRefusal::NotCollaborator) => outln!("refused\tnot-collaborator"),
        Err(HistoryRefusal::NoCredential) => outln!("refused\tno-credential"),
    }
    Ok(())
}

/// A `result` line of `find`.
fn found_line(f: &find::Found) -> String {
    format!(
        "result\t{}\t{}\t{}\t{}\t{}\t{}\t{}",
        dash(&f.name),
        dash(&f.snap_id),
        dash(&f.publisher),
        if f.verified { "verified" } else { "-" },
        dash(&f.version),
        dash(&f.channel),
        dash(&f.summary)
    )
}

pub fn run_find(args: FindArgs) -> Result<(), Failure> {
    if let Some(c) = find::bad_char(&args.term) {
        return Err(Failure::local(format!(
            "the store doesn't accept {c:?} in a search"
        )));
    }
    let mut auth = credential(&args.cred)?.map(|c| Auth::new(&c));
    if args.private && auth.is_none() {
        return Err(Failure::local("--private needs a credential"));
    }
    let q = find::Query {
        term: &args.term,
        store: args.store.as_deref(),
        arch: args.arch.as_deref(),
        category: args.category.as_deref(),
        all_risks: args.all_risks,
        private: args.private,
    };
    for f in find::find(auth.as_mut(), &q)? {
        outln!("{}", found_line(&f));
    }
    Ok(())
}

/// The `track` lines of `t`, the default first.
fn track_lines(t: &tracks::Tracks) -> Vec<String> {
    let mut ordered: Vec<&tracks::Track> = t.tracks.iter().collect();
    ordered.sort_by_key(|x| Some(&x.name) != t.default.as_ref());
    ordered
        .iter()
        .map(|x| {
            format!(
                "track\t{}\t{}\t{}\t{}\t{}",
                field(&x.name),
                dash(&x.status),
                dash(&x.created),
                dash(&x.pattern),
                if Some(&x.name) == t.default.as_ref() {
                    "default"
                } else {
                    "-"
                }
            )
        })
        .collect()
}

pub fn run_tracks(args: InfoArgs) -> Result<(), Failure> {
    if args.into.is_some() || !args.more.is_empty() {
        return Err(Failure::local("tracks takes one snap"));
    }
    let mut auth = credential(&args.cred)?.map(|c| Auth::new(&c));
    let Some((source, t)) = tracks::tracks(auth.as_mut(), &args.snap, args.store.as_deref())?
    else {
        return Err(Failure::not_found(&args.snap));
    };
    match source {
        tracks::Source::Dashboard => outln!("source\tdashboard"),
        tracks::Source::Public(HistoryRefusal::NoCredential) => {
            outln!("source\tpublic\tno-credential")
        }
        tracks::Source::Public(HistoryRefusal::NotCollaborator) => {
            outln!("source\tpublic\tnot-collaborator")
        }
        tracks::Source::Public(HistoryRefusal::Permission(p)) => {
            outln!("source\tpublic\tpermission\t{p}")
        }
    }
    for l in track_lines(&t) {
        outln!("{l}");
    }
    Ok(())
}

pub fn run_probe(args: ProbeArgs) -> Result<(), Failure> {
    let mut auth = credential(&args.cred)?.map(|c| Auth::new(&c));
    for line in query::probe(
        auth.as_mut(),
        &args.snap,
        args.store.as_deref(),
        &args.channel,
        &args.arch,
        args.component.as_deref(),
    )? {
        outln!("{line}");
    }
    Ok(())
}

pub fn run_assertion(args: AssertionArgs) -> Result<(), Failure> {
    let req = assertion::parse(&args.kind, &args.headers).map_err(Failure::local)?;
    let mut auth = credential(&args.cred)?.map(|c| Auth::new(&c));
    let mut fetcher = Fetcher::new(auth.as_mut(), args.store, args.arch)?;
    let req = fetcher.resolve(req)?;
    let got = assertion::fetch(&mut fetcher, &assertion::path(&req), args.chain)?;
    print!("{}", assertion::stream(&got));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use idiot_store::store::query::{parse_store_members, Reply};
    use reqwest::StatusCode;

    fn fixture(name: &str) -> String {
        let path = format!("{}/src/testdata/store/{name}", env!("CARGO_MANIFEST_DIR"));
        std::fs::read_to_string(path).unwrap()
    }

    #[test]
    fn field_keeps_one_field_and_shows_control_characters() {
        assert_eq!(field("a\tb\nc"), "a b c");
        assert_eq!(field("ring\x07 \x1b[31mred"), "ring\\x07 \\x1b[31mred");
        let m = StoreMember {
            username: "u".into(),
            roles: vec!["admin".into()],
            displayname: "Eve\x1b]0;x\x07".into(),
            email: "e@example.com".into(),
        };
        let line = member_line(&m);
        assert!(!line.contains('\x1b') && !line.contains('\x07'));
        assert_eq!(line.split('\t').count(), 5);
    }

    #[test]
    fn answers_written_into_a_directory() {
        let dir = std::env::temp_dir().join(format!("idiot-store-into-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let info = query::snap_info(&json("info-hello-world.json"));
        write_answer(&dir, "hello-world", Ok(Some(info.clone()))).unwrap();
        write_answer(&dir, "nosuchsnap", Ok(None)).unwrap();
        write_answer(
            &dir,
            "broken",
            Err(idiot_store::StoreError::Network("refused".into())),
        )
        .unwrap();
        let got = std::fs::read_to_string(dir.join("info.hello-world")).unwrap();
        assert_eq!(got, super::info_lines(&info));
        assert!(got.starts_with("snap\thello-world\t"), "{got}");
        assert!(got.lines().any(|l| l.starts_with("channel\t")), "{got}");
        assert!(dir.join("info.nosuchsnap.none").exists());
        let fail = std::fs::read_to_string(dir.join("info.broken.fail")).unwrap();
        assert!(fail.contains("refused"), "{fail}");
        assert!(write_answer(&dir, "../x", Ok(None)).is_err());
        let left: Vec<_> = std::fs::read_dir(&dir)
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().starts_with('.'))
            .collect();
        assert!(left.is_empty(), "no temporary file left");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn not_found_is_exit_4() {
        let f = Failure::not_found("hello");
        assert_eq!(f.code, 4);
        assert_eq!(f.message, "hello: not found in this store");
    }

    #[test]
    fn find_and_track_lines() {
        let f = find::Found {
            name: "hello".into(),
            snap_id: "ID".into(),
            publisher: "canonical".into(),
            verified: true,
            version: "2.10".into(),
            channel: "stable".into(),
            summary: String::new(),
        };
        assert_eq!(
            found_line(&f),
            "result\thello\tID\tcanonical\tverified\t2.10\tstable\t-"
        );
        let t = tracks::parse_tracks(&json("channel-map-tracks.json"));
        let l = track_lines(&t);
        assert_eq!(l[0], "track\tlatest\tdefault\t-\t-\tdefault");
        assert_eq!(l[1], "track\t2.0\tactive\t2026-10-15T09:30:00Z\t2.0.*\t-");
        let p = tracks::public_tracks(&json("info-default-track.json"));
        assert!(track_lines(&p)[0].starts_with("track\t24\t-\t-\t-\tdefault"));
    }

    #[test]
    fn component_lines() {
        let map = query::parse_info(&json("info-components.json"));
        let edge = map.iter().find(|c| c.name == "26.10/edge").unwrap();
        assert_eq!(
            component_line(edge, &edge.components[0]),
            format!(
                "component\t26.10/edge\tamd64\t{}\t{}\tkernel-modules\t{}\t-\t{}",
                edge.revision,
                edge.components[0].name,
                edge.components[0].revision,
                edge.components[0].created_at
            )
        );
        let l = map_component_line("pc-kernel", edge, &edge.components[0]);
        assert!(
            l.starts_with("component\tpc-kernel\t26.10/edge\tamd64\t"),
            "{l}"
        );
        assert!(l.ends_with(&format!(
            "\t{}\t{}",
            edge.components[0].size, edge.components[0].sha3_384
        )));
        let stable = map.iter().find(|c| c.name == "latest/stable").unwrap();
        assert!(stable.components.is_empty());
    }

    #[test]
    fn info_lines_unchanged() {
        // the channel lines `store channels` and `store check` read, as before
        let map = query::parse_info(&json("info.json"));
        assert!(map.iter().all(|c| c.components.is_empty()));
        for c in &map {
            assert_eq!(info_line(c).split('\t').count(), 8);
        }
    }

    #[test]
    fn member_lines_without_account_ids() {
        let reply = Reply {
            status: StatusCode::OK,
            body: fixture("store-members.json"),
            wants_refresh: false,
        };
        let lines: Vec<String> = parse_store_members(&reply)
            .unwrap()
            .unwrap()
            .iter()
            .map(member_line)
            .collect();
        assert_eq!(
            lines[0],
            "member\talice-example\tadmin,review,view\tAlice Example\talice@example.com"
        );
        assert_eq!(lines.len(), 3);
        assert!(lines.iter().all(|l| !l.contains("AccountId")));
    }

    #[test]
    fn member_fields_stay_on_one_line() {
        let m = StoreMember {
            username: "x".into(),
            roles: vec!["view".into()],
            displayname: "A\tB\nC".into(),
            email: String::new(),
        };
        assert_eq!(member_line(&m), "member\tx\tview\tA B C\t");
    }

    fn json(name: &str) -> serde_json::Value {
        serde_json::from_str(&fixture(name)).unwrap()
    }

    #[test]
    fn info_lines() {
        let lines: Vec<String> = query::parse_info(&json("info.json"))
            .iter()
            .map(info_line)
            .collect();
        assert_eq!(
            lines,
            [
                // info.json predates fields=type: the type column is empty;
                // only the stable entry gives a confinement
                "channel\tlatest/edge\tarm64\t4\t0.4\t2026-10-03T10:00:00.000000+00:00\t\t",
                "channel\tlatest/stable\tamd64\t3\t0.3\t2026-10-02T10:00:00.000000+00:00\t\tclassic",
            ]
        );
    }

    #[test]
    fn channel_map_lines() {
        let j = json("channel-map.json");
        let meta = explore::parse_meta(&j);
        assert_eq!(
            snap_line("ce-dummy", &meta),
            "snap\tce-dummy\tSnapIdCeDummyXXXXXXXXXXXXXXXXXXX\ttest-user\tprivate\tCE dummy"
        );
        let map = query::parse_info(&j);
        let edge = map.iter().find(|c| c.name == "latest/edge").unwrap();
        assert_eq!(
            map_line("ce-dummy", edge),
            format!("channel\tce-dummy\tlatest/edge\tarm64\t4\t0.4\t2026-10-03T10:00:00.000000+00:00\t2026-10-03T09:00:00.000000+00:00\tapp\tcore24\tstrict\t1*\t8192\t{}", "ab".repeat(48))
        );
        let base = query::parse_info(&json("channel-map-base.json"));
        assert_eq!(
            map_line("example-base", &base[0]).split('\t').nth(9),
            Some("-")
        );
    }

    #[test]
    fn release_lines() {
        let mut h = explore::History::default();
        explore::parse_releases_page(&json("releases.json"), &mut h);
        let unreleased = h.revisions.iter().find(|r| r.revision == 5).unwrap();
        assert_eq!(
            revision_line(unreleased),
            format!("revision\t5\t0.5\tamd64,arm64\tPublished\t2026-10-05T09:00:00Z\tcore24\tstrict\tdevel\t1*\t8192\t{}", "cd".repeat(48))
        );
        let lines: Vec<String> = h.releases.iter().map(release_line).collect();
        assert!(lines
            .contains(&"release\tlatest/beta\tamd64\t-\t2026-10-02T11:00:00Z\t-\t-".to_string()));
        assert!(lines
            .contains(&"release\tlatest/edge\tarm64\t4\t2026-10-03T10:00:00Z\t-\t30".to_string()));
        assert!(lines.contains(
            &"release\tlatest/edge/fix-1\tarm64\t4\t2026-10-04T10:00:00Z\t2026-11-03T10:00:00Z\t-"
                .to_string()
        ));
    }

    #[test]
    fn store_snap_lines_keep_their_first_fields() {
        let reply = Reply {
            status: StatusCode::OK,
            body: fixture("store-snaps.json"),
            wants_refresh: false,
        };
        let lines: Vec<String> = query::parse_store_snaps(&reply)
            .unwrap()
            .unwrap()
            .iter()
            .map(store_snap_line)
            .collect();
        assert_eq!(
            lines,
            [
                "snap\tcore\tpublisher\tpublic\tSnapIdCoreXXXXXXXXXXXXXXXXXXXXXX\tstable\t1\t1",
                "snap\thello-team\ttest-user\tprivate\tSnapIdHelloTeamXXXXXXXXXXXXXXXXX\tstable\t3\t0.3",
            ]
        );
        let none = StoreSnap {
            name: "x".into(),
            owner: "o".into(),
            private: false,
            snap_id: String::new(),
            latest: None,
        };
        assert_eq!(store_snap_line(&none), "snap\tx\to\tpublic\t-\t-\t-\t-");
    }

    #[test]
    fn refusals_printed() {
        assert_eq!(
            refusal_line(Refusal::Permission("store_admin".into())),
            "refused\tpermission\tstore_admin"
        );
        assert_eq!(refusal_line(Refusal::NotAdmin), "refused\tnot-admin");
    }
}
