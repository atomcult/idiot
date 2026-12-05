//! `ui draft`: the draft sheet, the whole of an unsigned model,
//! system-user or validation set on one screen, checked as it is edited.
//!
//! ```text
//! idiot-helper ui draft <draft.json> --type <t> --result <file>
//!     [--mode new|edit] [--arch <a>] [--choices <dir>] [--given h,…]
//!     [--kept h,…] [--problems <file>] [--pending <file>]
//!     [--snaps-cmd <cmd>] [--channels-cmd <cmd>] [--accounts-cmd <cmd>]
//!     [--until-for <length>]
//! ```
//!
//! A leaf, as fzf is: the shell fills in the draft (defaults, the store's
//! values), the sheet edits it, and the shell does the rest (the store's
//! fill-ins for what changed, the password). On `w` it prints the draft on
//! stdout and writes the result file:
//!   password=keep|ask|none               (a system-user)
//!   sign=1                               (`s`: sign it after writing)
//!   cred=<name>                          (the saved credential whose account
//!                                         was picked, when not the one in use)
//!   snap <name> <channel> <new|changed>  (each snap the shell looks up:
//!                                         channel may be empty or invalid)
//! and exits 0; Escape exits 1, writing neither.
//!
//! - `--choices <dir>` holds the fixed choices, one per line: `grade`,
//!   `models`, `ssh-keys` (`file\tcomment\tkey`), `next` (`r\t<seq>\t<rev>`
//!   and `s\t<seq>\t`), `was` (`revision\t<n>`, the file's), `essentials`
//!   (`kind\tbase\trole\tname\tchannel`: what each base proposes, for
//!   the base menu).
//! - `--given`/`--kept`: headers given on the command line, or read from
//!   the file being edited.
//! - `--problems`: `level\tat\tmessage` lines the shell found (the store's),
//!   marked like the check's until that row changes.
//! - `--pending`: `name\tchannel` lines, the snaps waiting for a lookup
//!   (a model's proposals before the store answers, or a snap the store
//!   couldn't fill in); a model's channel is its default-channel.
//! - `--snaps-cmd`/`--channels-cmd`: shell commands listing the snaps the
//!   credential sees (TSV, the name first) and a snap's channels (TSV:
//!   channel, arch, revision, version; `--arch <a> <snap>` is appended),
//!   run the first time a menu needs them, in the background.
//! - `--accounts-cmd`: a shell command listing the saved credentials (TSV:
//!   name, account ID, store ID, expiry, account state (empty, `stale`,
//!   or why the store couldn't say); `idiot auth list --tsv --fetch`),
//!   run the first time an account header's menu opens; `--choices` may
//!   hold `cred`, the name of the credential in use, and `names`
//!   (`account\tusername\tcredential`: whose each saved login's account is,
//!   from its cached status), merged with the accounts list's sixth field.
//! - `--until-for <length>` (a system-user): `until` is that length
//!   (`1d`, `8h`) after `since` and moves with it, until it is set as a
//!   date or time (a typed one, `e`, `d`).
//!
//! It never sees a password (only whether to ask for one) and makes no
//! network calls of its own.

use super::sheet::{Fold, Load};
use super::theme::Theme;
use super::widgets::{self, Chrome, Input};
use super::{Flow, Screen};
use crate::draft::{self as d, Problem};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Clear, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::process::{Command, Stdio};

// ---- the draft, as records ------------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum HVal {
    S(String),
    L(Vec<String>),
    /// JSON idiot doesn't model: shown, edited only in the editor.
    X(String),
}

#[derive(Clone, Debug, PartialEq)]
struct Snap {
    name: String,
    fields: Vec<(String, String)>,
    raw: Vec<(String, String)>,
}

impl Snap {
    fn get(&self, f: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(k, _)| k == f)
            .map(|(_, v)| v.as_str())
    }

    fn set(&mut self, f: &str, v: &str) {
        match self.fields.iter_mut().find(|(k, _)| k == f) {
            Some(slot) => slot.1 = v.into(),
            None => self.fields.push((f.into(), v.into())),
        }
    }

    fn unset(&mut self, f: &str) {
        self.fields.retain(|(k, _)| k != f);
    }
}

#[derive(Clone, Debug, PartialEq)]
struct Draft {
    ty: String,
    headers: Vec<(String, HVal)>,
    snaps: Vec<Snap>,
}

impl Draft {
    fn parse(bytes: &[u8]) -> Result<Draft, String> {
        let recs = d::read(bytes).map_err(|(_, m)| m)?;
        Ok(Draft::from_records(&recs))
    }

    fn from_records(recs: &str) -> Draft {
        let mut dr = Draft {
            ty: String::new(),
            headers: Vec::new(),
            snaps: Vec::new(),
        };
        // a model's validation sets: one value, as the nested rows take it
        let mut vsets: Vec<Value> = Vec::new();
        // where f records go: a snap, or a validation set (a v entry)
        let mut in_other = false;
        for line in recs.lines() {
            let mut p = line.splitn(3, '\t');
            let (tag, a, b) = (
                p.next().unwrap_or(""),
                p.next().unwrap_or(""),
                p.next().unwrap_or(""),
            );
            match tag {
                "t" => dr.ty = a.into(),
                "h" => dr.set(a, Some(HVal::S(b.into()))),
                "l" => match dr.headers.iter_mut().find(|(k, _)| k == a) {
                    Some((_, HVal::L(l))) => l.push(b.into()),
                    _ => dr.set(a, Some(HVal::L(vec![b.into()]))),
                },
                "s" => {
                    in_other = false;
                    dr.snaps.push(Snap {
                        name: a.into(),
                        fields: Vec::new(),
                        raw: Vec::new(),
                    });
                }
                "v" => {
                    in_other = true;
                    vsets.push(serde_json::json!({ "name": a }));
                }
                "f" if in_other => {
                    if let Some(e) = vsets.last_mut() {
                        e[a] = Value::String(b.into());
                    }
                }
                "f" => {
                    if let Some(s) = dr.snaps.last_mut() {
                        s.fields.push((a.into(), b.into()));
                    }
                }
                "x" => {
                    if let Some((name, field)) =
                        a.strip_prefix("snaps[").and_then(|r| r.split_once("]."))
                    {
                        if let Some(s) = dr.snaps.iter_mut().find(|s| s.name == name) {
                            s.raw.push((field.into(), b.into()));
                            continue;
                        }
                    }
                    if let Some((name, field)) = a
                        .strip_prefix("validation-sets[")
                        .and_then(|r| r.split_once("]."))
                    {
                        let v = serde_json::from_str(b).unwrap_or(Value::Null);
                        if let Some(e) = vsets.iter_mut().rev().find(|e| e["name"] == name) {
                            e[field] = v;
                        }
                    } else if b == "[]" && is_list(&dr.ty, a) {
                        // a list the draft has with nothing in it
                        dr.set(a, Some(HVal::L(Vec::new())));
                    } else {
                        dr.set(a, Some(HVal::X(b.into())));
                    }
                }
                _ => {}
            }
        }
        if !vsets.is_empty() {
            dr.set(
                "validation-sets",
                Some(HVal::X(Value::Array(vsets).to_string())),
            );
        }
        dr
    }

    fn records(&self) -> String {
        let mut out = format!("t\t{}\n", self.ty);
        for (h, v) in &self.headers {
            match v {
                HVal::S(s) => out += &format!("h\t{h}\t{s}\n"),
                // an empty list has no items to give records
                HVal::L(l) if l.is_empty() => out += &format!("x\t{h}\t[]\n"),
                HVal::L(l) => {
                    for i in l {
                        out += &format!("l\t{h}\t{i}\n");
                    }
                }
                HVal::X(j) => out += &format!("x\t{h}\t{j}\n"),
            }
        }
        for s in &self.snaps {
            out += &format!("s\t{}\n", s.name);
            for (f, v) in &s.fields {
                out += &format!("f\t{f}\t{v}\n");
            }
        }
        for s in &self.snaps {
            for (f, j) in &s.raw {
                out += &format!("x\tsnaps[{}].{f}\t{j}\n", s.name);
            }
        }
        out
    }

    fn json(&self) -> Result<String, String> {
        d::write(&self.ty, &self.records()).map_err(|(_, m)| m)
    }

    fn get(&self, h: &str) -> Option<&HVal> {
        self.headers.iter().find(|(k, _)| k == h).map(|(_, v)| v)
    }

    fn scalar(&self, h: &str) -> Option<&str> {
        match self.get(h) {
            Some(HVal::S(s)) => Some(s),
            _ => None,
        }
    }

    /// Set header `h` (in place, else last); `None` removes it.
    fn set(&mut self, h: &str, v: Option<HVal>) {
        match (self.headers.iter().position(|(k, _)| k == h), v) {
            (Some(i), Some(v)) => self.headers[i].1 = v,
            (Some(i), None) => {
                self.headers.remove(i);
            }
            (None, Some(v)) => self.headers.push((h.into(), v)),
            (None, None) => {}
        }
    }

    fn set_str(&mut self, h: &str, v: &str) {
        self.set(h, (!v.is_empty()).then(|| HVal::S(v.into())));
    }

    fn snap(&self, name: &str) -> Option<&Snap> {
        self.snaps.iter().find(|s| s.name == name)
    }

    fn snap_mut(&mut self, name: &str) -> Option<&mut Snap> {
        self.snaps.iter_mut().find(|s| s.name == name)
    }
}

/// A model's headers and snaps the old format has no room for.
type Stash = (Vec<(String, HVal)>, Vec<Snap>);

// ---- what each type shows ---------------------------------------------------

/// Headers of the table with rows of their own, outside the template: a
/// model's authorities (a section), and entries.
const UNLISTED: &[&str] = &[
    "serial-authority",
    "system-user-authority",
    "preseed-authority",
    "validation-sets",
    "groups",
    "snaps",
    "views",
    "storage",
];

/// The rows a type always shows, in order: its headers
/// ([`d::headers`]), with `@kind`, `@password` and `@next` the sheet's
/// own (the model's kind for `classic`, whether to set a password for
/// `password`, a validation set's next revision or sequence before its
/// `sequence`).
fn template(ty: &str) -> Vec<&'static str> {
    let mut rows = Vec::new();
    for h in d::headers(ty) {
        match h.name {
            n if UNLISTED.contains(&n) => {}
            "classic" => rows.push("@kind"),
            "password" => rows.push("@password"),
            "sequence" => rows.extend(["@next", "sequence"]),
            n => rows.push(n),
        }
    }
    rows
}

/// What a header is for, in a line or two: the pane beside the rows says
/// it. Empty for one the sheet has nothing to add to.
fn describe(ty: &str, h: &str) -> &'static str {
    let name = match h {
        "@kind" => "classic",
        "@password" => "password",
        n => n,
    };
    d::header(ty, name).map_or("", |h| h.about)
}

/// Whether the sheet marks the header as one the assertion can't be
/// without (where it applies: `required_here`).
fn required(ty: &str, h: &str) -> bool {
    d::header(ty, h)
        .is_some_and(|h| h.required && !matches!(h.kind, d::HKind::Entries | d::HKind::Doc))
}

/// Headers holding a time, shown for a person (`Fri 4 Dec 2026, 09:00 UTC`).
fn is_time(ty: &str, h: &str) -> bool {
    d::header(ty, h).is_some_and(|h| h.kind == d::HKind::Time)
}

/// Headers the sheet edits as a comma-separated list.
fn is_list(ty: &str, h: &str) -> bool {
    h != "series"
        && d::header(ty, h)
            .is_some_and(|h| matches!(h.kind, d::HKind::List | d::HKind::Accounts { .. }))
}

/// A model's headers naming who else may sign for its devices: a section
/// of their own in the sheet.
const AUTHORITIES: [&str; 3] = [
    "serial-authority",
    "system-user-authority",
    "preseed-authority",
];

/// What an unset authority header means.
const BRAND_ALONE: &str = "the brand alone";

/// A header's name as snapd reads one: lowercase letters, digits and '-'.
fn header_name(n: &str) -> bool {
    n.as_bytes().first().is_some_and(u8::is_ascii_lowercase)
        && n.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// The bases a model can have (Canonical's), newest first.
const BASES: [&str; 6] = ["core26", "core24", "core22", "core20", "core18", "core16"];

/// A base whose models take the old format: `gadget`, `kernel` and
/// `required-snaps` headers instead of `snaps`, and no `grade`.
fn old_base(b: &str) -> bool {
    matches!(b, "core16" | "core18")
}

/// A channel's track (`latest` for a bare risk).
fn track_of(ch: &str) -> &str {
    match ch.split_once('/') {
        Some((t, _)) => t,
        None if matches!(ch, "stable" | "candidate" | "beta" | "edge" | "") => "latest",
        None => ch,
    }
}

#[derive(Clone, Debug, PartialEq)]
enum Row {
    Header(String),
    /// A heading over the rows that follow it.
    Section(&'static str),
    /// A list of entries, by its path (`validation-sets`,
    /// `snaps.hello.components`): its heading.
    List(String),
    /// An entry of a list, by its path (`validation-sets.0`).
    Entry(String),
    /// A key of an entry, by its path (`validation-sets.0.mode`).
    Field(String),
    SnapsHead,
    Snap(String),
    /// A confdb schema's view, by name.
    View(String),
    /// A confdb schema's storage.
    Storage,
}

/// A confdb schema's views (name, rule count, summary), from its `views`.
fn confdb_views(dr: &Draft) -> Vec<(String, usize, String)> {
    let Some(HVal::X(j)) = dr.get("views") else {
        return Vec::new();
    };
    let Ok(serde_json::Value::Object(views)) = serde_json::from_str::<serde_json::Value>(j) else {
        return Vec::new();
    };
    views
        .iter()
        .map(|(n, v)| {
            let rules = v
                .get("rules")
                .and_then(|r| r.as_array())
                .map_or(0, Vec::len);
            let summary = v
                .get("summary")
                .and_then(|s| s.as_str())
                .unwrap_or("")
                .to_string();
            (n.clone(), rules, summary)
        })
        .collect()
}

/// A confdb schema's storage: its top-level entries.
fn confdb_storage(dr: &Draft) -> Vec<String> {
    let Some(HVal::X(j)) = dr.get("storage") else {
        return Vec::new();
    };
    match serde_json::from_str::<serde_json::Value>(j) {
        Ok(serde_json::Value::Object(o)) => o.keys().cloned().collect(),
        _ => Vec::new(),
    }
}

/// A problem's row: the header it names (or the one its path starts
/// with), the snap of `snaps[<name>]…`, the snaps heading for `snaps`.
fn row_for(at: &str, rows: &[Row]) -> usize {
    if let Some(rest) = at.strip_prefix("views.") {
        let name = rest.split(['.', '[']).next().unwrap_or("");
        if let Some(i) = rows.iter().position(|r| *r == Row::View(name.into())) {
            return i;
        }
    }
    if at == "views" {
        if let Some(i) = rows.iter().position(|r| matches!(r, Row::View(_))) {
            return i;
        }
    }
    if at == "storage" || at.starts_with("storage.") {
        if let Some(i) = rows.iter().position(|r| *r == Row::Storage) {
            return i;
        }
    }
    if let Some(rest) = at.strip_prefix("snaps[") {
        let name = rest.split(']').next().unwrap_or("");
        if let Some(i) = rows.iter().position(|r| *r == Row::Snap(name.into())) {
            return i;
        }
    }
    for list in ["validation-sets", "groups"] {
        let Some(rest) = at.strip_prefix(list) else {
            continue;
        };
        // the entry, when the path names it by its place
        let entry = rest
            .strip_prefix('[')
            .and_then(|r| r.split(']').next())
            .filter(|i| i.parse::<usize>().is_ok())
            .and_then(|i| {
                rows.iter()
                    .position(|r| *r == Row::Entry(format!("{list}.{i}")))
            });
        if let Some(i) = entry.or_else(|| rows.iter().position(|r| *r == Row::List(list.into()))) {
            return i;
        }
    }
    if at == "snaps" || at.starts_with("snaps[") {
        if let Some(i) = rows.iter().position(|r| *r == Row::SnapsHead) {
            return i;
        }
    }
    let h = match at {
        "classic" => "@kind",
        "password" => "@password",
        a => a,
    };
    rows.iter()
        .position(|r| match r {
            Row::Header(k) => {
                k == h
                    || h.strip_prefix(k.as_str())
                        .is_some_and(|r| r.starts_with('[') || r.starts_with('.'))
            }
            _ => false,
        })
        .unwrap_or(0)
}

// ---- menus and the store lists ----------------------------------------------

#[derive(Clone, Debug, PartialEq)]
enum Purpose {
    /// One of a header's fixed values.
    Pick(String),
    /// Some of a list header's values (models, ssh-keys).
    Some(String),
    Kind,
    Base,
    Password,
    Next,
    AddSnap,
    Channel(String),
    /// brand-id, authority-id or account-id: a saved login's account.
    Account(String),
    /// A system-user's until: a length after since, or a date or time.
    Until,
    /// A system-user's since: a date or time.
    Since,
    /// A model's serial-, system-user- or preseed-authority: accounts,
    /// or none (the brand alone), or any (`*`, system users only).
    Authorities(String),
    /// A header by name, for `a` on a header row.
    AddHeader,
    /// An entry for the list at this path, from what is typed.
    AddEntry(String),
}

type Menu = super::sheet::Menu<Purpose>;

// ---- the sheet --------------------------------------------------------------

enum Mode {
    Browse,
    Edit(String, Input),
    Menu(Box<Menu>),
    Confirm,
}

pub struct Sheet {
    t: Theme,
    draft: Draft,
    orig: Draft,
    edit: bool,
    arch: String,
    given: BTreeSet<String>,
    kept: BTreeSet<String>,
    choices: HashMap<String, Vec<String>>,
    /// The shell's problems (the store's), until their row changes.
    store: Vec<Problem>,
    /// Snaps the shell is to look up, with the channel to use (a
    /// validation set's: its draft has no channel).
    pending: BTreeMap<String, String>,
    /// The pending snaps the sheet opened with (a new model's proposals):
    /// not the user's changes.
    orig_pending: BTreeMap<String, String>,
    /// What a model left behind on its way to the old format (core16,
    /// core18): its grade and storage-safety, and the snaps that became
    /// required-snaps, put back on the way out of it.
    stash: Option<Stash>,
    /// Extras (console-conf) a base pick took out as proposed: a later
    /// base that proposes them brings them back.
    dropped: BTreeSet<String>,
    snaps_cmd: Option<String>,
    channels_cmd: Option<String>,
    accounts_cmd: Option<String>,
    /// The saved credential whose account was picked, when it isn't the
    /// one in use (`cred=` in the result).
    switch_cred: Option<String>,
    /// Store lists already fetched: "snaps", "channels <snap>", "accounts".
    cache: HashMap<String, Vec<String>>,
    password: &'static str,
    orig_password: &'static str,
    /// A system-user's until as a length after since (seconds): it moves
    /// with since. None when until is a date or time.
    until_len: Option<i64>,
    /// authority-id is the account header's (brand-id, or account-id) and
    /// follows it: shown as "same as …".
    auth_linked: bool,
    /// A validation set's choice in the next row (s, r or n), once made
    /// or found: with choices that have no numbers yet it is all there is.
    next_key: Option<String>,
    problems: Vec<Problem>,
    rows: Vec<Row>,
    state: ListState,
    mode: Mode,
    message: Option<(String, bool)>,
    help: bool,
    editor: String,
    work: std::path::PathBuf,
    out: Option<String>,
    /// `s`: sign the draft after writing it (the shell does).
    sign: bool,
    /// The entries unfolded into their keys.
    fold: Fold,
    /// The document Enter asked the editor for (its path), until the
    /// screen is suspended for it.
    doc_edit: Option<String>,
}

const USER_KEYS: [(&str, &str); 6] = [
    ("Enter", "edit"),
    ("a", "add header"),
    ("e", "editor"),
    ("w/s", "write/sign"),
    ("Esc", "cancel"),
    ("?", "keys"),
];

const CONTROL_KEYS: [(&str, &str); 6] = [
    ("Enter", "edit"),
    ("a", "add header"),
    ("e", "editor"),
    ("w", "write"),
    ("Esc", "cancel"),
    ("?", "keys"),
];

const CONFDB_KEYS: [(&str, &str); 7] = [
    ("Enter", "edit"),
    ("a", "add header"),
    ("d", "remove view"),
    ("e", "editor"),
    ("w/s", "write/sign"),
    ("Esc", "cancel"),
    ("?", "keys"),
];

const KEYS: [(&str, &str); 7] = [
    ("Enter", "edit"),
    ("a", "add header"),
    ("d", "remove"),
    ("e", "editor"),
    ("w/s", "write/sign"),
    ("Esc", "cancel"),
    ("?", "keys"),
];

const ENTRY_KEYS: [(&str, &str); 8] = [
    ("Enter", "keys / edit"),
    ("← →", "fold"),
    ("a", "add"),
    ("d", "remove"),
    ("e", "editor"),
    ("w/s", "write/sign"),
    ("Esc", "cancel"),
    ("?", "keys"),
];

const CONTROL_ENTRY_KEYS: [(&str, &str); 8] = [
    ("Enter", "keys / edit"),
    ("← →", "fold"),
    ("a", "add"),
    ("d", "remove"),
    ("e", "editor"),
    ("w", "write"),
    ("Esc", "cancel"),
    ("?", "keys"),
];

// The footer while a menu is open: what the menu's title used to say.
const MENU_KEYS: [(&str, &str); 3] = [("Enter", "pick"), ("type", "filter"), ("Esc", "back")];
const MENU_TYPED_KEYS: [(&str, &str); 3] = [
    ("Enter", "pick"),
    ("type", "filter, or a value"),
    ("Esc", "back"),
];
const MENU_SOME_KEYS: [(&str, &str); 4] = [
    ("Space", "choose"),
    ("Enter", "done (none chosen: leave it out)"),
    ("type", "filter"),
    ("Esc", "back"),
];
const MENU_SOME_TYPED_KEYS: [(&str, &str); 4] = [
    ("Space", "choose"),
    ("Enter", "done (none chosen: leave it out)"),
    ("type", "filter, or a value"),
    ("Esc", "back"),
];

const SNAP_KEYS: [(&str, &str); 8] = [
    ("Enter", "its keys"),
    ("p", "presence"),
    ("d", "remove"),
    ("a", "add snap"),
    ("e", "editor"),
    ("w/s", "write/sign"),
    ("Esc", "cancel"),
    ("?", "keys"),
];

/// The `?` keys for a draft of type `ty`: only those that apply to it.
fn help_keys(ty: &str) -> Vec<(&'static str, &'static str)> {
    let snaps = matches!(ty, "model" | "validation-set");
    let mut k = vec![
        ("↑↓ k j", "move"),
        ("Ctrl-N/P Alt-J/K", "move, also in a menu or while typing"),
        ("PgUp PgDn", "move by ten"),
        ("Enter", "edit the value, or pick from its choices"),
        ("Esc", "while editing: put the value back"),
        ("Ctrl-U", "while editing: clear the value"),
    ];
    if snaps {
        k.push((
            "a on the snaps",
            "add a snap (the store's, or a typed name)",
        ));
        k.push((
            "Enter on a snap",
            "its keys as rows: the channel first, then the rest",
        ));
    }
    if ty != "system-user" {
        k.push((
            "Enter / → ←",
            "on an entry: show its keys as rows / the same, and fold them",
        ));
        k.push(("a in a list", "add an entry to it"));
        k.push((
            "d on an entry",
            "remove it; on one of its keys: clear the key",
        ));
    }
    k.push(("a on a header", "add a header by name"));
    if ty == "model" {
        k.push((
            "Enter on an authority",
            "accounts that may sign too (Space), none for the brand alone",
        ));
    }
    k.push(match ty {
        "validation-set" | "confdb-schema" => (
            "Enter on account-id",
            "a saved login's account, or type one",
        ),
        _ => ("Enter on brand-id", "a saved login's account, or type one"),
    });
    k.push(match ty {
        "model" | "validation-set" => ("d", "remove a snap, or clear a header"),
        "confdb-schema" => ("d", "remove a view, or clear a header"),
        _ => ("d", "clear a header"),
    });
    match ty {
        "model" => k.push(("p", "a snap's presence: required or optional")),
        "validation-set" => k.push(("p", "a snap's presence: required, optional or invalid")),
        _ => {}
    }
    k.extend([
        ("e", "open the draft in $VISUAL or $EDITOR"),
        ("w", "write the draft (not while it has errors)"),
    ]);
    // a confdb-control is signed by the device itself
    if ty != "confdb-control" {
        k.push((
            "s",
            "write, then sign it (the key and passphrase are asked after)",
        ));
    }
    k.extend([("Esc", "cancel: nothing is written"), ("?", "these keys")]);
    k
}

/// A span rounded down to its largest whole unit (`1 hour`, `3 days`).
fn rough_span(secs: i64) -> String {
    let (n, unit) = match secs {
        s if s >= 7 * 86400 => (s / (7 * 86400), "week"),
        s if s >= 86400 => (s / 86400, "day"),
        s if s >= 3600 => (s / 3600, "hour"),
        s => (s / 60, "minute"),
    };
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

impl Sheet {
    fn new(draft: Draft, t: Theme, edit: bool, arch: &str) -> Sheet {
        let password = if draft.get("password").is_some() {
            "keep"
        } else {
            "none"
        };
        let mut s = Sheet {
            t,
            orig: draft.clone(),
            draft,
            edit,
            arch: arch.into(),
            given: BTreeSet::new(),
            kept: BTreeSet::new(),
            choices: HashMap::new(),
            store: Vec::new(),
            pending: BTreeMap::new(),
            orig_pending: BTreeMap::new(),
            stash: None,
            dropped: BTreeSet::new(),
            snaps_cmd: None,
            channels_cmd: None,
            accounts_cmd: None,
            switch_cred: None,
            cache: HashMap::new(),
            password,
            orig_password: password,
            until_len: None,
            auth_linked: false,
            next_key: None,
            problems: Vec::new(),
            rows: Vec::new(),
            state: ListState::default(),
            mode: Mode::Browse,
            message: None,
            help: false,
            editor: editor(),
            work: std::env::temp_dir(),
            out: None,
            sign: false,
            fold: Fold::default(),
            doc_edit: None,
        };
        s.refresh();
        s.state.select(Some(0));
        s.link_authority();
        s
    }

    fn ty(&self) -> &str {
        &self.draft.ty
    }

    /// A model or validation set: snaps to add and drop.
    fn has_snaps(&self) -> bool {
        matches!(self.ty(), "model" | "validation-set")
    }

    fn arch(&self) -> String {
        self.draft
            .scalar("architecture")
            .unwrap_or(&self.arch)
            .to_string()
    }

    /// The rows, and the problems, after a change.
    /// The format a system-user's headers need, and the header that needs
    /// it (the table's: 1 for serials, 2 for user-presence).
    fn format_need(&self) -> (u8, &'static str) {
        let of = |h: &str| d::header("system-user", h).map_or(0, |h| h.format);
        if self.draft.get("user-presence").is_some() {
            (of("user-presence"), "user-presence")
        } else if matches!(self.draft.get("serials"), Some(HVal::L(l)) if !l.is_empty()) {
            (of("serials"), "serials")
        } else {
            (0, "")
        }
    }

    /// A system-user's format follows its headers, unless it was given:
    /// raised to what they need, and for a new draft lowered again when
    /// they go (an edit keeps a higher one the assertion had). The same
    /// rule as sh's as_su_format, so the live check has nothing to say
    /// that writing would settle.
    fn settle_format(&mut self) {
        if self.draft.ty != "system-user" || self.given.contains("format") {
            return;
        }
        let have = match self.draft.get("format") {
            None => 0,
            Some(HVal::S(f)) => match f.parse::<u8>() {
                Ok(n) => n,
                Err(_) => return,
            },
            Some(_) => return,
        };
        let need = self.format_need().0;
        if have < need || (!self.edit && have > need) {
            if need == 0 {
                self.draft.headers.retain(|(k, _)| k != "format");
            } else {
                self.draft.set_str("format", &need.to_string());
            }
        }
    }

    fn refresh(&mut self) {
        self.settle_format();
        let ty = self.draft.ty.clone();
        let mut rows: Vec<Row> = Vec::new();
        let classic = self.draft.scalar("classic") == Some("true");
        let old = self.old_format();
        for h in &template(&ty) {
            // one that doesn't apply to the draft as it stands: only
            // while the draft has it
            let applies = match d::header(&ty, h).map(|h| h.when) {
                Some(d::When::Classic) => classic,
                Some(d::When::Old) => old,
                Some(d::When::New) => !old,
                _ => true,
            };
            if !applies && self.draft.get(h).is_none() {
                continue;
            }
            if *h == "@next" && !self.choices.contains_key("next") {
                continue;
            }
            rows.push(Row::Header(h.to_string()));
        }
        let mut extra: Vec<String> = self
            .draft
            .headers
            .iter()
            .map(|(k, _)| k.clone())
            .filter(|k| {
                let confdb_part =
                    ty == "confdb-schema" && matches!(k.as_str(), "views" | "storage");
                !(template(&ty).contains(&k.as_str())
                    || matches!(k.as_str(), "classic" | "password" | "snaps")
                    || (ty == "model" && AUTHORITIES.contains(&k.as_str()))
                    || root_list(&ty, k).is_some()
                    || confdb_part)
            })
            .collect();
        extra.sort();
        rows.extend(extra.into_iter().map(Row::Header));
        if ty == "confdb-schema" {
            rows.push(Row::List("views".into()));
            for (n, _, _) in confdb_views(&self.draft) {
                let p = format!("views.{n}");
                rows.push(Row::View(n));
                self.entry_rows(&p, &SCHEMA_VIEW, &mut rows);
            }
            rows.push(Row::Storage);
        } else if self.has_snaps() && !old {
            let entry = if ty == "model" { &MODEL_SNAP } else { &VS_SNAP };
            rows.push(Row::SnapsHead);
            for s in &self.draft.snaps {
                rows.push(Row::Snap(s.name.clone()));
                self.entry_rows(&format!("snaps.{}", s.name), entry, &mut rows);
            }
        }
        if ty == "confdb-control" {
            rows.push(Row::List("groups".into()));
            self.list_rows("groups", &CONTROL_GROUP, &mut rows);
        }
        // after the snaps, which are what a model is mostly edited for
        if ty == "model" {
            rows.push(Row::List("validation-sets".into()));
            self.list_rows("validation-sets", &MODEL_VSET, &mut rows);
            rows.push(Row::Section("Authority delegation"));
            rows.extend(AUTHORITIES.iter().map(|h| Row::Header(h.to_string())));
        }
        self.rows = rows;
        self.problems = match self.output() {
            Ok(j) => d::problems(j.as_bytes()),
            Err(e) => vec![Problem {
                error: true,
                at: "-".into(),
                msg: e,
            }],
        };
        // a following authority-id with no account yet: the account
        // header's own "required" says it
        if self.auth_linked && self.draft.get("authority-id").is_none() {
            self.problems.retain(|p| p.at != "authority-id");
        }
        let n = self.rows.len();
        if let Some(i) = self.state.selected() {
            self.state.select(Some(i.min(n.saturating_sub(1))));
        }
    }

    /// The draft as written: without its password when it is to go.
    fn output(&self) -> Result<String, String> {
        if self.password == "none" && self.draft.get("password").is_some() {
            let mut d = self.draft.clone();
            d.set("password", None);
            return d.json();
        }
        self.draft.json()
    }

    fn is_pending(&self, name: &str) -> bool {
        self.pending.contains_key(name)
            || self
                .draft
                .snap(name)
                .is_some_and(|s| s.get("id").is_none_or(str::is_empty))
    }

    /// A problem the shell's fill-ins may settle (a snap it is to look up,
    /// or the model's list of snaps while one is waiting).
    fn waits(&self, p: &Problem) -> bool {
        if let Some(rest) = p.at.strip_prefix("snaps[") {
            return self.is_pending(rest.split(']').next().unwrap_or(""));
        }
        p.at == "snaps"
            && self.ty() == "model"
            && self.draft.snaps.iter().any(|s| self.is_pending(&s.name))
    }

    /// An error that keeps `w` from writing: the shell's always, the
    /// check's unless the fill-ins may settle it.
    fn blocks(&self, p: &Problem) -> bool {
        p.error && (self.store.iter().any(|q| std::ptr::eq(q, p)) || !self.waits(p))
    }

    /// Every problem: the check's, then the shell's.
    fn all(&self) -> impl Iterator<Item = &Problem> {
        self.problems.iter().chain(self.store.iter())
    }

    /// The errors that keep `w` from writing.
    fn blocking(&self) -> usize {
        self.problems
            .iter()
            .filter(|p| p.error && !self.waits(p))
            .count()
            + self.store.iter().filter(|p| p.error).count()
    }

    fn row_problems(&self, i: usize) -> Vec<&Problem> {
        self.all()
            .filter(|p| row_for(&p.at, &self.rows) == i)
            .collect()
    }

    fn changed(&self) -> bool {
        self.draft != self.orig
            || self.password != self.orig_password
            || self
                .pending
                .iter()
                .any(|(n, c)| self.orig.snap(n).is_some() && self.orig_pending.get(n) != Some(c))
    }

    /// What is pending now is what the sheet opened with.
    fn keep_pending(&mut self) {
        self.orig_pending = self.pending.clone();
    }

    /// Forget the shell's problems at `at` (a header, or snaps[<name>]).
    fn clear_store(&mut self, at: &str) {
        self.store
            .retain(|p| p.at != at && !p.at.starts_with(&format!("{at}.")));
    }

    fn read_only(&self, h: &str) -> bool {
        let next = self.choices.contains_key("next");
        match h {
            // what idiot settles when writing
            _ if d::header(self.ty(), h).is_some_and(|h| h.filled) => true,
            // always 16: one that isn't can be put right
            "series" => self.series_is_16(),
            "sequence" if self.ty() == "validation-set" => {
                next || (!self.edit && !self.given.contains(h))
            }
            "revision" if self.ty() == "validation-set" => next,
            _ => false,
        }
    }

    fn series_is_16(&self) -> bool {
        match self.draft.get("series") {
            Some(HVal::S(s)) => s == "16",
            Some(HVal::L(l)) => l.len() == 1 && l[0] == "16",
            _ => false,
        }
    }

    fn selected_row(&self) -> Option<Row> {
        self.state
            .selected()
            .and_then(|i| self.rows.get(i))
            .cloned()
    }

    fn move_by(&mut self, delta: isize) {
        let n = self.rows.len() as isize;
        if n == 0 {
            return;
        }
        let cur = self.state.selected().unwrap_or(0) as isize;
        self.state
            .select(Some((cur + delta).clamp(0, n - 1) as usize));
    }

    fn say(&mut self, m: impl Into<String>, warning: bool) {
        self.message = Some((m.into(), warning));
    }

    // ---- values as shown -------------------------------------------------

    fn key_comment(&self, key: &str) -> String {
        self.choices
            .get("ssh-keys")
            .and_then(|l| {
                l.iter().find_map(|line| {
                    let mut p = line.splitn(3, '\t');
                    let (file, comment, k) = (p.next()?, p.next()?, p.next()?);
                    (k == key).then(|| {
                        if comment.is_empty() {
                            file.to_string()
                        } else {
                            comment.to_string()
                        }
                    })
                })
            })
            .unwrap_or_else(|| {
                let short: String = key.chars().take(24).collect();
                format!("{short}…")
            })
    }

    fn next_choices(&self) -> Vec<(String, String, String, String)> {
        self.choices
            .get("next")
            .into_iter()
            .flatten()
            .filter_map(|l| {
                let mut p = l.split('\t');
                let (k, seq, rev) = (p.next()?, p.next()?, p.next().unwrap_or(""));
                let label = match (k, seq.is_empty(), self.edit) {
                    ("n", ..) => format!("sequence {seq} (new)"),
                    ("r", true, _) => "new revision of the latest sequence".into(),
                    ("r", false, true) => format!("next revision {rev} of sequence {seq}"),
                    ("r", false, false) => format!("revision {rev} of sequence {seq}"),
                    (_, true, _) => "new sequence".into(),
                    _ => format!("new sequence {seq}"),
                };
                Some((k.to_string(), seq.to_string(), rev.to_string(), label))
            })
            .collect()
    }

    /// The next row's choice: the one made, else the one the draft's
    /// sequence and revision are, else (a new set) the first.
    fn next_current(&self) -> Option<(String, String, String, String)> {
        let all = self.next_choices();
        if let Some(c) = self
            .next_key
            .as_ref()
            .and_then(|k| all.iter().find(|c| &c.0 == k))
        {
            return Some(c.clone());
        }
        let seq = self.draft.scalar("sequence").unwrap_or("");
        let rev = self.draft.scalar("revision").unwrap_or("");
        all.iter()
            .find(|(k, s, r, _)| s == seq && if k == "r" { r == rev } else { rev.is_empty() })
            .or(if self.edit { None } else { all.first() })
            .cloned()
    }

    /// The next row's choice has no numbers yet (the name or account
    /// changed in the sheet, or wasn't known): they are settled when
    /// writing.
    fn next_unsettled(&self) -> bool {
        self.ty() == "validation-set" && self.next_current().is_some_and(|(_, s, ..)| s.is_empty())
    }

    /// A new validation set's account or name changed: the store was
    /// asked about another, so the choices lose their numbers.
    fn next_renamed(&mut self, h: &str) {
        if self.edit
            || self.ty() != "validation-set"
            || !matches!(h, "name" | "account-id")
            || !self.choices.contains_key("next")
        {
            return;
        }
        let k = self.next_current().map(|c| c.0).filter(|k| k == "r");
        self.next_key = Some(k.unwrap_or_else(|| "s".into()));
        self.choices
            .insert("next".into(), vec!["s\t\t".into(), "r\t\t".into()]);
    }

    /// A header's value as shown, or None for "(required)"/"(optional)".
    fn shown(&self, h: &str) -> Option<String> {
        match h {
            "base" if self.draft.get("base").is_none() && self.old_format() => {
                Some("core16 (no base header)".into())
            }
            "authority-id" if self.auth_linked => {
                Some(format!("same as {}", self.account_header()))
            }
            "@kind" => Some(
                if self.draft.scalar("classic") == Some("true") {
                    "Classic"
                } else {
                    "Ubuntu Core"
                }
                .into(),
            ),
            "@password" => Some(
                match self.password {
                    "keep" => "keep the one it has",
                    "ask" => "set one when writing",
                    _ => "none (SSH keys only)",
                }
                .into(),
            ),
            "@next" => self.next_current().map(|(.., l)| l),
            a if self.ty() == "model" && AUTHORITIES.contains(&a) => {
                Some(match self.draft.get(a) {
                    None => BRAND_ALONE.into(),
                    Some(HVal::S(s)) if s == "*" => "any account (*)".into(),
                    Some(HVal::S(s)) => s.clone(),
                    Some(HVal::L(l)) if l.is_empty() => "(an empty list)".into(),
                    Some(HVal::L(l)) => l.join(", "),
                    Some(HVal::X(j)) => j.clone(),
                })
            }
            // settled when writing: the draft's numbers are only for now
            "sequence" | "revision" if self.next_unsettled() => None,
            _ => match self.draft.get(h)? {
                HVal::S(s) if is_time(self.ty(), h) => {
                    Some(d::parse_when(s).map_or_else(|| s.clone(), d::fmt_human))
                }
                HVal::S(s) => Some(s.clone()),
                HVal::L(l) if h == "ssh-keys" => Some(
                    l.iter()
                        .map(|k| self.key_comment(k))
                        .collect::<Vec<_>>()
                        .join(", "),
                ),
                HVal::L(l) => Some(l.join(", ")),
                HVal::X(j) => Some(j.clone()),
            },
        }
    }

    /// The row's dim note: where its value came from, and for a
    /// system-user's since and until how far they are from now and since.
    fn note(&self, h: &str) -> Option<String> {
        let notes: Vec<String> = [self.source_note(h), self.time_note(h), self.account_note(h)]
            .into_iter()
            .flatten()
            .collect();
        (!notes.is_empty()).then(|| notes.join(" · "))
    }

    /// Whose account `acct` is, from the saved logins' cached status:
    /// `(username, credentials)`; None when no saved login has it.
    fn account_names(&self, acct: &str) -> Option<(String, Vec<String>)> {
        let mut user = String::new();
        let mut creds: Vec<String> = Vec::new();
        let mut add = |u: &str, c: &str| {
            if user.is_empty() && !u.is_empty() {
                user = u.to_string();
            }
            if !c.is_empty() && !creds.iter().any(|x| x == c) {
                creds.push(c.to_string());
            }
        };
        for l in self.choices.get("names").into_iter().flatten() {
            let f: Vec<&str> = l.split('\t').collect();
            if f.first() == Some(&acct) {
                add(f.get(1).unwrap_or(&""), f.get(2).unwrap_or(&""));
            }
        }
        for l in self.cache.get("accounts").into_iter().flatten() {
            let f: Vec<&str> = l.split('\t').collect();
            if f.get(1) == Some(&acct) {
                add(f.get(5).unwrap_or(&""), f.first().unwrap_or(&""));
            }
        }
        (!creds.is_empty()).then_some((user, creds))
    }

    fn account_note(&self, h: &str) -> Option<String> {
        if !matches!(h, "brand-id" | "authority-id" | "account-id")
            || (h == "authority-id" && self.auth_linked)
        {
            return None;
        }
        let v = self.draft.scalar(h).filter(|v| !v.is_empty())?;
        Some(match self.account_names(v) {
            Some((u, c)) if u.is_empty() => format!("({})", c.join(", ")),
            Some((u, c)) => format!("{u} ({})", c.join(", ")),
            None => "not a saved login".into(),
        })
    }

    fn time_note(&self, h: &str) -> Option<String> {
        if self.ty() != "system-user" {
            return None;
        }
        let t = self.draft.scalar(h).and_then(d::parse_when)?;
        match h {
            "until" => {
                let since = self.draft.scalar("since").and_then(d::parse_when)?;
                (t > since).then(|| format!("+{}", d::human_span(t - since)))
            }
            "since" => {
                let diff = t - d::now();
                if diff.abs() < 60 {
                    None
                } else if diff < 0 {
                    Some(format!("{} ago", rough_span(-diff)))
                } else {
                    Some(format!("in {}", rough_span(diff)))
                }
            }
            _ => None,
        }
    }

    fn until_menu(&self) -> Menu {
        let longest = if self.draft.get("models").is_none() {
            "1 year (the most without models)"
        } else {
            "1 year"
        };
        let c = [
            ("1h", "1 hour"),
            ("8h", "8 hours"),
            ("1d", "1 day"),
            ("1w", "1 week"),
            ("30d", "30 days"),
            ("365d", longest),
        ];
        let mut m = Menu::new(
            "until: how long after since",
            Purpose::Until,
            c.iter()
                .map(|(k, l)| (k.to_string(), l.to_string()))
                .collect(),
        );
        m.typed = true;
        if let Some(l) = self.until_len {
            if let Some((k, _)) = c.iter().find(|(k, _)| d::parse_length(k) == Some(l)) {
                m.select(k);
            }
        }
        m
    }

    fn since_menu(&self) -> Menu {
        let now = d::now();
        let c = [
            (now - 3600, "an hour ago"),
            (now - now.rem_euclid(86400), "start of today (UTC)"),
            (now, "now"),
        ];
        let mut m = Menu::new(
            "since",
            Purpose::Since,
            c.iter()
                .map(|(t, l)| (d::fmt_rfc3339(*t), format!("{l}  {}", d::fmt_rfc3339(*t))))
                .collect(),
        );
        m.typed = true;
        m
    }

    /// Set since, moving until with it when it is a length.
    fn set_since(&mut self, t: i64) {
        self.draft.set_str("since", &d::fmt_rfc3339(t));
        self.clear_store("since");
        if let Some(l) = self.until_len {
            self.draft.set_str("until", &d::fmt_rfc3339(t + l));
            self.clear_store("until");
        }
    }

    fn source_note(&self, h: &str) -> Option<String> {
        if h == "revision" && self.ty() == "model" {
            if let Some(was) = self.choices.get("was").and_then(|l| {
                l.iter()
                    .find_map(|l| l.strip_prefix("revision\t").map(str::to_string))
            }) {
                return Some(format!("file: {was}"));
            }
        }
        // fixed at 16: nothing to say beside it
        if h == "series" && self.read_only(h) {
            return None;
        }
        if h == "format" && self.ty() == "system-user" && !self.given.contains(h) {
            let (need, why) = self.format_need();
            if need > 0 && self.draft.scalar(h) == Some(need.to_string().as_str()) {
                return Some(format!("for {why}"));
            }
        }
        if self.read_only(h) {
            return Some("set when writing".into());
        }
        if matches!(self.draft.get(h), Some(HVal::X(_))) {
            return Some("edit with e".into());
        }
        if self.given.contains(h) {
            return Some("given".into());
        }
        if self.kept.contains(h) {
            return Some("from the file".into());
        }
        None
    }

    fn mark(&self, i: usize) -> Span<'static> {
        let ps = self.row_problems(i);
        if ps.iter().any(|p| self.blocks(p)) {
            Span::styled("✗ ", self.t.error())
        } else if ps.iter().any(|p| !p.error) {
            Span::styled("! ", self.t.warning())
        } else if ps.iter().any(|p| p.error) {
            Span::styled("… ", self.t.dim())
        } else {
            Span::raw("  ")
        }
    }

    /// Whether header `h` must be given: a sheet row (kind, password,
    /// next) always has a value, and a read-only one is set when writing.
    fn required_here(&self, h: &str) -> bool {
        let old = self.old_format();
        match h {
            "grade" if old => false,
            "gadget" | "kernel" if !old => false,
            _ => {
                h.starts_with('@')
                    || self.read_only(h)
                    || required(self.ty(), h)
                    || (h == "distribution" && self.draft.scalar("classic") == Some("true"))
            }
        }
    }

    /// The model's base: its `base`, or core16 for an Ubuntu Core model
    /// with neither a base nor snaps (the old format's oldest).
    fn base(&self) -> String {
        match self.draft.scalar("base") {
            Some(b) => b.to_string(),
            None if self.ty() == "model"
                && self.draft.snaps.is_empty()
                && self.draft.scalar("classic") != Some("true")
                && (self.draft.get("gadget").is_some() || self.draft.get("kernel").is_some()) =>
            {
                "core16".into()
            }
            None => String::new(),
        }
    }

    /// A model in the old format (core16, core18).
    fn old_format(&self) -> bool {
        self.ty() == "model" && old_base(&self.base())
    }

    /// What base `b` proposes for this kind of model: (role, name,
    /// channel), from the shell's essentials table (an empty name: asked
    /// for, no proposal).
    fn essentials(&self, b: &str) -> Vec<(String, String, String)> {
        let kind = if self.draft.scalar("classic") == Some("true") {
            "classic"
        } else {
            "core"
        };
        self.choices
            .get("essentials")
            .into_iter()
            .flatten()
            .filter_map(|l| {
                let f: Vec<&str> = l.split('\t').collect();
                (f.len() >= 5 && f[0] == kind && f[1] == b)
                    .then(|| (f[2].to_string(), f[3].to_string(), f[4].to_string()))
            })
            .collect()
    }

    /// The bases the menu offers for this kind of model.
    fn bases(&self) -> Vec<String> {
        let classic = self.draft.scalar("classic") == Some("true");
        BASES
            .iter()
            .filter(|b| !(classic && old_base(b)))
            .map(|b| b.to_string())
            .collect()
    }

    /// Base `new` picked: the draft out of the old format if it is in it,
    /// the old base's proposals (still in their channel) replaced by the
    /// new one's, a snap the user chose kept and warned about when its
    /// track isn't the new base's, then into the old format for core16
    /// and core18.
    fn pick_base(&mut self, new: &str) {
        let old = self.base();
        if old == new {
            return;
        }
        if old_base(&old) {
            self.leave_old_format(&old);
        }
        let was = self.essentials(&old);
        let now = self.essentials(new);
        self.draft.set_str("base", new);
        // the old base's proposals that are still as proposed go
        for (role, name, ch) in &was {
            if name.is_empty() || now.iter().any(|(_, n, c)| n == name && c == ch) {
                continue;
            }
            let as_proposed = self
                .draft
                .snap(name)
                .is_some_and(|s| s.get("default-channel").unwrap_or("latest/stable") == ch);
            if as_proposed {
                self.draft.snaps.retain(|s| s.name != *name);
                self.pending.remove(name);
                self.clear_store(&format!("snaps[{name}]"));
                if role == "extra" {
                    self.dropped.insert(name.clone());
                }
            }
        }
        for (role, name, ch) in &now {
            if name.is_empty() {
                continue;
            }
            // an extra (console-conf) only in place of one a pick took out
            if role == "extra" && !self.dropped.remove(name) {
                continue;
            }
            let have = match role.as_str() {
                "snapd" | "base" | "extra" => self.draft.snap(name).map(|s| s.name.clone()),
                r => self
                    .draft
                    .snaps
                    .iter()
                    .find(|s| s.get("type") == Some(r))
                    .map(|s| s.name.clone()),
            };
            if let Some(n) = have {
                let mine = self
                    .draft
                    .snap(&n)
                    .and_then(|s| s.get("default-channel"))
                    .unwrap_or("latest/stable")
                    .to_string();
                if track_of(&mine) != track_of(ch) && track_of(ch) != "latest" {
                    self.store.push(Problem {
                        error: false,
                        at: format!("snaps[{n}]"),
                        msg: format!("{n} is in {mine}: {new}'s {role} track is {}", track_of(ch)),
                    });
                }
                continue;
            }
            let mut sn = Snap {
                name: name.clone(),
                fields: Vec::new(),
                raw: Vec::new(),
            };
            match role.as_str() {
                "extra" => {}
                r => sn.set("type", r),
            }
            sn.set("default-channel", ch);
            if role == "extra" {
                sn.set("presence", "optional");
            }
            self.draft.snaps.push(sn);
            self.pending.insert(name.clone(), ch.clone());
        }
        // a base that isn't Canonical's proposes nothing: the model lists
        // it as a snap of type base, looked up when writing
        if now.is_empty() {
            for (name, ty) in [("snapd", "snapd"), (new, "base")] {
                if self.draft.snap(name).is_some() {
                    continue;
                }
                let mut sn = Snap {
                    name: name.into(),
                    fields: Vec::new(),
                    raw: Vec::new(),
                };
                sn.set("type", ty);
                sn.set("default-channel", "latest/stable");
                self.draft.snaps.push(sn);
                self.pending.insert(name.into(), "latest/stable".into());
            }
        }
        if old_base(new) {
            self.enter_old_format(new);
        }
        self.clear_store("base");
    }

    /// The draft into the old format for base `b`: the gadget and kernel
    /// snaps as headers (name=track, no track for latest), the other snaps
    /// but snapd, the base and core as required-snaps; grade,
    /// storage-safety and those snaps kept aside; no base for core16.
    fn enter_old_format(&mut self, b: &str) {
        let mut kept: Vec<(String, HVal)> = Vec::new();
        for h in ["grade", "storage-safety"] {
            if let Some(v) = self.draft.get(h).cloned() {
                kept.push((h.into(), v));
                self.draft.set(h, None);
            }
        }
        let mut moved: Vec<Snap> = Vec::new();
        let mut req: Vec<String> = Vec::new();
        for sn in std::mem::take(&mut self.draft.snaps) {
            let t = sn.get("type").unwrap_or("").to_string();
            let tr = track_of(sn.get("default-channel").unwrap_or("latest/stable")).to_string();
            if matches!(t.as_str(), "gadget" | "kernel") {
                let v = if tr == "latest" {
                    sn.name.clone()
                } else {
                    format!("{}={tr}", sn.name)
                };
                self.draft.set_str(&t, &v);
            } else if !(matches!(t.as_str(), "snapd" | "base" | "core")
                || matches!(sn.name.as_str(), "snapd" | "core")
                || BASES.contains(&sn.name.as_str()))
            {
                req.push(sn.name.clone());
                moved.push(sn);
            }
        }
        self.draft
            .set("required-snaps", (!req.is_empty()).then_some(HVal::L(req)));
        let (mut sk, mut sm) = self.stash.take().unwrap_or_default();
        if sk.is_empty() {
            sk = kept;
        }
        sm.retain(|s| !moved.iter().any(|m| m.name == s.name));
        sm.extend(moved);
        self.stash = Some((sk, sm));
        if b == "core16" {
            self.draft.set("base", None);
        } else {
            self.draft.set_str("base", b);
        }
        // no snap rows in the old format: nothing of theirs to look up
        self.pending.clear();
    }

    /// The draft out of the old format (base `b`): the gadget, kernel and
    /// required-snaps as snaps again (as they were before, if they were),
    /// to be looked up; grade and storage-safety back (grade signed when
    /// there was none).
    fn leave_old_format(&mut self, b: &str) {
        let (kept, moved) = self.stash.take().unwrap_or_default();
        self.draft.set_str("base", b);
        for role in ["gadget", "kernel"] {
            let Some(v) = self.draft.scalar(role).map(str::to_string) else {
                continue;
            };
            self.draft.set(role, None);
            let (name, ch) = match v.split_once('=') {
                Some((n, t)) => (n.to_string(), format!("{t}/stable")),
                None => (v.clone(), "latest/stable".to_string()),
            };
            let mut sn = Snap {
                name: name.clone(),
                fields: Vec::new(),
                raw: Vec::new(),
            };
            sn.set("type", role);
            sn.set("default-channel", &ch);
            self.draft.snaps.push(sn);
            self.pending.insert(name, ch);
        }
        let req = match self.draft.get("required-snaps") {
            Some(HVal::L(l)) => l.clone(),
            _ => Vec::new(),
        };
        self.draft.set("required-snaps", None);
        for n in req {
            let sn = moved
                .iter()
                .find(|m| m.name == n)
                .cloned()
                .unwrap_or_else(|| {
                    let mut sn = Snap {
                        name: n.clone(),
                        fields: Vec::new(),
                        raw: Vec::new(),
                    };
                    sn.set("default-channel", "latest/stable");
                    sn.set("presence", "required");
                    sn
                });
            if sn.get("id").is_none_or(str::is_empty) {
                let ch = sn.get("default-channel").unwrap_or("").to_string();
                self.pending.insert(n.clone(), ch);
            }
            self.draft.snaps.push(sn);
        }
        let mut grade = false;
        for (h, v) in kept {
            grade |= h == "grade";
            self.draft.set(&h, Some(v));
        }
        if !grade && self.draft.get("grade").is_none() {
            self.draft.set_str("grade", "signed");
        }
    }

    /// How many characters of header `h`'s value its row has room for in
    /// a list `width` wide (at least 4).
    fn value_room(&self, h: &str, width: usize) -> usize {
        let note = self.note(h);
        width
            .saturating_sub(21 + note.as_ref().map_or(0, |n| n.chars().count() + 2))
            .max(4)
    }

    fn row_line(&self, i: usize, width: usize) -> Line<'static> {
        let t = self.t;
        let mut spans = vec![self.mark(i)];
        match &self.rows[i] {
            Row::Header(h) => {
                let label = match h.as_str() {
                    "@kind" => "kind",
                    "@password" => "password",
                    "@next" => "next",
                    h => h,
                };
                let ro = self.read_only(h) || (h == "authority-id" && self.auth_linked);
                spans.push(Span::styled(
                    label.to_string(),
                    if ro { t.dim() } else { t.accent() },
                ));
                // required is the default: * marks what may be left out
                let star = !self.required_here(h);
                if star {
                    spans.push(Span::styled(" *", t.dim()));
                }
                let used = label.chars().count() + if star { 2 } else { 0 };
                spans.push(Span::raw(" ".repeat(16usize.saturating_sub(used) + 1)));
                let note = self.note(h);
                let room = self.value_room(h, width);
                if let Mode::Edit(eh, input) = &self.mode {
                    if eh == h {
                        spans.extend(input.spans(t));
                        return Line::from(spans);
                    }
                }
                match self.shown(h) {
                    Some(v) if !v.is_empty() => {
                        // a time too long for the row: the short form
                        let v = match self.draft.scalar(h).and_then(d::parse_when) {
                            Some(tm) if is_time(self.ty(), h) && v.chars().count() >= room => {
                                d::fmt_human_short(tm)
                            }
                            _ => v,
                        };
                        let mut v: String = v.chars().take(room).collect();
                        if v.chars().count() >= room {
                            v.pop();
                            v.push('…');
                        }
                        let w = v.chars().count();
                        spans.push(Span::styled(v, if ro { t.dim() } else { Style::new() }));
                        if let Some(n) = note {
                            spans.push(Span::raw(" ".repeat(room.saturating_sub(w) + 2)));
                            spans.push(Span::styled(n, t.dim()));
                        }
                    }
                    _ => {
                        let what = if ro {
                            "(set when writing)"
                        } else if self.required_here(h) {
                            "(required)"
                        } else {
                            widgets::UNSET
                        };
                        spans.push(Span::styled(what, t.dim()));
                    }
                }
            }
            Row::Section(name) => {
                spans.extend(widgets::section(name, "", width.saturating_sub(3), t));
            }
            row @ (Row::List(_) | Row::Entry(_) | Row::Field(_)) => {
                self.nested_line(row, &mut spans, width);
            }
            Row::View(name) => {
                let (rules, summary) = confdb_views(&self.draft)
                    .into_iter()
                    .find(|(n, _, _)| n == name)
                    .map(|(_, r, s)| (r, s))
                    .unwrap_or_default();
                spans.push(self.fold_mark(&format!("views.{name}")));
                spans.push(Span::styled(format!("{name:<21} "), t.accent()));
                spans.push(Span::raw(format!(
                    "{rules} rule{}  ",
                    if rules == 1 { "" } else { "s" }
                )));
                let room = width.saturating_sub(40);
                let s: String = summary.chars().take(room).collect();
                spans.push(Span::styled(s, t.dim()));
            }
            Row::Storage => {
                spans.push(Span::styled(format!("{:<15} ", "storage"), t.accent()));
                let entries = confdb_storage(&self.draft);
                if entries.is_empty() {
                    spans.push(Span::styled("(required)", t.dim()));
                } else {
                    spans.push(Span::raw(entries.join(", ")));
                }
            }
            Row::SnapsHead => {
                let cols = if self.ty() == "model" {
                    "name / channel / type"
                } else {
                    "name / presence / revision"
                };
                spans.extend(widgets::section(
                    &format!("Snaps ({})", self.draft.snaps.len()),
                    cols,
                    width.saturating_sub(3),
                    t,
                ));
            }
            Row::Snap(name) => {
                let Some(s) = self.draft.snap(name) else {
                    return Line::from(spans);
                };
                let pending = self.is_pending(name);
                if self.ty() == "model" {
                    // required is the default: * marks an optional snap
                    let star = s.get("presence") == Some("optional");
                    spans.push(self.fold_mark(&format!("snaps.{name}")));
                    spans.push(Span::styled(name.to_string(), t.accent()));
                    let mut used = name.chars().count();
                    if star {
                        spans.push(Span::styled(" *", t.dim()));
                        used += 2;
                    }
                    spans.push(Span::raw(" ".repeat(20usize.saturating_sub(used) + 1)));
                    let ch = s.get("default-channel").unwrap_or("-");
                    spans.push(Span::raw(format!("{ch:<14} ")));
                    // the type when it is known (a proposed snap's is),
                    // and what the store is still to give when writing
                    // (the row's marks, fold mark, name and channel take 42)
                    let room = width.saturating_sub(43);
                    let ty = s.get("type").filter(|t| !t.is_empty());
                    match (pending, ty) {
                        (true, Some(ty)) => {
                            let long = format!("{ty} · ID filled on write");
                            let short = format!("{ty} · ID on write");
                            let v = if long.chars().count() <= room {
                                long
                            } else if short.chars().count() <= room {
                                short
                            } else {
                                ty.to_string()
                            };
                            spans.push(Span::styled(v, t.dim()))
                        }
                        (true, None) => spans.push(Span::styled(
                            if room >= 27 {
                                "type and ID filled on write"
                            } else {
                                "filled on write"
                            },
                            t.dim(),
                        )),
                        // snapd's type is its name: nothing to add
                        (false, Some(ty)) if ty != name => {
                            spans.push(Span::styled(ty.to_string(), t.dim()))
                        }
                        _ => {}
                    }
                } else {
                    spans.push(self.fold_mark(&format!("snaps.{name}")));
                    spans.push(Span::styled(format!("{name:<20} "), t.accent()));
                    let presence = s.get("presence").unwrap_or("required");
                    spans.push(Span::raw(format!("{presence:<10} ")));
                    match self.pending.get(name) {
                        Some(ch) => spans.push(Span::styled(
                            format!(
                                "→ {} when writing",
                                if ch.is_empty() { "latest/stable" } else { ch }
                            ),
                            t.dim(),
                        )),
                        None if pending => spans.push(Span::styled("filled on write", t.dim())),
                        None => spans.push(Span::styled(
                            s.get("revision").unwrap_or("any revision").to_string(),
                            t.dim(),
                        )),
                    }
                }
            }
        }
        Line::from(spans)
    }

    /// The pane beside the list (`width`: the list's inner width): what
    /// the highlighted row doesn't already say, then its problems.
    fn detail(&self, width: usize) -> (String, Text<'static>) {
        let t = self.t;
        let Some(i) = self.state.selected() else {
            return (String::new(), Text::default());
        };
        let Some(row) = self.rows.get(i) else {
            return (String::new(), Text::default());
        };
        let mut lines: Vec<Line> = Vec::new();
        let title;
        match row {
            Row::Header(h) => {
                title = h.trim_start_matches('@').to_string();
                if let Some(v) = self.shown(h) {
                    if let Some(HVal::L(l)) = self.draft.get(h) {
                        for item in l {
                            lines.push(Line::from(format!("• {item}")));
                        }
                    } else if h == "authority-id" && self.auth_linked {
                        if let Some(raw) = self.draft.scalar(h) {
                            lines.push(Line::from(raw.to_string()));
                        }
                    } else if is_time(self.ty(), h) {
                        // a time's row is for a person: here, what is written
                        if let Some(raw) = self.draft.scalar(h).filter(|r| *r != v) {
                            lines.push(Line::from(raw.to_string()));
                        }
                    } else if v.chars().count() >= self.value_room(h, width) {
                        // only what the row cut short
                        lines.push(Line::from(v));
                    }
                }
                // what neither the row nor the footer's keys say
                let hint = if self.read_only(h) || matches!(self.draft.get(h), Some(HVal::X(_))) {
                    None
                } else if is_list(self.ty(), h) && self.menu_for(h).is_none() {
                    Some("A comma-separated list.")
                } else {
                    None
                };
                let about = describe(self.ty(), h);
                if !about.is_empty() {
                    if !lines.is_empty() {
                        lines.push(Line::raw(""));
                    }
                    lines.push(Line::raw(about));
                }
                if let Some(hint) = hint {
                    lines.push(Line::styled(hint, t.dim()));
                }
            }
            Row::SnapsHead => {
                title = "snaps".into();
            }
            row @ (Row::List(_) | Row::Entry(_) | Row::Field(_)) => {
                title = self.nested_detail(row, &mut lines);
            }
            Row::Section(name) => {
                title = name.to_lowercase();
                lines.push(Line::raw(
                    "Who else may sign for this model's devices: their serials, \
                     their system users, their preseeded images. The brand always may.",
                ));
            }
            Row::View(n) => {
                title = format!("view {n}");
                if let Some((_, rules, summary)) = confdb_views(&self.draft)
                    .into_iter()
                    .find(|(v, _, _)| v == n)
                {
                    if !summary.is_empty() {
                        lines.push(Line::from(summary));
                    }
                    lines.push(Line::from(format!(
                        "{rules} rule{}",
                        if rules == 1 { "" } else { "s" }
                    )));
                }
            }
            Row::Storage => {
                title = "storage".into();
                for e in confdb_storage(&self.draft) {
                    lines.push(Line::from(format!("• {e}")));
                }
                lines.push(Line::styled(
                    "The storage schema (the signed body).",
                    t.dim(),
                ));
            }
            Row::Snap(n) => {
                title = format!("snap {n}");
                if let Some(s) = self.draft.snap(n) {
                    // what its row already shows isn't said again
                    let on_row: &[&str] = if self.ty() == "model" {
                        &["default-channel", "type"]
                    } else {
                        &["presence", "revision"]
                    };
                    for (f, v) in &s.fields {
                        if on_row.contains(&f.as_str()) {
                            continue;
                        }
                        lines.push(Line::from(vec![
                            Span::styled(format!("{f}: "), t.dim()),
                            Span::raw(v.clone()),
                        ]));
                    }
                    for (f, _) in &s.raw {
                        lines.push(Line::styled(format!("{f}: (edit with e)"), t.dim()));
                    }
                }
                if self.is_pending(n) {
                    lines.push(Line::styled(
                        "Its id, type and revision are looked up in the store when writing.",
                        t.dim(),
                    ));
                }
            }
        }
        let mut ps = self.row_problems(i);
        // what blocks first, then warnings, then what may settle itself
        ps.sort_by_key(|p| (!self.blocks(p), p.error));
        if !ps.is_empty() {
            let mut first = Vec::new();
            for p in ps {
                let (mark, style) = if self.blocks(p) {
                    ("✗ ", t.error())
                } else if p.error {
                    ("… ", t.dim())
                } else {
                    ("! ", t.warning())
                };
                // on a snap's row, only the field
                let at = match p.at.as_str() {
                    "-" => String::new(),
                    a => match a.strip_prefix("snaps[").and_then(|r| r.split_once(']')) {
                        Some((_, "")) => String::new(),
                        Some((_, f)) => format!("{} ", f.trim_start_matches('.')),
                        None => format!("{a} "),
                    },
                };
                first.push(Line::from(vec![
                    Span::styled(mark, style),
                    Span::styled(at, t.bold()),
                    Span::raw(p.msg.clone()),
                    Span::styled(
                        if p.error && !self.blocks(p) {
                            "  (may be settled when writing)"
                        } else {
                            ""
                        },
                        t.dim(),
                    ),
                ]));
            }
            first.push(Line::raw(""));
            first.extend(lines);
            lines = first;
        }
        (title, Text::from(lines))
    }

    fn status(&self) -> Vec<Span<'static>> {
        let t = self.t;
        let e = self.blocking();
        let w = self.all().filter(|p| !p.error).count();
        let mut s = Vec::new();
        if e > 0 {
            s.push(Span::styled(
                format!("✗ {e} error{}", if e == 1 { "" } else { "s" }),
                t.error(),
            ));
        }
        if w > 0 {
            if !s.is_empty() {
                s.push(Span::styled(" · ", t.dim()));
            }
            s.push(Span::styled(
                format!("! {w} warning{}", if w == 1 { "" } else { "s" }),
                t.warning(),
            ));
        }
        if e == 0 {
            if !s.is_empty() {
                s.push(Span::styled(" · ", t.dim()));
            }
            s.push(Span::styled("✓ ready to write", t.good()));
        }
        s
    }

    // ---- editing -----------------------------------------------------------

    /// The menu header `h` offers, if any.
    fn menu_for(&self, h: &str) -> Option<Menu> {
        Some(match h {
            "grade" => {
                let l: Vec<String> =
                    self.choices.get("grade").cloned().unwrap_or_else(|| {
                        vec!["dangerous".into(), "signed".into(), "secured".into()]
                    });
                let mut m = Menu::new(
                    "grade",
                    Purpose::Pick(h.into()),
                    l.iter().map(|s| (s.clone(), s.clone())).collect(),
                );
                m.select(self.draft.scalar(h).unwrap_or(""));
                m
            }
            "store" if self.ty() == "model" => {
                // the saved stores (idiot store add), none for the global
                // store, or a store ID typed
                let mut c: Vec<(String, String)> =
                    vec![(String::new(), "none (the global store)".into())];
                for l in self.choices.get("stores").into_iter().flatten() {
                    if let Some((id, name)) = l.split_once('\t') {
                        c.push((id.to_string(), format!("{name}  {id}")));
                    }
                }
                let cur = self.draft.scalar(h).unwrap_or("").to_string();
                if !cur.is_empty() && !c.iter().any(|(k, _)| *k == cur) {
                    c.push((cur.clone(), cur.clone()));
                }
                let mut m = Menu::new("store", Purpose::Pick(h.into()), c);
                m.typed = true;
                m.select(&cur);
                m
            }
            "base" if self.ty() == "model" => {
                let mut m = Menu::new(
                    "base",
                    Purpose::Base,
                    self.bases()
                        .into_iter()
                        .map(|b| {
                            let label = if old_base(&b) {
                                format!("{b} (the old model format)")
                            } else {
                                b.clone()
                            };
                            (b, label)
                        })
                        .collect(),
                );
                m.typed = true;
                m.select(&self.base());
                m
            }
            "@kind" => {
                let mut m = Menu::new(
                    "kind of model",
                    Purpose::Kind,
                    vec![
                        ("core".into(), "Ubuntu Core".into()),
                        (
                            "classic".into(),
                            "Classic (Ubuntu Desktop or Server)".into(),
                        ),
                    ],
                );
                if self.draft.scalar("classic") == Some("true") {
                    m.select("classic");
                }
                m
            }
            "until" if self.ty() == "system-user" => self.until_menu(),
            "since" if self.ty() == "system-user" => self.since_menu(),
            "@password" => {
                let mut c: Vec<(String, String)> = Vec::new();
                if self.orig_password == "keep" {
                    c.push(("keep".into(), "keep the one it has".into()));
                    c.push(("ask".into(), "set a new one when writing".into()));
                    c.push(("none".into(), "remove it (SSH keys only)".into()));
                } else {
                    c.push(("none".into(), "none (SSH keys only)".into()));
                    c.push(("ask".into(), "set one when writing".into()));
                }
                let mut m = Menu::new("password", Purpose::Password, c);
                m.select(self.password);
                m
            }
            "@next" => {
                let c = self
                    .next_choices()
                    .into_iter()
                    .map(|(k, s, r, l)| (format!("{k}\t{s}\t{r}"), l))
                    .collect();
                let mut m = Menu::new("next", Purpose::Next, c);
                if let Some((k, s, r, _)) = self.next_current() {
                    m.select(&format!("{k}\t{s}\t{r}"));
                }
                m
            }
            "models" => {
                let mut c: Vec<(String, String)> = Vec::new();
                for m in self.choices.get("models").into_iter().flatten() {
                    c.push((m.clone(), m.clone()));
                }
                let chosen: BTreeSet<String> = match self.draft.get(h) {
                    Some(HVal::L(l)) => l.iter().cloned().collect(),
                    _ => BTreeSet::new(),
                };
                for m in &chosen {
                    if !c.iter().any(|(k, _)| k == m) {
                        c.push((m.clone(), m.clone()));
                    }
                }
                let mut m = Menu::new("models", Purpose::Some(h.into()), c);
                m.typed = true;
                m.chosen = Some(chosen);
                m.rebuild();
                m
            }
            "ssh-keys" => {
                let mut c: Vec<(String, String)> = Vec::new();
                for line in self.choices.get("ssh-keys").into_iter().flatten() {
                    let mut p = line.splitn(3, '\t');
                    if let (Some(file), Some(comment), Some(key)) = (p.next(), p.next(), p.next()) {
                        c.push((key.to_string(), format!("{file}  {comment}")));
                    }
                }
                let chosen: BTreeSet<String> = match self.draft.get(h) {
                    Some(HVal::L(l)) => l.iter().cloned().collect(),
                    _ => BTreeSet::new(),
                };
                for k in &chosen {
                    if !c.iter().any(|(x, _)| x == k) {
                        c.push((k.clone(), self.key_comment(k)));
                    }
                }
                if c.is_empty() {
                    return None;
                }
                let mut m = Menu::new("ssh keys", Purpose::Some(h.into()), c);
                m.chosen = Some(chosen);
                m.rebuild();
                m
            }
            _ => {
                // a header with fixed values: a menu of them
                let values: Vec<&str> = match d::header(self.ty(), h).map(|h| h.kind) {
                    Some(d::HKind::Choice(v)) => v.to_vec(),
                    Some(d::HKind::Bool) => vec!["true", "false"],
                    _ => return None,
                };
                let mut m = Menu::new(
                    h,
                    Purpose::Pick(h.into()),
                    values
                        .iter()
                        .map(|v| (v.to_string(), v.to_string()))
                        .collect(),
                );
                m.select(self.draft.scalar(h).unwrap_or(""));
                m
            }
        })
    }

    /// The accounts an authority header holds: `*` alone for any.
    fn authorities(&self, h: &str) -> BTreeSet<String> {
        match self.draft.get(h) {
            Some(HVal::S(s)) => [s.clone()].into(),
            Some(HVal::L(l)) => l.iter().cloned().collect(),
            _ => BTreeSet::new(),
        }
    }

    /// The menu of an authority header: the accounts it holds, the saved
    /// logins' accounts, a typed one, and any account for system users.
    /// Choosing none leaves the header out: the brand alone.
    fn authority_menu(&self, h: &str) -> Menu {
        let mut m = Menu::new(h, Purpose::Authorities(h.into()), Vec::new());
        m.typed = true;
        m.chosen = Some(self.authorities(h));
        match self.cache.get("accounts").cloned() {
            Some(l) => self.authority_choices(&mut m, &l),
            None => {
                self.authority_choices(&mut m, &[]);
                if self.accounts_cmd.is_some() {
                    self.start_load(&mut m, "accounts", &[]);
                }
            }
        }
        m
    }

    /// An authority menu's choices: any account (system users), what the
    /// header holds, then each saved login's account (auth list --tsv).
    fn authority_choices(&self, m: &mut Menu, lines: &[String]) {
        let Purpose::Authorities(h) = &m.purpose else {
            return;
        };
        let mut c: Vec<(String, String)> = Vec::new();
        if h == "system-user-authority" {
            c.push(("*".into(), "any account (*)".into()));
        }
        for a in m.chosen.iter().flatten() {
            if !c.iter().any(|(k, _)| k == a) {
                c.push((a.clone(), a.clone()));
            }
        }
        for l in lines {
            let f: Vec<&str> = l.split('\t').collect();
            let (name, acct) = (*f.first().unwrap_or(&""), *f.get(1).unwrap_or(&""));
            if acct.is_empty() {
                continue;
            }
            match c.iter_mut().find(|(k, _)| k == acct) {
                Some(slot) if slot.1 == acct => slot.1 = format!("{acct}  {name}"),
                Some(_) => {}
                None => c.push((acct.to_string(), format!("{acct}  {name}"))),
            }
        }
        m.choices = c;
        m.rebuild();
    }

    /// `a`: an entry where the cursor is in a list, else a header by name.
    fn add(&mut self) {
        match self.selected_row() {
            Some(Row::SnapsHead | Row::Snap(_)) => self.add_snap(),
            Some(Row::List(_) | Row::Entry(_) | Row::Field(_) | Row::View(_)) => {
                if let Some(list) = self.list_here() {
                    self.add_entry(&list);
                }
            }
            Some(Row::Header(_) | Row::Section(_)) => {
                let mut m = Menu::new("add a header", Purpose::AddHeader, Vec::new());
                m.typed = true;
                self.mode = Mode::Menu(Box::new(m));
            }
            _ => {}
        }
    }

    fn open_row(&mut self) {
        let Some(row) = self.selected_row() else {
            return;
        };
        match row {
            Row::SnapsHead => self.add_snap(),
            Row::Section(_) => {}
            Row::Snap(n) => self.toggle(&format!("snaps.{n}")),
            Row::View(n) => self.toggle(&format!("views.{n}")),
            Row::Storage => self.doc_edit = Some("storage".into()),
            Row::List(p) => self.add_entry(&p),
            Row::Entry(p) => self.toggle(&p),
            Row::Field(p) => self.open_field(&p),
            Row::Header(h) => {
                if h == "series" && self.read_only(&h) {
                    self.say("series is always 16: the only series there is", false);
                } else if self.read_only(&h) {
                    self.say(format!("{h} is set when writing"), false);
                } else if h == "@next" && self.next_choices().len() < 2 {
                    self.say(
                        "the store has no set of that name: nothing to choose",
                        false,
                    );
                } else if h == "authority-id" && self.auth_linked {
                    let a = self.account_header();
                    self.say(
                        format!(
                            "authority-id follows {a} — --set authority-id=<id> or e sets another"
                        ),
                        false,
                    );
                } else if matches!(self.draft.get(&h), Some(HVal::X(_))) {
                    self.say(format!("{h} isn't a plain value — edit it with e"), false);
                } else if self.ty() == "model" && AUTHORITIES.contains(&h.as_str()) {
                    let m = self.authority_menu(&h);
                    self.mode = Mode::Menu(Box::new(m));
                } else if self.accounts_cmd.is_some()
                    && matches!(h.as_str(), "brand-id" | "account-id")
                {
                    let m = self.account_menu(&h);
                    self.mode = Mode::Menu(Box::new(m));
                } else if let Some(m) = self.menu_for(&h) {
                    self.mode = Mode::Menu(Box::new(m));
                } else {
                    let v = match self.draft.get(&h) {
                        Some(HVal::S(s)) => s.clone(),
                        Some(HVal::L(l)) => l.join(", "),
                        _ => String::new(),
                    };
                    self.mode = Mode::Edit(h, Input::new(&v));
                }
            }
        }
    }

    fn commit_edit(&mut self, h: &str, v: &str) {
        if let Some(p) = h.strip_prefix('/') {
            return self.commit_field(p, v);
        }
        if is_list(self.ty(), h) || matches!(self.draft.get(h), Some(HVal::L(_))) {
            let l: Vec<String> = v
                .split(',')
                .map(|s| s.trim().to_string())
                .filter(|s| !s.is_empty())
                .collect();
            // an empty list the draft had stays one: d removes it
            let was_empty = matches!(self.draft.get(h), Some(HVal::L(old)) if old.is_empty());
            if !(l.is_empty() && was_empty) {
                self.draft.set(h, (!l.is_empty()).then_some(HVal::L(l)));
            }
        } else {
            let old = self.draft.scalar(h).map(str::to_string);
            self.draft.set_str(h, v);
            if h == "authority-id" && v.is_empty() {
                // emptied: it follows the account header again
                self.auth_linked = true;
                self.follow_authority();
            }
            if old.as_deref() != Some(v) {
                self.next_renamed(h);
            }
            self.account_changed(h, old.as_deref());
        }
        self.clear_store(h);
    }

    fn add_snap(&mut self) {
        let mut m = Menu::new("add a snap", Purpose::AddSnap, Vec::new());
        m.typed = true;
        match self.cache.get("snaps") {
            Some(l) => {
                m.choices = l.iter().map(|n| (n.clone(), n.clone())).collect();
                m.rebuild();
            }
            None => self.start_load(&mut m, "snaps", &[]),
        }
        self.mode = Mode::Menu(Box::new(m));
    }

    fn channel_menu(&mut self, name: &str) {
        let arch = self.arch();
        let key = format!("channels {name} {arch}");
        let mut m = Menu::new(
            &format!("{name}: channels with an {arch} revision"),
            Purpose::Channel(name.into()),
            Vec::new(),
        );
        match self.cache.get(&key).cloned() {
            Some(l) => self.channel_choices(&mut m, &l),
            None => self.start_load(&mut m, &key, &["--arch", &arch, name]),
        }
        self.mode = Mode::Menu(Box::new(m));
    }

    fn channel_choices(&self, m: &mut Menu, lines: &[String]) {
        let Purpose::Channel(name) = m.purpose.clone() else {
            return;
        };
        let mut c: Vec<(String, String)> = lines
            .iter()
            .filter_map(|l| {
                let f: Vec<&str> = l.split('\t').collect();
                let ch = *f.first()?;
                (!ch.is_empty()).then(|| {
                    (
                        ch.to_string(),
                        format!(
                            "{ch:<24} {:<8} {}",
                            f.get(2).unwrap_or(&""),
                            f.get(3).unwrap_or(&"")
                        ),
                    )
                })
            })
            .collect();
        if self.ty() == "validation-set" {
            c.push((
                "invalid".into(),
                "invalid (it must not be installed)".into(),
            ));
        }
        m.choices = c;
        m.rebuild();
        let cur = if self.ty() == "model" {
            self.draft
                .snap(&name)
                .and_then(|s| s.get("default-channel"))
                .unwrap_or("latest/stable")
                .to_string()
        } else {
            self.pending.get(&name).cloned().unwrap_or_default()
        };
        m.select(&cur);
    }

    /// The account headers' menu: the saved logins (auth list --tsv),
    /// loaded in the background, and a typed account ID.
    fn account_menu(&self, h: &str) -> Menu {
        let mut m = Menu::new(h, Purpose::Account(h.into()), Vec::new());
        m.typed = true;
        match self.cache.get("accounts").cloned() {
            Some(l) => self.account_choices(&mut m, &l),
            None => {
                self.start_load(&mut m, "accounts", &[]);
            }
        }
        m
    }

    /// auth list --tsv lines (name, account, store, expiry, state) as
    /// choices: "<account>\t<credential>" (a stale account labelled "not
    /// checked"), "!<credential>" (dim) for one that has expired, or
    /// "?<credential>\t<reason>" (dim) for one whose account isn't known.
    /// Every saved login is listed, two for one account too.
    fn account_choices(&self, m: &mut Menu, lines: &[String]) {
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0);
        let mut c = Vec::new();
        for l in lines {
            let f: Vec<&str> = l.split('\t').collect();
            let (name, acct) = (*f.first().unwrap_or(&""), *f.get(1).unwrap_or(&""));
            let store = match *f.get(2).unwrap_or(&"") {
                "" => "global".to_string(),
                "*" => "any store".to_string(),
                id => format!("store {id}"),
            };
            let expired = f
                .get(3)
                .and_then(|e| e.parse::<u64>().ok())
                .is_some_and(|e| e <= now);
            let state = *f.get(4).unwrap_or(&"");
            if name.is_empty() {
                continue;
            }
            if acct.is_empty() && !expired {
                let why = if state.is_empty() {
                    "not looked up"
                } else {
                    state
                };
                c.push((
                    format!("?{name}\t{why}"),
                    format!("{name:<12} account unknown ({why})  {store}"),
                ));
            } else if expired {
                c.push((format!("!{name}"), format!("{name:<12} {acct}  expired")));
            } else {
                let unchecked = if state.is_empty() {
                    ""
                } else {
                    "  not checked"
                };
                let user = f.get(5).filter(|u| !u.is_empty());
                c.push((
                    format!("{acct}\t{name}"),
                    format!(
                        "{name:<12} {acct}{}{unchecked}  {store}",
                        user.map_or(String::new(), |u| format!("  {u}"))
                    ),
                ));
            }
        }
        m.choices = c;
        m.rebuild();
        let Purpose::Account(h) = &m.purpose else {
            return;
        };
        if let Some(cur) = self.draft.scalar(h) {
            if let Some((k, _)) = m
                .choices
                .iter()
                .find(|(k, _)| k.split('\t').next() == Some(cur))
            {
                let k = k.clone();
                m.select(&k);
            }
        }
    }

    /// The header authority-id goes with: brand-id, or account-id for a
    /// validation set or confdb schema.
    fn account_header(&self) -> &'static str {
        match self.ty() {
            "validation-set" | "confdb-schema" => "account-id",
            _ => "brand-id",
        }
    }

    /// authority-id follows the account header unless it was given, or
    /// holds another value (a file's, or the editor's). Following is a
    /// state from then on: it holds whatever the header holds, also
    /// nothing, and is never written empty.
    fn link_authority(&mut self) {
        // a confdb-control has no authority: its device signs it
        if self.ty() == "confdb-control" {
            self.auth_linked = false;
            self.refresh();
            return;
        }
        let a = self.account_header();
        let auth = self.draft.scalar("authority-id").filter(|v| !v.is_empty());
        self.auth_linked = !self.given.contains("authority-id")
            && (auth.is_none() || auth == self.draft.scalar(a));
        self.follow_authority();
        self.refresh();
    }

    /// A following authority-id takes the account header's value.
    fn follow_authority(&mut self) {
        if !self.auth_linked {
            return;
        }
        let a = self.account_header();
        match self.draft.scalar(a).map(str::to_string) {
            Some(v) => self.draft.set_str("authority-id", &v),
            None => self.draft.set("authority-id", None),
        }
        self.clear_store("authority-id");
    }

    /// The account in `h` changed: a linked authority-id follows it.
    fn account_changed(&mut self, h: &str, _old: Option<&str>) {
        if h != self.account_header() || !self.auth_linked {
            return;
        }
        self.follow_authority();
    }

    fn start_load(&self, m: &mut Menu, what: &str, extra: &[&str]) {
        let cmd = match what {
            "snaps" => &self.snaps_cmd,
            "accounts" => &self.accounts_cmd,
            _ => &self.channels_cmd,
        };
        let Some(cmd) = cmd else {
            m.note = Some("no list to offer: type a name".into());
            return;
        };
        match Load::start(cmd, extra) {
            Ok(l) => m.load = Some(l),
            Err(e) => m.note = Some(e),
        }
        m.title = format!("{}\t{what}", m.title);
    }

    /// Move a finished load's output into its menu (and the cache).
    fn poll_load(&mut self) {
        let Mode::Menu(m) = &mut self.mode else {
            return;
        };
        let Some(r) = m.load.as_mut().and_then(Load::poll) else {
            return;
        };
        m.load = None;
        let (title, what) = m
            .title
            .split_once('\t')
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .unwrap_or_default();
        m.title = title;
        match r {
            Ok(out) => {
                let lines: Vec<String> = out
                    .lines()
                    .filter(|l| !l.trim().is_empty())
                    .map(str::to_string)
                    .collect();
                let lines: Vec<String> = if what == "snaps" {
                    lines
                        .iter()
                        .filter_map(|l| l.split('\t').next())
                        .map(str::to_string)
                        .collect()
                } else {
                    lines
                };
                self.cache.insert(what.clone(), lines.clone());
                let Mode::Menu(mut m) = std::mem::replace(&mut self.mode, Mode::Browse) else {
                    return;
                };
                if what == "snaps" {
                    m.choices = lines.iter().map(|n| (n.clone(), n.clone())).collect();
                    m.rebuild();
                } else if what == "accounts" && matches!(m.purpose, Purpose::Authorities(_)) {
                    self.authority_choices(&mut m, &lines);
                } else if what == "accounts" {
                    self.account_choices(&mut m, &lines);
                } else {
                    self.channel_choices(&mut m, &lines);
                }
                if m.choices.is_empty() && !m.typed {
                    m.note = Some("none".into());
                }
                self.mode = Mode::Menu(m);
            }
            Err(e) => m.note = Some(e),
        }
    }

    fn choose(&mut self, m: Menu) {
        let key = m.list.selected().map(|i| i.key.clone());
        match m.purpose.clone() {
            Purpose::Some(h) => {
                let mut chosen = m.chosen.unwrap_or_default();
                let q = m.list.filter.trim();
                if m.typed && !q.is_empty() && !m.choices.iter().any(|(k, _)| k == q) {
                    chosen.insert(q.to_string());
                }
                // keep the order the draft had, then the new ones
                let mut l: Vec<String> = match self.draft.get(&h) {
                    Some(HVal::L(old)) => old
                        .iter()
                        .filter(|k| chosen.contains(*k))
                        .cloned()
                        .collect(),
                    _ => Vec::new(),
                };
                for (k, _) in &m.choices {
                    if chosen.contains(k) && !l.contains(k) {
                        l.push(k.clone());
                    }
                }
                for k in &chosen {
                    if !l.contains(k) {
                        l.push(k.clone());
                    }
                }
                // an empty list the draft had stays one: d removes it
                let was_empty = matches!(self.draft.get(&h), Some(HVal::L(old)) if old.is_empty());
                if !(l.is_empty() && was_empty) {
                    self.draft.set(&h, (!l.is_empty()).then_some(HVal::L(l)));
                }
                self.clear_store(&h);
            }
            Purpose::Authorities(h) => {
                let mut chosen = m.chosen.unwrap_or_default();
                let q = m.list.filter.trim();
                if !q.is_empty() && !m.choices.iter().any(|(k, _)| k == q) {
                    chosen.insert(q.to_string());
                }
                if chosen.contains("*") {
                    if h != "system-user-authority" {
                        self.say(
                            format!("{h} can't be any account: only system-user-authority can"),
                            true,
                        );
                        return;
                    }
                    // any account is the string, never a list holding it
                    self.draft.set(&h, Some(HVal::S("*".into())));
                } else {
                    // the order the draft had, then the new ones
                    let mut l: Vec<String> = match self.draft.get(&h) {
                        Some(HVal::L(old)) => old
                            .iter()
                            .filter(|k| chosen.contains(*k))
                            .cloned()
                            .collect(),
                        _ => Vec::new(),
                    };
                    for k in &chosen {
                        if !l.contains(k) {
                            l.push(k.clone());
                        }
                    }
                    self.draft.set(&h, (!l.is_empty()).then_some(HVal::L(l)));
                }
                self.clear_store(&h);
            }
            Purpose::AddEntry(list) => {
                let typed = m.list.filter.trim().to_string();
                self.make_entry(&list, &typed);
                return;
            }
            Purpose::AddHeader => {
                let name = m.list.filter.trim().to_string();
                if name.is_empty() {
                    return;
                }
                if !header_name(&name) {
                    self.say(
                        format!("'{name}' isn't a header name: lowercase letters, digits and '-'"),
                        true,
                    );
                    return;
                }
                self.refresh();
                let row = Row::Header(name.clone());
                let at = match name.as_str() {
                    "classic" => Row::Header("@kind".into()),
                    "password" => Row::Header("@password".into()),
                    _ => row.clone(),
                };
                match self.rows.iter().position(|r| *r == at) {
                    // it has a row already: that row, opened
                    Some(i) => {
                        self.state.select(Some(i));
                        self.open_row();
                    }
                    None if d::header(self.ty(), &name).is_some() => {
                        self.say(format!("{name} has rows of its own in this sheet"), false);
                    }
                    // a row for it while it is typed: kept once it has a value
                    None => {
                        self.rows.push(row);
                        self.state.select(Some(self.rows.len() - 1));
                        self.mode = Mode::Edit(name, Input::new(""));
                    }
                }
                return;
            }
            _ if key.is_none() => {}
            Purpose::Until => {
                let k = key.unwrap_or_default();
                if let Some(l) = d::parse_length(&k).filter(|l| *l > 0) {
                    let Some(since) = self.draft.scalar("since").and_then(d::parse_when) else {
                        self.say("set since first: a length counts from it", true);
                        return;
                    };
                    self.draft.set_str("until", &d::fmt_rfc3339(since + l));
                    self.until_len = Some(l);
                } else if let Some(t) = d::parse_when(&k) {
                    self.draft.set_str("until", &d::fmt_rfc3339(t));
                    self.until_len = None;
                } else {
                    self.say(format!("until: {}, not '{k}'", d::WHEN_HELP), true);
                    return;
                }
                self.clear_store("until");
            }
            Purpose::Since => {
                let k = key.unwrap_or_default();
                match d::parse_when(&k) {
                    Some(t) if d::parse_length(&k).is_none() => self.set_since(t),
                    _ => {
                        self.say(
                            format!("since: expected a date or an RFC 3339 time, not '{k}'"),
                            true,
                        );
                        return;
                    }
                }
            }
            Purpose::Pick(h) => {
                let k = key.unwrap_or_default();
                match h.strip_prefix('/') {
                    Some(p) => {
                        self.nset(p, Some(Value::String(k)));
                        self.touched(p);
                    }
                    None => {
                        self.draft.set_str(&h, &k);
                        self.clear_store(&h);
                    }
                }
            }
            Purpose::Account(h) => {
                let k = key.unwrap_or_default();
                if let Some((name, why)) = k.strip_prefix('?').and_then(|r| r.split_once('\t')) {
                    let fix = if why == "rejected" {
                        format!("the store refused it — log in again: idiot auth add {name}")
                    } else {
                        format!("its account isn't known — see: idiot auth status --cred {name}")
                    };
                    self.say(format!("credential '{name}': {fix}"), true);
                    return;
                }
                if let Some(name) = k.strip_prefix('!') {
                    self.say(
                        format!(
                            "credential '{name}' has expired — renew it: idiot auth add {name}"
                        ),
                        true,
                    );
                    return;
                }
                let (acct, cred) = match k.split_once('\t') {
                    Some((a, c)) => (a.to_string(), Some(c.to_string())),
                    None => (k.clone(), None),
                };
                let old = self.draft.scalar(&h).map(str::to_string);
                self.draft.set_str(&h, &acct);
                self.clear_store(&h);
                if old.as_deref() != Some(&acct) {
                    self.next_renamed(&h);
                }
                self.account_changed(&h, old.as_deref());
                // the account of another saved login: its credential looks
                // the snaps up from now on
                if h != "authority-id" {
                    if let Some(c) = cred {
                        let now = self
                            .choices
                            .get("cred")
                            .and_then(|l| l.first())
                            .cloned()
                            .unwrap_or_default();
                        if c == now {
                            self.switch_cred = None;
                        } else {
                            self.say(
                                format!("the store lookups will use '{c}' when writing"),
                                false,
                            );
                            self.switch_cred = Some(c);
                            self.refresh();
                            return;
                        }
                    }
                }
            }
            Purpose::Base => {
                let k = key.unwrap_or_default();
                if !d::valid_snap_name(&k) {
                    self.say(format!("'{k}' isn't a snap name"), true);
                    return;
                }
                self.pick_base(&k);
            }
            Purpose::Kind => {
                if key.as_deref() == Some("classic") && self.old_format() {
                    self.say(
                        format!(
                            "a classic model's base is core20 or later — pick another base than {} first",
                            self.base()
                        ),
                        true,
                    );
                    return;
                }
                if key.as_deref() == Some("classic") {
                    self.draft.set_str("classic", "true");
                    if self.draft.get("distribution").is_none() {
                        self.draft.set_str("distribution", "ubuntu");
                    }
                } else {
                    self.draft.set("classic", None);
                    self.draft.set("distribution", None);
                }
                self.clear_store("classic");
                self.clear_store("distribution");
            }
            Purpose::Password => {
                self.password = match key.as_deref() {
                    Some("keep") => "keep",
                    Some("ask") => "ask",
                    _ => "none",
                };
            }
            Purpose::Next => {
                let k = key.unwrap_or_default();
                let mut p = k.split('\t');
                let (k, seq, rev) = (
                    p.next().unwrap_or(""),
                    p.next().unwrap_or(""),
                    p.next().unwrap_or(""),
                );
                self.next_key = Some(k.to_string());
                // without numbers the draft's stay until writing settles them
                if !seq.is_empty() {
                    self.draft.set_str("sequence", seq);
                    self.draft.set_str("revision", rev);
                }
            }
            Purpose::AddSnap => {
                let name = key.unwrap_or_default();
                if self.draft.snap(&name).is_none() {
                    let mut s = Snap {
                        name: name.clone(),
                        fields: Vec::new(),
                        raw: Vec::new(),
                    };
                    if self.ty() == "model" {
                        s.set("default-channel", "latest/stable");
                    }
                    self.draft.snaps.push(s);
                    self.pending.insert(name.clone(), String::new());
                }
                self.refresh();
                if let Some(i) = self.rows.iter().position(|r| *r == Row::Snap(name.clone())) {
                    self.state.select(Some(i));
                }
                self.channel_menu(&name);
                return;
            }
            Purpose::Channel(name) => {
                let ch = key.unwrap_or_default();
                if self.ty() == "model" {
                    if let Some(s) = self.draft.snap_mut(&name) {
                        s.set("default-channel", &ch);
                    }
                    let was = self
                        .orig
                        .snap(&name)
                        .and_then(|s| s.get("default-channel"))
                        .map(str::to_string);
                    if was.as_deref() != Some(&ch)
                        || self.orig.snap(&name).is_none_or(|s| s.get("id").is_none())
                    {
                        self.pending.insert(name.clone(), ch);
                    } else {
                        self.pending.remove(&name);
                    }
                } else {
                    self.pending.insert(name.clone(), ch);
                }
                self.clear_store(&format!("snaps[{name}]"));
            }
        }
        self.refresh();
    }

    /// `p` on a snap: the next presence. A model's snap goes between
    /// required and optional (an essential one is always required); a
    /// validation set's from required to optional to invalid (no revision)
    /// and back. The writer keeps it through the store lookup.
    fn presence(&mut self) {
        let Some(Row::Snap(n)) = self.selected_row() else {
            return;
        };
        let vs = self.ty() == "validation-set";
        let base = self.draft.scalar("base").unwrap_or("").to_string();
        let Some(s) = self.draft.snap_mut(&n) else {
            return;
        };
        let ty = s.get("type").unwrap_or("");
        if !vs && (matches!(ty, "snapd" | "kernel" | "gadget" | "base") || n == base) {
            self.say(
                format!("{n} is an essential snap: it is always required"),
                true,
            );
            return;
        }
        let next = match (vs, s.get("presence").unwrap_or("required")) {
            (true, "required") => "optional",
            (true, "optional") => "invalid",
            (true, _) => "required",
            (false, "optional") => "required",
            (false, _) => "optional",
        };
        s.set("presence", next);
        if next == "invalid" {
            s.unset("revision");
        }
        // a pending "invalid" from the channel menu would undo it
        if next != "invalid" && self.pending.get(&n).map(String::as_str) == Some("invalid") {
            self.pending.insert(n.clone(), String::new());
        }
        self.clear_store(&format!("snaps[{n}]"));
        self.refresh();
        self.say(format!("{n}: {next}"), false);
    }

    fn remove(&mut self) {
        match self.selected_row() {
            Some(row @ (Row::Entry(_) | Row::Field(_))) => self.remove_nested(&row),
            Some(Row::View(n)) => {
                let Some(HVal::X(j)) = self.draft.get("views") else {
                    return;
                };
                let Ok(serde_json::Value::Object(mut views)) =
                    serde_json::from_str::<serde_json::Value>(j)
                else {
                    return;
                };
                views.remove(&n);
                self.fold.close(&format!("views.{n}"));
                self.draft.set(
                    "views",
                    Some(HVal::X(serde_json::Value::Object(views).to_string())),
                );
                self.refresh();
                self.say(format!("removed view {n}"), false);
            }
            Some(Row::Snap(n)) => {
                self.draft.snaps.retain(|s| s.name != n);
                self.pending.remove(&n);
                self.fold.close(&format!("snaps.{n}"));
                self.clear_store(&format!("snaps[{n}]"));
                self.refresh();
                self.say(format!("removed {n}"), false);
            }
            Some(Row::Header(h))
                if !h.starts_with('@') && !self.read_only(&h) && self.draft.get(&h).is_some() =>
            {
                self.draft.set(&h, None);
                self.clear_store(&h);
                if h == "until" {
                    self.until_len = None;
                }
                if h == "authority-id" {
                    self.auth_linked = true;
                    self.follow_authority();
                    let a = self.account_header();
                    self.say(format!("authority-id follows {a} again"), false);
                }
                if h == self.account_header() {
                    self.account_changed(&h, None);
                }
                self.refresh();
            }
            _ => {}
        }
    }

    fn write(&mut self) -> Flow {
        let e = self.blocking();
        if e > 0 {
            self.say(
                format!(
                    "{e} error{} remain{} — fix {} before writing",
                    if e == 1 { "" } else { "s" },
                    if e == 1 { "s" } else { "" },
                    if e == 1 { "it" } else { "them" }
                ),
                true,
            );
            return Flow::Continue;
        }
        match self.output() {
            Ok(j) => {
                self.out = Some(j);
                Flow::Quit(0)
            }
            Err(e) => {
                self.say(e, true);
                Flow::Continue
            }
        }
    }

    /// The result file's lines.
    fn result(&self) -> String {
        let mut out = String::new();
        if self.ty() == "system-user" {
            out += &format!("password={}\n", self.password);
        }
        if let Some(c) = &self.switch_cred {
            out += &format!("cred={c}\n");
        }
        if self.sign {
            out += "sign=1\n";
        }
        // a new validation set: which of the two, for sh to settle
        if !self.edit && self.ty() == "validation-set" {
            if let Some((k, ..)) = self.next_current().filter(|c| c.0 != "n") {
                out += &format!("next={k}\n");
            }
        }
        for s in &self.draft.snaps {
            if !self.is_pending(&s.name) {
                continue;
            }
            let fresh = s.get("id").is_none_or(str::is_empty);
            let ch = match (self.ty(), self.pending.get(&s.name)) {
                ("model", _) => s.get("default-channel").unwrap_or("").to_string(),
                (_, Some(c)) => c.clone(),
                // a revision typed in the sheet: kept, no channel looked up
                _ => s.get("revision").map_or(String::new(), |r| format!("={r}")),
            };
            out += &format!(
                "snap\t{}\t{ch}\t{}\n",
                s.name,
                if fresh { "new" } else { "changed" }
            );
        }
        out
    }

    fn menu_key(&mut self, k: KeyEvent) {
        let Mode::Menu(m) = &mut self.mode else {
            return;
        };
        match k.code {
            KeyCode::Esc => {
                if let Some(l) = m.load.take() {
                    l.cancel();
                    let (title, _) = m.title.split_once('\t').unwrap_or((&m.title, ""));
                    m.title = title.to_string();
                    m.note = Some("cancelled: type a name".into());
                } else {
                    self.mode = Mode::Browse;
                }
            }
            KeyCode::Up => m.list.move_by(-1),
            KeyCode::Down => m.list.move_by(1),
            KeyCode::PageUp => m.list.move_by(-10),
            KeyCode::PageDown => m.list.move_by(10),
            KeyCode::Char(' ') if m.chosen.is_some() => {
                if let (Some(key), Some(c)) =
                    (m.list.selected().map(|i| i.key.clone()), m.chosen.as_mut())
                {
                    if !c.remove(&key) {
                        c.insert(key);
                    }
                    let typed: Vec<String> = c
                        .iter()
                        .filter(|k| !m.choices.iter().any(|(x, _)| x == *k))
                        .cloned()
                        .collect();
                    for t in typed {
                        m.choices.push((t.clone(), t));
                    }
                    m.list.filter.clear();
                    m.rebuild();
                }
            }
            KeyCode::Backspace => {
                let mut f = m.list.filter.clone();
                f.pop();
                m.list.filter = f;
                m.rebuild();
            }
            KeyCode::Char(c) if !k.modifiers.contains(KeyModifiers::CONTROL) => {
                m.list.filter.push(c);
                m.rebuild();
            }
            KeyCode::Enter => {
                if let Some(l) = m.load.take() {
                    l.cancel();
                }
                let Mode::Menu(m) = std::mem::replace(&mut self.mode, Mode::Browse) else {
                    return;
                };
                self.choose(*m);
                // every choice, also one that returns early: never show
                // a problem the draft no longer has
                self.refresh();
            }
            _ => {}
        }
    }

    /// Open `text` in the editor as the private file `name` (0600, in the
    /// sheet's work directory, removed after): what it holds afterwards,
    /// or None, with a message, when it couldn't be edited.
    fn edit_file(&mut self, name: &str, text: &str) -> Option<Vec<u8>> {
        let path = self.work.join(name);
        let wrote = {
            use std::io::Write;
            use std::os::unix::fs::OpenOptionsExt;
            std::fs::OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .mode(0o600)
                .open(&path)
                .and_then(|mut f| f.write_all(text.as_bytes()))
        };
        if let Err(e) = wrote {
            self.say(format!("can't write {}: {e}", path.display()), true);
            return None;
        }
        let tty = |r: bool| -> Stdio {
            std::fs::OpenOptions::new()
                .read(r)
                .write(!r)
                .open("/dev/tty")
                .map_or(Stdio::inherit(), Stdio::from)
        };
        let st = Command::new("sh")
            .arg("-c")
            .arg(format!("{} \"$1\"", self.editor))
            .arg("sh")
            .arg(&path)
            .stdin(tty(true))
            .stdout(tty(false))
            .stderr(tty(false))
            .status();
        let back = std::fs::read(&path);
        let _ = std::fs::remove_file(&path);
        if !st.is_ok_and(|s| s.success()) {
            self.say(
                "the editor exited with an error — the draft is as it was",
                true,
            );
            return None;
        }
        match back {
            Ok(b) => Some(b),
            Err(e) => {
                self.say(format!("{e} — kept as it was (e to edit again)"), true);
                None
            }
        }
    }

    /// Run the editor on a private copy of the draft, then take it back.
    fn run_editor(&mut self) {
        let Ok(json) = self.output() else {
            self.say("the draft can't be written out for the editor", true);
            return;
        };
        let Some(back) = self.edit_file("sheet-edit.json", &json) else {
            return;
        };
        match Draft::parse(&back) {
            Ok(dr) if dr.ty == self.draft.ty => {
                if let Some(HVal::S(_)) = dr.get("password") {
                    if self.draft.get("password") != dr.get("password") {
                        self.say(
                            "the password can't be set in the editor — it is as it was",
                            true,
                        );
                        return;
                    }
                }
                // an until or since changed here is a time: until stays put
                if dr.get("until") != self.draft.get("until")
                    || dr.get("since") != self.draft.get("since")
                {
                    self.until_len = None;
                }
                for h in ["name", "account-id"] {
                    if dr.scalar(h) != self.draft.scalar(h) {
                        self.next_renamed(h);
                    }
                }
                self.draft = dr;
                self.fold.clear();
                self.link_authority();
                self.refresh();
                self.say("back from the editor: checked again", false);
            }
            Ok(dr) => self.say(
                format!(
                    "the edited draft is a {}, not a {} — kept as it was (e to edit again)",
                    dr.ty, self.draft.ty
                ),
                true,
            ),
            Err(e) => self.say(format!("{e} — kept as it was (e to edit again)"), true),
        }
    }
}

fn editor() -> String {
    for v in ["VISUAL", "EDITOR"] {
        if let Ok(e) = std::env::var(v) {
            if !e.is_empty() {
                return e;
            }
        }
    }
    let have_editor = std::env::var_os("PATH")
        .is_some_and(|p| std::env::split_paths(&p).any(|d| d.join("editor").is_file()));
    if have_editor { "editor" } else { "vi" }.into()
}

impl Screen for Sheet {
    fn draw(&mut self, f: &mut Frame) {
        let t = self.t;
        let status = self.status();
        let label = match self.ty() {
            "model" => self.draft.scalar("model"),
            "system-user" => self.draft.scalar("username"),
            _ => self.draft.scalar("name"),
        }
        .unwrap_or("")
        .to_string();
        let source = format!("{} {label}", self.ty());
        let message = self
            .message
            .as_ref()
            .map(|(m, w)| Span::styled(m.clone(), if *w { t.warning() } else { t.accent() }));
        let name = if self.edit {
            "assertion edit"
        } else {
            "assertion new"
        };
        let body = Chrome {
            name,
            source: &source,
            tabs: &[],
            active: 0,
            crumbs: &[],
            keys: match (&self.mode, self.ty()) {
                (Mode::Menu(m), _) => match (m.chosen.is_some(), m.typed) {
                    (true, true) => &MENU_SOME_TYPED_KEYS,
                    (true, false) => &MENU_SOME_KEYS,
                    (false, true) => &MENU_TYPED_KEYS,
                    (false, false) => &MENU_KEYS,
                },
                (_, "confdb-control")
                    if matches!(
                        self.selected_row(),
                        Some(Row::List(_) | Row::Entry(_) | Row::Field(_))
                    ) =>
                {
                    &CONTROL_ENTRY_KEYS
                }
                _ if matches!(
                    self.selected_row(),
                    Some(Row::List(_) | Row::Entry(_) | Row::Field(_) | Row::View(_))
                ) =>
                {
                    &ENTRY_KEYS
                }
                (_, "confdb-control") => &CONTROL_KEYS,
                (_, "system-user") => &USER_KEYS,
                (_, "confdb-schema") => &CONFDB_KEYS,
                _ if matches!(self.selected_row(), Some(Row::Snap(_))) => &SNAP_KEYS,
                _ => &KEYS,
            },
            status,
            message,
        }
        .render(f, t);
        let [list_area, detail_area] = if body.width >= 100 {
            Layout::horizontal([Constraint::Percentage(60), Constraint::Percentage(40)]).areas(body)
        } else {
            let detail = if body.height < 26 { 5 } else { 7 };
            Layout::vertical([Constraint::Min(6), Constraint::Length(detail)]).areas(body)
        };
        let inner = list_area.width.saturating_sub(4) as usize;
        let items: Vec<ListItem> = (0..self.rows.len())
            .map(|i| ListItem::new(self.row_line(i, inner)))
            .collect();
        let editing = matches!(self.mode, Mode::Edit(..));
        let list = List::new(items)
            .block(widgets::pane(
                Line::styled(" * optional ", t.dim()),
                t,
                matches!(self.mode, Mode::Browse | Mode::Edit(..)),
            ))
            .highlight_style(if editing { Style::new() } else { t.selected() })
            .highlight_symbol("› ");
        f.render_stateful_widget(list, list_area, &mut self.state);
        let (title, text) = self.detail(inner);
        f.render_widget(
            Paragraph::new(text)
                .block(widgets::text_pane(
                    Line::from(Span::styled(format!(" {title} "), t.bold())),
                    t,
                ))
                .wrap(Wrap { trim: false }),
            detail_area,
        );
        if let Mode::Menu(m) = &mut self.mode {
            let a = f.area();
            let w = 64.min(a.width.saturating_sub(4));
            let h = (m.choices.len() as u16 + 4).clamp(6, a.height.saturating_sub(4));
            let r = Rect::new(a.x + (a.width - w) / 2, a.y + (a.height - h) / 2, w, h);
            f.render_widget(Clear, r);
            let title = match &m.load {
                Some(l) => format!(
                    "{} {} loading…",
                    m.title.split('\t').next().unwrap_or(""),
                    l.spinner()
                ),
                None => match &m.note {
                    Some(n) => format!("{} — {n}", m.title),
                    None => m.title.clone(),
                },
            };
            m.list.render(f, r, &title, t, true);
        }
        if let Mode::Confirm = self.mode {
            let a = f.area();
            let r = Rect::new(
                a.x + (a.width.saturating_sub(44)) / 2,
                a.y + a.height / 2 - 2,
                44.min(a.width),
                4,
            );
            f.render_widget(Clear, r);
            f.render_widget(
                Paragraph::new(vec![
                    Line::from(" The draft has changes."),
                    Line::from(vec![
                        Span::styled(" y", t.bold()),
                        Span::raw(" discard them   "),
                        Span::styled("n", t.bold()),
                        Span::raw(" keep editing"),
                    ]),
                ])
                .block(widgets::pane(
                    Line::styled(" cancel? ", t.bold()),
                    t,
                    true,
                )),
                r,
            );
        }
        if self.help {
            widgets::help(f, t, "draft sheet keys", &help_keys(self.ty()));
        }
    }

    fn key(&mut self, k: KeyEvent) -> Flow {
        if self.help {
            self.help = false;
            return Flow::Continue;
        }
        match &mut self.mode {
            Mode::Confirm => {
                if matches!(k.code, KeyCode::Char('y') | KeyCode::Char('Y')) {
                    return Flow::Quit(1);
                }
                self.mode = Mode::Browse;
                return Flow::Continue;
            }
            Mode::Menu(_) => {
                self.menu_key(k);
                return Flow::Continue;
            }
            Mode::Edit(h, input) => {
                match k.code {
                    KeyCode::Esc => {
                        self.mode = Mode::Browse;
                        // a row made for a header being added goes again
                        self.refresh();
                    }
                    KeyCode::Enter | KeyCode::Tab | KeyCode::Up | KeyCode::Down => {
                        let (h, v) = (h.clone(), input.text());
                        if v.contains('\t') {
                            self.say("a value can't hold a tab", true);
                            return Flow::Continue;
                        }
                        self.mode = Mode::Browse;
                        self.commit_edit(&h, &v);
                        self.refresh();
                        match k.code {
                            KeyCode::Up => self.move_by(-1),
                            KeyCode::Down | KeyCode::Tab => self.move_by(1),
                            _ => {}
                        }
                    }
                    _ => input.key(&k),
                }
                return Flow::Continue;
            }
            Mode::Browse => {}
        }
        self.message = None;
        match k.code {
            KeyCode::Up | KeyCode::Char('k') | KeyCode::BackTab => self.move_by(-1),
            KeyCode::Down | KeyCode::Char('j') | KeyCode::Tab => self.move_by(1),
            KeyCode::PageUp => self.move_by(-10),
            KeyCode::PageDown => self.move_by(10),
            KeyCode::Home | KeyCode::Char('g') => self.move_by(isize::MIN / 2),
            KeyCode::End | KeyCode::Char('G') => self.move_by(isize::MAX / 2),
            KeyCode::Enter => {
                self.open_row();
                if self.doc_edit.is_some() {
                    return Flow::Suspend;
                }
            }
            KeyCode::Right | KeyCode::Char('l') => self.unfold(),
            KeyCode::Left | KeyCode::Char('h') => self.fold_up(),
            KeyCode::Char('a') => self.add(),
            KeyCode::Char('d') | KeyCode::Delete => self.remove(),
            KeyCode::Char('p') if self.has_snaps() => self.presence(),
            KeyCode::Char('e') => return Flow::Suspend,
            KeyCode::Char('w') => return self.write(),
            KeyCode::Char('s') if self.ty() != "confdb-control" => {
                self.sign = true;
                let f = self.write();
                if f == Flow::Continue {
                    self.sign = false;
                }
                return f;
            }
            KeyCode::Char('?') => self.help = true,
            KeyCode::Esc | KeyCode::Char('q') => {
                if self.changed() {
                    self.mode = Mode::Confirm;
                } else {
                    return Flow::Quit(1);
                }
            }
            _ => {}
        }
        Flow::Continue
    }

    fn tick(&mut self) -> Flow {
        self.poll_load();
        Flow::Continue
    }

    fn suspended(&mut self) {
        match self.doc_edit.take() {
            Some(p) => self.run_doc_editor(&p),
            None => self.run_editor(),
        }
    }
}

// ---- nested entries -----------------------------------------------------------
//
// Lists of entries (a model's validation sets, a snap's components, a
// control's groups, a schema's views and their rules) are rows too. Each
// is addressed by a path of its own: the list's header, then an entry's
// index or name, then a key, joined by dots (`validation-sets.0.mode`,
// `snaps.hello.components.extra.presence`, `views.wifi.rules.0.request`).

/// What a key of an entry holds.
#[derive(Clone, Copy)]
enum NK {
    Str,
    /// A whole number, written as a string.
    Int,
    Choice(&'static [&'static str]),
    /// A list of strings, typed with commas between them.
    Words,
    /// Any JSON: the editor, on that value alone.
    Doc,
    /// A snap's channel: the store's menu.
    Channel,
    /// A list of entries.
    Seq(&'static Entry),
    /// Entries by name.
    Map(&'static Entry),
}

struct NField {
    key: &'static str,
    kind: NK,
    about: &'static str,
}

struct Entry {
    /// What one is called: "validation set", "component".
    what: &'static str,
    fields: &'static [NField],
    /// A bare string stands for the entry's presence (a component).
    short: bool,
    /// What `a` asks for, to make one.
    ask: &'static str,
}

const fn nf(key: &'static str, kind: NK, about: &'static str) -> NField {
    NField { key, kind, about }
}

const PRESENCES: &[&str] = &["required", "optional"];
const VS_PRESENCES: &[&str] = &["required", "optional", "invalid"];
const TRUTH: &[&str] = &["true", "false"];
const SNAP_TYPES: &[&str] = &["app", "base", "gadget", "kernel", "core", "snapd"];

const MODEL_COMPONENT: Entry = Entry {
    what: "component",
    fields: &[
        nf("presence", NK::Choice(PRESENCES), "Whether a device must have the component."),
        nf("modes", NK::Words, "The modes the component is in: some of the snap's own (run, ephemeral, recover…). None: all of the snap's."),
    ],
    short: true,
    ask: "its name",
};

const MODEL_SNAP: Entry = Entry {
    what: "snap",
    fields: &[
        nf("default-channel", NK::Channel, "The channel the snap is installed from and follows."),
        nf("presence", NK::Choice(PRESENCES), "Whether a device must have the snap. Not for an essential snap."),
        nf("type", NK::Choice(SNAP_TYPES), "The snap's type, from the store when writing."),
        nf("id", NK::Str, "The snap's ID, from the store when writing. Only a dangerous model may leave it out."),
        nf("modes", NK::Words, "The modes the snap is in (run, ephemeral, recover, install, factory-reset…). None: run alone. Not for an essential snap."),
        nf("classic", NK::Choice(TRUTH), "Installed with classic confinement: an app snap in a classic model."),
        nf("components", NK::Map(&MODEL_COMPONENT), "The snap's components the model names."),
    ],
    short: false,
    ask: "",
};

const VS_COMPONENT: Entry = Entry {
    what: "component",
    fields: &[
        nf(
            "presence",
            NK::Choice(VS_PRESENCES),
            "Whether the component must, may or must not be installed.",
        ),
        nf(
            "revision",
            NK::Int,
            "The component's revision: needed when the snap has one.",
        ),
    ],
    short: true,
    ask: "its name",
};

const VS_SNAP: Entry = Entry {
    what: "snap",
    fields: &[
        nf(
            "@channel",
            NK::Channel,
            "Take the revision a channel has now, looked up when writing.",
        ),
        nf(
            "revision",
            NK::Int,
            "The revision the set holds the snap at. None: any revision.",
        ),
        nf(
            "presence",
            NK::Choice(VS_PRESENCES),
            "Whether the snap must, may or must not be installed.",
        ),
        nf("id", NK::Str, "The snap's ID, from the store when writing."),
        nf(
            "components",
            NK::Map(&VS_COMPONENT),
            "The snap's components the set constrains.",
        ),
    ],
    short: false,
    ask: "",
};

const MODEL_VSET: Entry = Entry {
    what: "validation set",
    fields: &[
        nf("account-id", NK::Str, "The account the set belongs to. None: the brand's own."),
        nf("name", NK::Str, "The validation set's name."),
        nf("sequence", NK::Int, "Pin the set at this sequence. None: follow the latest."),
        nf("mode", NK::Choice(&["enforce", "prefer-enforce"]), "enforce: the device must satisfy the set. prefer-enforce: it is enforced when the device can satisfy it."),
    ],
    short: false,
    ask: "<account-id>/<name>, or a name alone for the brand's own",
};

const CONTROL_GROUP: Entry = Entry {
    what: "group",
    fields: &[
        nf(
            "operators",
            NK::Words,
            "The accounts allowed to manage the views (account IDs).",
        ),
        nf(
            "authentications",
            NK::Words,
            "How an operator proves who they are: operator-key, store.",
        ),
        nf(
            "views",
            NK::Words,
            "The views they may manage: <account-id>/<confdb>/<view>.",
        ),
    ],
    short: false,
    ask: "its operators (account IDs, with commas between them)",
};

const VIEW_RULE: Entry = Entry {
    what: "rule",
    fields: &[
        nf(
            "request",
            NK::Str,
            "The path a snap asks for. None: the storage path.",
        ),
        nf(
            "storage",
            NK::Str,
            "The path in the storage the request maps to.",
        ),
        nf(
            "access",
            NK::Choice(&["read", "write", "read-write"]),
            "What the rule allows. None: read-write.",
        ),
        nf(
            "content",
            NK::Doc,
            "Rules nested under this one, for paths below it.",
        ),
    ],
    short: false,
    ask: "its storage path",
};

const SCHEMA_VIEW: Entry = Entry {
    what: "view",
    fields: &[
        nf("summary", NK::Str, "What the view is for, in a line."),
        nf(
            "rules",
            NK::Seq(&VIEW_RULE),
            "The view's rules: which requests reach which storage.",
        ),
    ],
    short: false,
    ask: "its name",
};

/// Where a path leads in a type's lists.
enum At {
    List(NK, &'static Entry),
    Entry(&'static Entry),
    Field(&'static NField),
}

/// The lists of entries a type has, by header.
fn root_list(ty: &str, root: &str) -> Option<NK> {
    Some(match (ty, root) {
        ("model", "validation-sets") => NK::Seq(&MODEL_VSET),
        ("model", "snaps") => NK::Map(&MODEL_SNAP),
        ("validation-set", "snaps") => NK::Map(&VS_SNAP),
        ("confdb-control", "groups") => NK::Seq(&CONTROL_GROUP),
        ("confdb-schema", "views") => NK::Map(&SCHEMA_VIEW),
        _ => return None,
    })
}

/// What the path names: a list, an entry or a key of one.
fn at(ty: &str, path: &str) -> Option<At> {
    let mut segs = path.split('.');
    let mut cur = match root_list(ty, segs.next()?)? {
        k @ (NK::Seq(e) | NK::Map(e)) => At::List(k, e),
        _ => return None,
    };
    for seg in segs {
        cur = match cur {
            At::List(_, e) => At::Entry(e),
            At::Entry(e) => {
                let f = e.fields.iter().find(|f| f.key == seg)?;
                match f.kind {
                    k @ (NK::Seq(e2) | NK::Map(e2)) => At::List(k, e2),
                    _ => At::Field(f),
                }
            }
            At::Field(_) => return None,
        };
    }
    Some(cur)
}

/// The path above this one.
fn parent(path: &str) -> &str {
    path.rsplit_once('.').map_or("", |(p, _)| p)
}

/// The last part of a path: a key, a name or an index.
fn leaf(path: &str) -> &str {
    path.rsplit_once('.').map_or(path, |(_, l)| l)
}

fn jget<'a>(v: &'a Value, segs: &[&str]) -> Option<&'a Value> {
    let mut cur = v;
    for s in segs {
        cur = match cur {
            Value::Array(a) => a.get(s.parse::<usize>().ok()?)?,
            Value::Object(o) => o.get(*s)?,
            _ => return None,
        };
    }
    Some(cur)
}

/// Set (or with `None` remove) what `segs` names inside `v`, making the
/// maps on the way; a list takes a new entry at its end.
fn jset(v: &mut Value, segs: &[&str], new: Option<Value>) {
    let Some((last, head)) = segs.split_last() else {
        if let Some(n) = new {
            *v = n;
        }
        return;
    };
    let mut cur = v;
    for s in head {
        if cur.is_null() {
            *cur = Value::Object(Default::default());
        }
        cur = match cur {
            Value::Array(a) => match s.parse::<usize>() {
                Ok(i) if i < a.len() => &mut a[i],
                _ => return,
            },
            Value::Object(o) => o.entry(s.to_string()).or_insert(Value::Null),
            _ => return,
        };
    }
    if cur.is_null() {
        *cur = Value::Object(Default::default());
    }
    match (cur, new) {
        (Value::Array(a), Some(n)) => match last.parse::<usize>() {
            Ok(i) if i < a.len() => a[i] = n,
            _ => a.push(n),
        },
        (Value::Array(a), None) => {
            if let Some(i) = last.parse::<usize>().ok().filter(|i| *i < a.len()) {
                a.remove(i);
            }
        }
        (Value::Object(o), Some(n)) => {
            o.insert(last.to_string(), n);
        }
        (Value::Object(o), None) => {
            o.remove(*last);
        }
        _ => {}
    }
}

fn empty(v: &Value) -> bool {
    match v {
        Value::Null => true,
        Value::Array(a) => a.is_empty(),
        Value::Object(o) => o.is_empty(),
        _ => false,
    }
}

impl Sheet {
    /// The value at a nested path, as the draft holds it.
    fn nget_raw(&self, path: &str) -> Option<Value> {
        let segs: Vec<&str> = path.split('.').collect();
        if segs[0] == "snaps" {
            let s = self.draft.snap(segs.get(1)?)?;
            let Some(field) = segs.get(2) else {
                return Some(Value::Object(Default::default()));
            };
            let v = match s.get(field) {
                Some(v) => Value::String(v.into()),
                None => {
                    let (_, j) = s.raw.iter().find(|(k, _)| k == field)?;
                    serde_json::from_str(j).ok()?
                }
            };
            return jget(&v, &segs[3..]).cloned();
        }
        let Some(HVal::X(j)) = self.draft.get(segs[0]) else {
            return None;
        };
        let v: Value = serde_json::from_str(j).ok()?;
        jget(&v, &segs[1..]).cloned()
    }

    fn nset_raw(&mut self, path: &str, new: Option<Value>) {
        let segs: Vec<&str> = path.split('.').collect();
        if segs[0] == "snaps" {
            let (Some(name), Some(field)) = (segs.get(1), segs.get(2)) else {
                return;
            };
            let Some(s) = self.draft.snap_mut(name) else {
                return;
            };
            let mut v = match s.get(field) {
                Some(v) => Value::String(v.into()),
                None => s
                    .raw
                    .iter()
                    .find(|(k, _)| k == field)
                    .and_then(|(_, j)| serde_json::from_str(j).ok())
                    .unwrap_or(Value::Null),
            };
            if segs.len() == 3 {
                v = new.unwrap_or(Value::Null);
            } else {
                jset(&mut v, &segs[3..], new);
            }
            s.unset(field);
            s.raw.retain(|(k, _)| k != field);
            match v {
                Value::String(t) => s.set(field, &t),
                v if empty(&v) => {}
                v => s.raw.push((field.to_string(), v.to_string())),
            }
            return;
        }
        let mut v = match self.draft.get(segs[0]) {
            Some(HVal::X(j)) => serde_json::from_str(j).unwrap_or(Value::Null),
            _ => Value::Null,
        };
        if v.is_null() {
            v = match root_list(&self.draft.ty, segs[0]) {
                Some(NK::Seq(_)) => Value::Array(Vec::new()),
                _ => Value::Object(Default::default()),
            };
        }
        if segs.len() == 1 {
            v = new.unwrap_or(Value::Null);
        } else {
            jset(&mut v, &segs[1..], new);
        }
        // emptied: the header goes, unless the draft came with it empty
        let kept = matches!(self.orig.get(segs[0]), Some(HVal::X(j)) if j == "[]" || j == "{}");
        if empty(&v) && !kept {
            self.draft.set(segs[0], None);
        } else {
            self.draft.set(segs[0], Some(HVal::X(v.to_string())));
        }
    }

    /// Whether the entry at `path` may be a bare string for its presence.
    fn short_at(&self, path: &str) -> bool {
        matches!(at(self.ty(), path), Some(At::Entry(e)) if e.short)
    }

    /// The value at a nested path. A component written as its presence
    /// alone has that presence.
    fn nget(&self, path: &str) -> Option<Value> {
        let up = parent(path);
        if leaf(path) == "presence" && self.short_at(up) {
            if let Some(Value::String(p)) = self.nget_raw(up) {
                return Some(Value::String(p));
            }
        }
        self.nget_raw(path)
    }

    /// Set, or with `None` remove, the value at a nested path. A component
    /// stays its presence alone until it is given another key.
    fn nset(&mut self, path: &str, new: Option<Value>) {
        let (up, key) = (parent(path).to_string(), leaf(path).to_string());
        if self.short_at(&up) {
            match (self.nget_raw(&up), key.as_str(), &new) {
                (Some(Value::String(_)) | None, "presence", Some(p)) => {
                    return self.nset_raw(&up, Some(p.clone()));
                }
                (Some(Value::String(p)), _, Some(n)) => {
                    let mut o = serde_json::Map::new();
                    o.insert("presence".into(), Value::String(p));
                    o.insert(key, n.clone());
                    return self.nset_raw(&up, Some(Value::Object(o)));
                }
                (Some(Value::String(_)), _, None) => return,
                _ => {}
            }
        }
        self.nset_raw(path, new);
    }

    /// The entries of the list at `path`: indexes, or names.
    fn entry_keys(&self, path: &str) -> Vec<String> {
        if path == "snaps" {
            return self.draft.snaps.iter().map(|s| s.name.clone()).collect();
        }
        match self.nget_raw(path) {
            Some(Value::Array(a)) => (0..a.len()).map(|i| i.to_string()).collect(),
            Some(Value::Object(o)) => o.keys().cloned().collect(),
            _ => Vec::new(),
        }
    }

    /// Whether a key of an entry is one this draft can have.
    fn key_applies(&self, path: &str, key: &str) -> bool {
        match (parent(path), key) {
            // a classic snap: only in a classic model
            ("snaps", "classic") => {
                self.draft.scalar("classic") == Some("true")
                    || self.nget(&format!("{path}.classic")).is_some()
            }
            _ => true,
        }
    }

    /// The rows of the entry at `path`, when it is unfolded: its keys,
    /// and under a key that is a list, that list's entries.
    fn entry_rows(&self, path: &str, e: &'static Entry, rows: &mut Vec<Row>) {
        if !self.fold.is_open(path) {
            return;
        }
        for f in e.fields {
            if !self.key_applies(path, f.key) {
                continue;
            }
            let p = format!("{path}.{}", f.key);
            match f.kind {
                NK::Seq(e2) | NK::Map(e2) => {
                    rows.push(Row::List(p.clone()));
                    self.list_rows(&p, e2, rows);
                }
                _ => rows.push(Row::Field(p)),
            }
        }
    }

    /// The entries of the list at `path`, each with its rows.
    fn list_rows(&self, path: &str, e: &'static Entry, rows: &mut Vec<Row>) {
        for k in self.entry_keys(path) {
            let p = format!("{path}.{k}");
            rows.push(Row::Entry(p.clone()));
            self.entry_rows(&p, e, rows);
        }
    }

    /// The path a row's fold is kept under, for a row that has one.
    fn fold_path(row: &Row) -> Option<String> {
        match row {
            Row::Snap(n) => Some(format!("snaps.{n}")),
            Row::View(n) => Some(format!("views.{n}")),
            Row::Entry(p) => Some(p.clone()),
            _ => None,
        }
    }

    fn row_of(path: &str) -> Row {
        match path.split_once('.') {
            Some(("snaps", n)) if !n.contains('.') => Row::Snap(n.into()),
            Some(("views", n)) if !n.contains('.') => Row::View(n.into()),
            _ => Row::Entry(path.into()),
        }
    }

    fn select_row(&mut self, row: &Row) {
        if let Some(i) = self.rows.iter().position(|r| r == row) {
            self.state.select(Some(i));
        }
    }

    /// `→`: the entry's keys as rows.
    fn unfold(&mut self) {
        if let Some(p) = self.selected_row().as_ref().and_then(Self::fold_path) {
            self.fold.open(&p);
            self.refresh();
        }
    }

    /// `←`: fold the entry, from its row or from one of its keys.
    fn fold_up(&mut self) {
        let Some(row) = self.selected_row() else {
            return;
        };
        let mut p = match (&row, Self::fold_path(&row)) {
            (_, Some(p)) if self.fold.is_open(&p) => p,
            (Row::Entry(p) | Row::Field(p) | Row::List(p), _) => parent(p).to_string(),
            _ => return,
        };
        // from a key or a list under an entry: up to that entry
        while !p.is_empty() && !matches!(at(self.ty(), &p), Some(At::Entry(_))) {
            p = parent(&p).to_string();
        }
        if p.is_empty() {
            return;
        }
        self.fold.close(&p);
        self.refresh();
        self.select_row(&Self::row_of(&p));
    }

    fn toggle(&mut self, path: &str) {
        if self.fold.is_open(path) {
            self.fold.close(path);
        } else {
            self.fold.open(path);
        }
        self.refresh();
    }

    /// An entry's row: what names it, and what else it says.
    fn entry_label(&self, path: &str) -> (String, String) {
        let v = self.nget_raw(path).unwrap_or(Value::Null);
        let text = |k: &str| v.get(k).and_then(Value::as_str).unwrap_or("").to_string();
        let words = |k: &str| {
            v.get(k)
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(", ")
                })
                .unwrap_or_default()
        };
        match at(self.ty(), path) {
            Some(At::Entry(e)) if e.what == "validation set" => {
                let acct = match text("account-id") {
                    a if a.is_empty() => "(the brand)".to_string(),
                    a => a,
                };
                let seq = match text("sequence") {
                    s if s.is_empty() => String::new(),
                    s => format!(", sequence {s}"),
                };
                (
                    format!("{acct}/{}", text("name")),
                    format!("{}{seq}", text("mode")),
                )
            }
            Some(At::Entry(e)) if e.what == "group" => {
                let n = leaf(path).parse::<usize>().map_or(0, |i| i + 1);
                let views = v.get("views").and_then(Value::as_array).map_or(0, Vec::len);
                (
                    format!("group {n}"),
                    format!(
                        "{}  ·  {views} view{}",
                        words("operators"),
                        if views == 1 { "" } else { "s" }
                    ),
                )
            }
            Some(At::Entry(e)) if e.what == "rule" => {
                let storage = text("storage");
                let request = match text("request") {
                    r if r.is_empty() => storage.clone(),
                    r => r,
                };
                let access = match text("access") {
                    a if a.is_empty() => "read-write".to_string(),
                    a => a,
                };
                (request, format!("→ {storage}  {access}"))
            }
            Some(At::Entry(e)) if e.short => {
                let presence = self
                    .nget(&format!("{path}.presence"))
                    .and_then(|p| p.as_str().map(str::to_string))
                    .unwrap_or_default();
                (leaf(path).to_string(), presence)
            }
            _ => (leaf(path).to_string(), String::new()),
        }
    }

    /// A key's value as its row shows it.
    fn field_shown(&self, path: &str) -> Option<String> {
        if leaf(path) == "@channel" {
            let name = leaf(parent(path));
            return self.pending.get(name).map(|ch| {
                format!(
                    "{} (its revision when writing)",
                    if ch.is_empty() { "latest/stable" } else { ch }
                )
            });
        }
        match self.nget(path)? {
            Value::String(s) => Some(s),
            Value::Array(a) if a.iter().all(Value::is_string) => Some(
                a.iter()
                    .filter_map(Value::as_str)
                    .collect::<Vec<_>>()
                    .join(", "),
            ),
            Value::Array(a) => Some(format!(
                "{} entr{}",
                a.len(),
                if a.len() == 1 { "y" } else { "ies" }
            )),
            Value::Object(o) => Some(format!(
                "{} key{}",
                o.len(),
                if o.len() == 1 { "" } else { "s" }
            )),
            other => Some(other.to_string()),
        }
    }

    /// The title of the list at `path`, with how many it holds.
    fn list_title(&self, path: &str) -> String {
        let n = self.entry_keys(path).len();
        let name = match leaf(path) {
            "validation-sets" => "Validation sets",
            "groups" => "Groups",
            "views" => "Views",
            other => other,
        };
        format!("{name} ({n})")
    }

    /// Whether nested field `p` is one the store fills in when writing: a
    /// waiting snap's `id`, and a model snap's `type`.
    fn filled_on_write(&self, p: &str) -> bool {
        let Some(rest) = p.strip_prefix("snaps.") else {
            return false;
        };
        let Some((name, key)) = rest.split_once('.') else {
            return false;
        };
        self.is_pending(name) && (key == "id" || (key == "type" && self.ty() == "model"))
    }

    fn nested_line(&self, row: &Row, spans: &mut Vec<Span<'static>>, width: usize) {
        let t = self.t;
        match row {
            Row::List(p) if !p.contains('.') => {
                spans.extend(widgets::section(
                    &self.list_title(p),
                    "a adds one",
                    width.saturating_sub(3),
                    t,
                ));
            }
            Row::List(p) => {
                let indent = 2 * p.matches('.').count();
                spans.push(Span::raw(" ".repeat(indent)));
                spans.push(Span::styled(self.list_title(p), t.heading()));
                if self.entry_keys(p).is_empty() {
                    spans.push(Span::styled("  a adds one", t.dim()));
                }
            }
            Row::Entry(p) => {
                let indent = 2 * p.matches('.').count();
                spans.push(Span::raw(" ".repeat(indent.saturating_sub(2))));
                spans.push(self.fold_mark(p));
                let (name, rest) = self.entry_label(p);
                let w = name.chars().count();
                spans.push(Span::styled(name, t.accent()));
                spans.push(Span::raw(
                    " ".repeat(22usize.saturating_sub(indent + w) + 1),
                ));
                spans.push(Span::styled(rest, t.dim()));
            }
            Row::Field(p) => {
                let indent = 2 * p.matches('.').count();
                let key = leaf(p).trim_start_matches('@');
                spans.push(Span::raw(" ".repeat(indent)));
                spans.push(Span::styled(key.to_string(), t.accent()));
                spans.push(Span::raw(
                    " ".repeat(22usize.saturating_sub(indent + key.chars().count()) + 1),
                ));
                if let Mode::Edit(eh, input) = &self.mode {
                    if eh.strip_prefix('/') == Some(p.as_str()) {
                        spans.extend(input.spans(t));
                        return;
                    }
                }
                match self.field_shown(p) {
                    Some(v) if !v.is_empty() => {
                        let room = width.saturating_sub(indent + 26).max(8);
                        let mut v: String = v.chars().take(room).collect();
                        if v.chars().count() >= room {
                            v.pop();
                            v.push('…');
                        }
                        spans.push(Span::raw(v));
                    }
                    // a snap's ID (a model's type too) the store gives when writing
                    _ if self.filled_on_write(p) => {
                        spans.push(Span::styled("filled on write", t.dim()))
                    }
                    _ => spans.push(Span::styled(widgets::UNSET, t.dim())),
                }
            }
            _ => {}
        }
    }

    fn fold_mark(&self, path: &str) -> Span<'static> {
        Span::styled(
            if self.fold.is_open(path) {
                "▾ "
            } else {
                "▸ "
            },
            self.t.dim(),
        )
    }

    /// The pane's words for a nested row.
    fn nested_detail(&self, row: &Row, lines: &mut Vec<Line<'static>>) -> String {
        let t = self.t;
        match row {
            Row::List(p) => {
                if let Some(At::List(_, e)) = at(self.ty(), p) {
                    lines.push(Line::raw(format!(
                        "a adds a {}: {}. Enter on one shows its keys; d removes it.",
                        e.what, e.ask
                    )));
                }
                leaf(p).to_string()
            }
            Row::Entry(p) => {
                let what = match at(self.ty(), p) {
                    Some(At::Entry(e)) => e.what,
                    _ => "entry",
                };
                lines.push(Line::styled(
                    "Enter (or →) shows its keys, ← folds them; d removes it.",
                    t.dim(),
                ));
                format!("{what} {}", self.entry_label(p).0)
            }
            Row::Field(p) => {
                if let Some(At::Field(f)) = at(self.ty(), p) {
                    if let Some(v) = self.field_shown(p) {
                        lines.push(Line::from(v));
                        lines.push(Line::raw(""));
                    }
                    lines.push(Line::raw(f.about));
                    let hint = match f.kind {
                        NK::Words => "A comma-separated list.",
                        NK::Doc => "Enter opens it in the editor, alone.",
                        _ => "",
                    };
                    if !hint.is_empty() {
                        lines.push(Line::styled(hint, t.dim()));
                    }
                }
                leaf(p).trim_start_matches('@').to_string()
            }
            _ => String::new(),
        }
    }

    /// Enter on a key of an entry.
    fn open_field(&mut self, p: &str) {
        let Some(At::Field(f)) = at(self.ty(), p) else {
            return;
        };
        let key = format!("/{p}");
        match f.kind {
            NK::Channel => {
                let name = leaf(parent(p)).to_string();
                self.channel_menu(&name);
            }
            NK::Choice(values) => {
                let mut m = Menu::new(
                    f.key,
                    Purpose::Pick(key),
                    values
                        .iter()
                        .map(|v| (v.to_string(), v.to_string()))
                        .collect(),
                );
                if let Some(Value::String(cur)) = self.nget(p) {
                    m.select(&cur);
                }
                self.mode = Mode::Menu(Box::new(m));
            }
            NK::Doc => self.doc_edit = Some(p.to_string()),
            _ => {
                let cur = match self.nget(p) {
                    Some(Value::String(s)) => s,
                    Some(Value::Array(a)) => a
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>()
                        .join(", "),
                    _ => String::new(),
                };
                self.mode = Mode::Edit(key, Input::new(&cur));
            }
        }
    }

    /// What follows a change under `p`: the store's remarks on it are
    /// stale, and a validation set's snap given a revision isn't looked
    /// up in a channel any more.
    fn touched(&mut self, p: &str) {
        let segs: Vec<&str> = p.split('.').collect();
        if segs[0] == "snaps" {
            if let Some(n) = segs.get(1) {
                self.clear_store(&format!("snaps[{n}]"));
                if self.ty() == "validation-set"
                    && segs.get(2) == Some(&"revision")
                    && segs.len() == 3
                    && self.nget(p).is_some()
                {
                    self.pending.remove(*n);
                }
            }
        } else {
            self.clear_store(segs[0]);
        }
    }

    /// A typed value for a key of an entry.
    fn commit_field(&mut self, p: &str, v: &str) {
        let Some(At::Field(f)) = at(self.ty(), p) else {
            return;
        };
        let v = v.trim();
        let new = match f.kind {
            NK::Words => {
                let l: Vec<Value> = v
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(|s| Value::String(s.into()))
                    .collect();
                (!l.is_empty()).then_some(Value::Array(l))
            }
            NK::Int if !v.is_empty() && !v.bytes().all(|b| b.is_ascii_digit()) => {
                self.say(format!("{} takes a whole number, not '{v}'", f.key), true);
                return;
            }
            _ => (!v.is_empty()).then(|| Value::String(v.into())),
        };
        self.nset(p, new);
        self.touched(p);
    }

    /// The list `a` adds to from where the cursor is: the list itself,
    /// or the one the entry or key under the cursor is in.
    fn list_here(&self) -> Option<String> {
        let mut p = match self.selected_row()? {
            Row::List(p) => return Some(p),
            Row::Entry(p) | Row::Field(p) => p,
            Row::View(_) => return Some("views".into()),
            _ => return None,
        };
        loop {
            p = parent(&p).to_string();
            if p.is_empty() {
                return None;
            }
            if matches!(at(self.ty(), &p), Some(At::List(..))) {
                return Some(p);
            }
        }
    }

    /// `a` in a list: ask what makes an entry of it.
    fn add_entry(&mut self, list: &str) {
        if list == "snaps" {
            return self.add_snap();
        }
        let Some(At::List(_, e)) = at(self.ty(), list) else {
            return;
        };
        let mut m = Menu::new(
            &format!("add a {}: {}", e.what, e.ask),
            Purpose::AddEntry(list.to_string()),
            Vec::new(),
        );
        m.typed = true;
        self.mode = Mode::Menu(Box::new(m));
    }

    /// The entry typed for the list at `list`: made, unfolded, selected.
    fn make_entry(&mut self, list: &str, typed: &str) {
        let Some(At::List(kind, e)) = at(self.ty(), list) else {
            return;
        };
        let typed = typed.trim();
        if typed.is_empty() {
            return;
        }
        let words = |s: &str| -> Value {
            Value::Array(
                s.split(',')
                    .map(str::trim)
                    .filter(|w| !w.is_empty())
                    .map(|w| Value::String(w.into()))
                    .collect(),
            )
        };
        let path = match kind {
            NK::Map(_) => {
                if !d::valid_snap_name(typed) {
                    self.say(
                        format!(
                            "'{typed}' isn't a {} name: lowercase letters, digits and '-'",
                            e.what
                        ),
                        true,
                    );
                    return;
                }
                let p = format!("{list}.{typed}");
                if self.nget_raw(&p).is_some() {
                    self.say(format!("there is a {} {typed} already", e.what), false);
                } else if e.short {
                    self.nset_raw(&p, Some(Value::String("required".into())));
                } else {
                    let mut o = serde_json::Map::new();
                    if e.what == "view" {
                        o.insert("rules".into(), Value::Array(Vec::new()));
                    }
                    self.nset_raw(&p, Some(Value::Object(o)));
                }
                p
            }
            _ => {
                let mut o = serde_json::Map::new();
                match e.what {
                    "validation set" => {
                        match typed.split_once('/') {
                            Some((a, n)) => {
                                o.insert("account-id".into(), Value::String(a.trim().into()));
                                o.insert("name".into(), Value::String(n.trim().into()));
                            }
                            None => {
                                o.insert("name".into(), Value::String(typed.into()));
                            }
                        }
                        o.insert("mode".into(), Value::String("enforce".into()));
                    }
                    "group" => {
                        o.insert("operators".into(), words(typed));
                        o.insert("authentications".into(), words("operator-key"));
                    }
                    _ => {
                        o.insert("storage".into(), Value::String(typed.into()));
                    }
                }
                let i = self.entry_keys(list).len();
                self.nset_raw(&format!("{list}.{i}"), Some(Value::Object(o)));
                format!("{list}.{i}")
            }
        };
        self.touched(&path);
        self.fold.open(&path);
        // a list under a folded entry: that entry shows it
        self.fold.open(parent(list));
        self.refresh();
        self.select_row(&Self::row_of(&path));
        // a validation set's mode is the one thing to choose
        if e.what == "validation set" {
            let mode = format!("{path}.mode");
            self.select_row(&Row::Field(mode.clone()));
            self.open_field(&mode);
        }
    }

    /// `d` on a nested row: the entry, or the key's value.
    fn remove_nested(&mut self, row: &Row) {
        match row {
            Row::Entry(p) => {
                let (name, _) = self.entry_label(p);
                self.nset_raw(p, None);
                self.fold.removed(p);
                self.touched(p);
                self.refresh();
                self.say(format!("removed {name}"), false);
            }
            Row::Field(p) if leaf(p) == "@channel" => {
                let name = leaf(parent(p)).to_string();
                self.pending.remove(&name);
                self.refresh();
            }
            Row::Field(p) => {
                if leaf(p) == "presence" && self.short_at(parent(p)) {
                    self.say(
                        "a component has a presence: d on the component removes it",
                        false,
                    );
                    return;
                }
                self.nset(p, None);
                self.touched(p);
                self.refresh();
            }
            _ => {}
        }
    }

    /// The editor on one value: a document (a schema's storage, a rule's
    /// content) as JSON, taken back when it still is JSON.
    fn run_doc_editor(&mut self, p: &str) {
        let v = self
            .nget_raw(p)
            .unwrap_or_else(|| Value::Object(Default::default()));
        let text = serde_json::to_string_pretty(&v).unwrap_or_default() + "\n";
        let Some(back) = self.edit_file("sheet-edit-value.json", &text) else {
            return;
        };
        match serde_json::from_slice::<Value>(&back) {
            Ok(v) => {
                self.nset_raw(p, (!empty(&v)).then_some(v));
                self.touched(p);
                self.refresh();
                self.say(
                    format!("{}: back from the editor, checked again", leaf(p)),
                    false,
                );
            }
            Err(e) => self.say(
                format!("{}: not JSON ({e}) — kept as it was", leaf(p)),
                true,
            ),
        }
    }
}

// ---- the command --------------------------------------------------------------

fn usage() -> u8 {
    eprintln!(
        "usage: idiot-helper ui draft <draft.json> --type <model|system-user|validation-set> --result <file> [--mode new|edit] [--arch <a>] [--choices <dir>] [--given h,…] [--kept h,…] [--problems <file>] [--pending <file>] [--snaps-cmd <cmd>] [--channels-cmd <cmd>] [--accounts-cmd <cmd>] [--until-for <length>]"
    );
    2
}

/// `level\tat\tmessage` lines as problems.
fn read_problems(text: &str) -> Vec<Problem> {
    text.lines()
        .filter_map(|l| {
            let mut p = l.splitn(3, '\t');
            let (lvl, at, msg) = (p.next()?, p.next()?, p.next()?);
            Some(Problem {
                error: lvl == "error",
                at: at.into(),
                msg: msg.into(),
            })
        })
        .collect()
}

pub fn run(args: &[String]) -> u8 {
    let mut file = None;
    let mut opts: HashMap<&str, String> = HashMap::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            o @ ("--type" | "--result" | "--mode" | "--arch" | "--choices" | "--given"
            | "--kept" | "--problems" | "--pending" | "--snaps-cmd" | "--channels-cmd"
            | "--accounts-cmd" | "--until-for") => match it.next() {
                Some(v) => {
                    opts.insert(o, v.clone());
                }
                None => return usage(),
            },
            f if file.is_none() && !f.starts_with('-') => file = Some(f.to_string()),
            _ => return usage(),
        }
    }
    let (Some(file), Some(ty), Some(result)) = (file, opts.get("--type"), opts.get("--result"))
    else {
        return usage();
    };
    let edit = match opts.get("--mode").map(String::as_str) {
        None | Some("new") => false,
        Some("edit") => true,
        _ => return usage(),
    };
    let bytes = match std::fs::read(&file) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("idiot-helper ui: {file}: {e}");
            return 2;
        }
    };
    let draft = match Draft::parse(&bytes) {
        Ok(d) if d.ty == *ty => d,
        Ok(d) => {
            eprintln!("idiot-helper ui: {file} is a {}, not a {ty}", d.ty);
            return 2;
        }
        Err(e) => {
            eprintln!("idiot-helper ui: {file}: {e}");
            return 2;
        }
    };
    let mut s = Sheet::new(
        draft,
        Theme::from_env(),
        edit,
        opts.get("--arch").map_or("", |a| a),
    );
    let list = |k: &str| -> BTreeSet<String> {
        opts.get(k)
            .map(|v| {
                v.split(',')
                    .filter(|h| !h.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default()
    };
    s.given = list("--given");
    s.kept = list("--kept");
    s.link_authority();
    if let Some(l) = opts.get("--until-for") {
        match d::parse_length(l).filter(|l| *l > 0) {
            Some(l) if s.ty() == "system-user" => s.until_len = Some(l),
            _ => return usage(),
        }
    }
    if let Some(dir) = opts.get("--choices") {
        for name in [
            "grade",
            "models",
            "ssh-keys",
            "next",
            "was",
            "cred",
            "essentials",
            "names",
            "stores",
        ] {
            if let Ok(t) = std::fs::read_to_string(std::path::Path::new(dir).join(name)) {
                let l: Vec<String> = t
                    .lines()
                    .filter(|l| !l.is_empty())
                    .map(str::to_string)
                    .collect();
                if !l.is_empty() {
                    s.choices.insert(name.into(), l);
                }
            }
        }
    }
    if let Some(p) = opts.get("--problems") {
        s.store = read_problems(&std::fs::read_to_string(p).unwrap_or_default());
    }
    if let Some(p) = opts.get("--pending") {
        for l in std::fs::read_to_string(p).unwrap_or_default().lines() {
            if let Some((n, c)) = l.split_once('\t') {
                s.pending.insert(n.into(), c.into());
            } else if !l.is_empty() {
                s.pending.insert(l.into(), String::new());
            }
        }
        s.keep_pending();
    }
    s.snaps_cmd = opts.get("--snaps-cmd").cloned();
    s.accounts_cmd = opts.get("--accounts-cmd").cloned();
    s.channels_cmd = opts.get("--channels-cmd").cloned();
    if let Some(dir) = std::path::Path::new(&file).parent() {
        if !dir.as_os_str().is_empty() {
            s.work = dir.to_path_buf();
        }
    }
    s.refresh();
    // the first row with a problem, else the first
    let first = (0..s.rows.len())
        .find(|&i| s.row_problems(i).iter().any(|p| s.blocks(p)))
        .unwrap_or(0);
    s.state.select(Some(first));
    let rc = super::run_screen(&mut s);
    if rc != 0 {
        return rc;
    }
    let Some(out) = s.out.take() else {
        return 1;
    };
    if let Err(e) = std::fs::write(result, s.result()) {
        eprintln!("idiot-helper ui: {result}: {e}");
        return 2;
    }
    use std::io::Write;
    if std::io::stdout().lock().write_all(out.as_bytes()).is_err() {
        return 2;
    }
    0
}

#[cfg(test)]
mod tests {
    use super::super::test::{key, keys, render, send, text};
    use super::*;

    /// A model as the shell fills one in on amd64: model not given, the
    /// essential snaps looked up.
    const MODEL: &str = r#"{
  "type": "model",
  "authority-id": "abc",
  "series": "16",
  "brand-id": "abc",
  "architecture": "amd64",
  "base": "core26",
  "grade": "signed",
  "timestamp": "2026-12-01T10:00:00Z",
  "snaps": [
    {"name": "snapd", "type": "snapd", "default-channel": "latest/stable", "id": "PMrrV4ml8uWuEUDBT8dSGnKUYbevVhc4"},
    {"name": "core26", "type": "base", "default-channel": "latest/stable", "id": "kGsvSYbA4fNyPrKXHuNnXzdkpZwYtDfm"},
    {"name": "pc", "type": "gadget", "default-channel": "26/stable", "id": "UqFziVZDHLSyO3TqSWgNBoAdHbLI4dAH"},
    {"name": "pc-kernel", "type": "kernel", "default-channel": "26/stable", "id": "pYVQrBcKmBa0mZ4CCN7ExT6jH8rY1hza"}
  ]
}"#;

    fn sheet(json: &str) -> Sheet {
        let mut s = Sheet::new(
            Draft::parse(json.as_bytes()).unwrap(),
            Theme { color: true },
            false,
            "amd64",
        );
        s.editor = "false".into();
        s
    }

    fn screen(s: &mut Sheet, w: u16, h: u16) -> String {
        text(&render(s, w, h))
    }

    fn select(s: &mut Sheet, row: Row) {
        let i = s.rows.iter().position(|r| *r == row).expect("row shown");
        s.state.select(Some(i));
    }

    fn wait_load(s: &mut Sheet) {
        for _ in 0..200 {
            s.tick();
            match &s.mode {
                Mode::Menu(m) if m.load.is_some() => {
                    std::thread::sleep(std::time::Duration::from_millis(10))
                }
                _ => return,
            }
        }
        panic!("the load didn't finish");
    }

    #[test]
    fn an_empty_list_is_kept() {
        let json = r#"{"type":"system-user","authority-id":"a","brand-id":"a","email":"e@example.com","username":"u","series":["16"],"models":[],"since":"2026-01-01T00:00:00Z","until":"2026-06-01T00:00:00Z"}"#;
        let mut s = sheet(json);
        assert_eq!(s.draft.get("models"), Some(&HVal::L(Vec::new())));
        // Enter, nothing typed, Enter: still there, still empty
        select(&mut s, Row::Header("models".into()));
        send(&mut s, &keys("\n\n"));
        let v: serde_json::Value = serde_json::from_str(&s.output().unwrap()).unwrap();
        assert_eq!(v["models"], serde_json::json!([]));
        let m = r#"{"type":"model","authority-id":"a","brand-id":"a","model":"m","series":"16","classic":"true","distribution":"ubuntu","architecture":"amd64","snaps":[]}"#;
        let s = sheet(m);
        let v: serde_json::Value = serde_json::from_str(&s.output().unwrap()).unwrap();
        assert_eq!(v["snaps"], serde_json::json!([]));
    }

    #[test]
    fn a_header_that_was_not_set() {
        // a menu of the fixed values, on a row shown though unset
        let mut s = sheet(MODEL);
        select(&mut s, Row::Header("storage-safety".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        let Mode::Menu(m) = &s.mode else {
            panic!("no menu")
        };
        let ks: Vec<&str> = m.choices.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(ks, ["encrypted", "prefer-encrypted", "prefer-unencrypted"]);
        send(&mut s, &[key(KeyCode::Down), key(KeyCode::Enter)]);
        assert_eq!(s.draft.scalar("storage-safety"), Some("prefer-encrypted"));
        let v: serde_json::Value = serde_json::from_str(&s.output().unwrap()).unwrap();
        assert_eq!(v["storage-safety"], "prefer-encrypted");
        // store and revision have rows in a new model too
        for h in ["store", "revision"] {
            assert!(s.rows.contains(&Row::Header(h.into())), "{h}");
        }
        // d clears it again
        send(&mut s, &keys("d"));
        assert!(s.draft.get("storage-safety").is_none());
    }

    #[test]
    fn the_saved_stores() {
        // the store row offers the saved stores, none, or one typed
        let mut s = sheet(MODEL);
        s.choices.insert(
            "stores".into(),
            vec!["abcStore123\tacme".into(), "xyzStore9\tlab".into()],
        );
        select(&mut s, Row::Header("store".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        let Mode::Menu(m) = &s.mode else {
            panic!("no menu")
        };
        let ks: Vec<&str> = m.choices.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(ks, ["", "abcStore123", "xyzStore9"]);
        assert!(m.choices[1].1.contains("acme"), "{:?}", m.choices);
        assert!(m.typed, "a store ID can be typed");
        send(&mut s, &[key(KeyCode::Down), key(KeyCode::Enter)]);
        assert_eq!(s.draft.scalar("store"), Some("abcStore123"));
        // none leaves it out: the global store
        send(
            &mut s,
            &[key(KeyCode::Enter), key(KeyCode::Up), key(KeyCode::Enter)],
        );
        assert!(s.draft.get("store").is_none());
    }

    #[test]
    fn a_menus_keys_in_the_footer() {
        // the title is the header's name; how to use the menu is the footer
        let mut s = sheet(MODEL);
        select(&mut s, Row::Header("preseed-authority".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        let Mode::Menu(m) = &s.mode else {
            panic!("no menu")
        };
        assert_eq!(m.title, "preseed-authority");
        let out = screen(&mut s, 100, 30);
        assert!(
            out.contains("Space choose") && out.contains("Esc back"),
            "{out}"
        );
        assert!(
            !out.contains("e editor"),
            "the sheet's keys are not the menu's: {out}"
        );
        // series is fixed: nothing beside it
        send(&mut s, &[key(KeyCode::Esc)]);
        let out = screen(&mut s, 100, 30);
        let row = out.lines().find(|l| l.contains("series")).unwrap();
        assert!(
            !row.contains("only series") && !row.contains("when writing"),
            "{row}"
        );
    }

    #[test]
    fn a_system_users_serials() {
        let mut s = user_sheet();
        s.draft.set("models", Some(HVal::L(vec!["kiosk".into()])));
        s.refresh();
        for h in ["serials", "user-presence", "force-password-change"] {
            assert!(s.rows.contains(&Row::Header(h.into())), "{h}");
        }
        select(&mut s, Row::Header("serials".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("0001, 0002\n"));
        let v: serde_json::Value = serde_json::from_str(&s.output().unwrap()).unwrap();
        assert_eq!(v["serials"], serde_json::json!(["0001", "0002"]));
        assert_eq!(v["format"], "1");
        // user-presence and force-password-change: menus
        select(&mut s, Row::Header("user-presence".into()));
        send(&mut s, &[key(KeyCode::Enter), key(KeyCode::Enter)]);
        assert_eq!(s.draft.scalar("user-presence"), Some("until-expiration"));
        select(&mut s, Row::Header("force-password-change".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        let Mode::Menu(m) = &s.mode else {
            panic!("no menu")
        };
        assert_eq!(m.choices.len(), 2);
    }

    #[test]
    fn a_header_snapd_does_not_define() {
        let mut s = sheet(MODEL);
        send(&mut s, &keys("a"));
        send(&mut s, &keys("x-fleet\n"));
        assert!(matches!(&s.mode, Mode::Edit(h, _) if h == "x-fleet"));
        send(&mut s, &keys("blue\n"));
        assert!(s.rows.contains(&Row::Header("x-fleet".into())));
        let v: serde_json::Value = serde_json::from_str(&s.output().unwrap()).unwrap();
        assert_eq!(v["x-fleet"], "blue");
        // a name that isn't one, and one that has a row
        send(&mut s, &keys("a"));
        send(&mut s, &keys("X Fleet\n"));
        assert!(s
            .message
            .as_ref()
            .is_some_and(|(m, _)| m.contains("isn't a header name")));
        send(&mut s, &keys("a"));
        send(&mut s, &keys("display-name\n"));
        assert!(matches!(&s.mode, Mode::Edit(h, _) if h == "display-name"));
        send(&mut s, &[key(KeyCode::Esc)]);
        // nothing typed: no row is left behind
        send(&mut s, &keys("a"));
        send(&mut s, &keys("x-other\n"));
        send(&mut s, &[key(KeyCode::Esc)]);
        assert!(!s.rows.contains(&Row::Header("x-other".into())));
    }

    #[test]
    fn authority_delegation() {
        let mut s = sheet(MODEL);
        let out = screen(&mut s, 100, 60);
        assert!(out.contains("Authority delegation"), "{out}");
        assert_eq!(out.matches("the brand alone").count(), 3, "{out}");
        // delegating serials: a typed account
        select(&mut s, Row::Header("serial-authority".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("partner\n"));
        let v: serde_json::Value = serde_json::from_str(&s.output().unwrap()).unwrap();
        assert_eq!(v["serial-authority"], serde_json::json!(["partner"]));
        // any account for system users: the string, also after the row
        // is opened again and closed unchanged
        select(&mut s, Row::Header("system-user-authority".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys(" \n"));
        assert_eq!(
            s.draft.get("system-user-authority"),
            Some(&HVal::S("*".into()))
        );
        send(&mut s, &[key(KeyCode::Enter), key(KeyCode::Enter)]);
        let v: serde_json::Value = serde_json::from_str(&s.output().unwrap()).unwrap();
        assert_eq!(v["system-user-authority"], "*");
        // the saved logins' accounts are offered
        s.cache
            .insert("accounts".into(), vec!["work\tacctWORK\t\t\t".into()]);
        select(&mut s, Row::Header("preseed-authority".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        let Mode::Menu(m) = &s.mode else {
            panic!("no menu")
        };
        assert!(m
            .choices
            .iter()
            .any(|(k, l)| k == "acctWORK" && l.contains("work")));
        assert!(
            !m.choices.iter().any(|(k, _)| k == "*"),
            "only system users take any account"
        );
        send(&mut s, &keys(" \n"));
        assert_eq!(
            s.draft.get("preseed-authority"),
            Some(&HVal::L(vec!["acctWORK".into()]))
        );
        // none chosen: the header goes, the brand alone
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys(" \n"));
        assert!(s.draft.get("preseed-authority").is_none());
    }

    #[test]
    fn records_round_trip() {
        let d = Draft::parse(MODEL.as_bytes()).unwrap();
        let again = Draft::parse(d.json().unwrap().as_bytes()).unwrap();
        assert_eq!(d, again);
        assert_eq!(d.snaps.len(), 4);
        assert_eq!(d.scalar("base"), Some("core26"));
    }

    #[test]
    fn whole_draft_at_once() {
        let mut s = sheet(MODEL);
        let out = screen(&mut s, 80, 40);
        assert!(out.contains("idiot assertion new"), "{out}");
        assert!(out.contains("model") && out.contains("(required)"), "{out}");
        assert!(out.contains("core26") && out.contains("signed"), "{out}");
        assert!(
            out.contains("pc-kernel") && out.contains("26/stable"),
            "{out}"
        );
        assert!(
            out.contains("✗ 1 error"),
            "the count in the top line: {out}"
        );
        let model_row = out
            .lines()
            .find(|l| l.contains("model ") && l.contains("(required)"))
            .unwrap();
        assert!(model_row.contains('✗'), "{model_row}");
    }

    #[test]
    fn live_problem_marks() {
        let ss = MODEL.replace(
            r#""grade": "signed","#,
            r#""grade": "signed", "storage-safety": "prefer-encrypted","#,
        );
        let mut s = sheet(&ss);
        select(&mut s, Row::Header("model".into()));
        send(&mut s, &keys("\nkiosk\n"));
        assert_eq!(s.draft.scalar("model"), Some("kiosk"));
        assert_eq!(s.blocking(), 0, "{:?}", s.problems);
        select(&mut s, Row::Header("grade".into()));
        send(&mut s, &keys("\nsecured\n"));
        assert_eq!(s.draft.scalar("grade"), Some("secured"));
        let i = s
            .rows
            .iter()
            .position(|r| *r == Row::Header("storage-safety".into()))
            .unwrap();
        assert!(
            s.row_problems(i).iter().any(|p| p.error),
            "{:?}",
            s.problems
        );
        s.state.select(Some(i));
        let out = screen(&mut s, 80, 24);
        let row = out.lines().find(|l| l.contains("storage-safety ")).unwrap();
        assert!(row.contains('✗'), "marked straight away: {row}");
        assert!(out.contains("encrypted"), "the problem in full: {out}");
        assert!(out.contains("✗ 1 error"), "{out}");
    }

    #[test]
    fn only_released_channels() {
        let arm = MODEL.replace("\"amd64\"", "\"arm64\"");
        let mut s = sheet(&arm);
        s.channels_cmd = Some(
            r#"f() { [ "$1 $2 $3" = "--arch arm64 pc" ] || exit 1; printf 'latest/stable\tarm64\t10\t1.0\t-\n26/edge\tarm64\t12\t2.0\t-\n'; }; f"#.into(),
        );
        // Enter on the snap shows its keys; Enter on its channel picks
        select(&mut s, Row::Snap("pc".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        select(&mut s, Row::Field("snaps.pc.default-channel".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        wait_load(&mut s);
        let Mode::Menu(m) = &s.mode else {
            panic!("a menu");
        };
        let keys_: Vec<&str> = m.choices.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(keys_, ["latest/stable", "26/edge"], "{:?}", m.note);
        send(&mut s, &[key(KeyCode::Down), key(KeyCode::Enter)]);
        assert_eq!(
            s.draft.snap("pc").unwrap().get("default-channel"),
            Some("26/edge")
        );
        assert!(
            s.result().contains("snap\tpc\t26/edge\tchanged"),
            "{}",
            s.result()
        );
        assert!(s.cache.contains_key("channels pc arm64"));
    }

    #[test]
    fn adding_a_snap() {
        let mut s = sheet(MODEL);
        s.snaps_cmd = Some("printf 'my-app\\t1\\nother\\t2\\n'".into());
        s.channels_cmd = Some("printf 'latest/stable\\tamd64\\t3\\t1\\t-\\n'".into());
        select(&mut s, Row::SnapsHead);
        send(&mut s, &keys("a"));
        wait_load(&mut s);
        send(&mut s, &keys("my-a\n"));
        wait_load(&mut s);
        send(&mut s, &[key(KeyCode::Enter)]);
        assert!(s.draft.snap("my-app").is_some());
        assert!(
            s.result().contains("snap\tmy-app\tlatest/stable\tnew"),
            "{}",
            s.result()
        );
        // a typed name the store doesn't list
        send(&mut s, &keys("anew-one\n"));
        wait_load(&mut s);
        send(&mut s, &[key(KeyCode::Esc)]);
        assert!(s.draft.snap("new-one").is_some());
        select(&mut s, Row::Snap("new-one".into()));
        send(&mut s, &keys("d"));
        assert!(s.draft.snap("new-one").is_none());
    }

    #[test]
    fn writing_refused_with_errors() {
        let bad = MODEL.replace(r#""brand-id": "abc","#, "");
        let mut s = sheet(&bad);
        assert_eq!(s.blocking(), 2, "{:?}", s.problems);
        assert_eq!(send(&mut s, &keys("w")), None);
        assert!(s.out.is_none());
        let out = screen(&mut s, 80, 24);
        assert!(out.contains("2 errors remain"), "{out}");
    }

    #[test]
    fn writes_the_draft() {
        let mut s = sheet(MODEL);
        select(&mut s, Row::Header("model".into()));
        send(&mut s, &keys("\nkiosk\n"));
        assert_eq!(send(&mut s, &keys("w")), Some(0));
        let out = s.out.clone().unwrap();
        assert!(out.contains("\"model\": \"kiosk\""), "{out}");
        assert_eq!(s.result(), "");
    }

    #[test]
    fn cancelled() {
        let mut s = sheet(MODEL);
        assert_eq!(
            send(&mut s, &keys("\x1b")),
            Some(1),
            "unchanged: no question"
        );
        let mut s = sheet(MODEL);
        select(&mut s, Row::Header("model".into()));
        send(&mut s, &keys("\nkiosk\n"));
        assert_eq!(send(&mut s, &keys("\x1b")), None);
        assert!(screen(&mut s, 80, 24).contains("discard them"));
        assert_eq!(send(&mut s, &keys("n")), None);
        assert_eq!(send(&mut s, &keys("\x1by")), Some(1));
    }

    #[test]
    fn through_the_editor() {
        let mut s = sheet(MODEL);
        let dir = std::env::temp_dir().join(format!("idiot-sheet-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        s.work = dir.clone();
        s.editor =
            r#"sed -i 's/"type": "model",/"type": "model", "display-name": "Kiosk",/'"#.into();
        assert_eq!(send(&mut s, &keys("e")), None);
        s.suspended();
        assert_eq!(
            s.draft.scalar("display-name"),
            Some("Kiosk"),
            "{:?}",
            s.message
        );
        assert!(!dir.join("sheet-edit.json").exists(), "the copy is removed");
        // a copy that doesn't parse keeps the draft
        s.editor = "printf '{' >".into();
        s.suspended();
        assert_eq!(s.draft.scalar("display-name"), Some("Kiosk"));
        assert!(s
            .message
            .as_ref()
            .is_some_and(|(m, _)| m.contains("kept as it was")));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn suspend_for_the_editor() {
        let mut s = sheet(MODEL);
        assert_eq!(
            crate::ui::dispatch(&mut s, key(KeyCode::Char('e'))),
            Flow::Suspend
        );
    }

    const USER: &str = r#"{
  "type": "system-user",
  "authority-id": "abc",
  "brand-id": "abc",
  "email": "a@example.com",
  "username": "dev",
  "series": ["16"],
  "since": "2026-12-01T10:00:00Z",
  "until": "2027-12-01T10:00:00Z"
}"#;

    /// A system-user sheet whose since is 2026-12-03T09:00:00Z, until
    /// a day later and kept to that length (as a new draft's).
    fn user_sheet() -> Sheet {
        let j = USER
            .replace("2026-12-01T10:00:00Z", "2026-12-03T09:00:00Z")
            .replace("2027-12-01T10:00:00Z", "2026-12-04T09:00:00Z");
        let mut s = sheet(&j);
        s.until_len = Some(86400);
        s.refresh();
        s
    }

    #[test]
    fn the_format_follows_the_headers() {
        let mut s = user_sheet();
        assert!(s.draft.get("format").is_none());
        s.draft.set("serials", Some(HVal::L(vec!["0001".into()])));
        s.refresh();
        assert_eq!(s.draft.scalar("format"), Some("1"));
        assert!(
            !s.problems.iter().any(|p| p.at == "format"),
            "{:?}",
            s.problems.iter().map(|p| &p.msg).collect::<Vec<_>>()
        );
        let out = screen(&mut s, 100, 40);
        let row = out.lines().find(|l| l.contains("format ")).unwrap_or("");
        assert!(row.contains('1') && row.contains("for serials"), "{out}");
        s.draft.set_str("user-presence", "until-expiration");
        s.refresh();
        assert_eq!(s.draft.scalar("format"), Some("2"));
        // a new draft's format goes when what needed it goes
        s.draft
            .headers
            .retain(|(k, _)| k != "user-presence" && k != "serials");
        s.refresh();
        assert!(s.draft.get("format").is_none());
        // an edit keeps the format the assertion had
        s.edit = true;
        s.draft.set_str("format", "2");
        s.refresh();
        assert_eq!(s.draft.scalar("format"), Some("2"));
        // a given one is the user's
        let mut g = user_sheet();
        g.given.insert("format".into());
        g.draft.set("serials", Some(HVal::L(vec!["0001".into()])));
        g.refresh();
        assert!(g.draft.get("format").is_none());
        assert!(g.problems.iter().any(|p| p.at == "format"));
    }

    #[test]
    fn a_readable_until() {
        let mut s = user_sheet();
        select(&mut s, Row::Header("until".into()));
        let out = screen(&mut s, 100, 30);
        let row = out.lines().find(|l| l.contains("until   ")).unwrap_or("");
        assert!(row.contains("Fri 4 Dec 2026, 09:00 UTC"), "{out}");
        let (_, text) = s.detail(40);
        let said: String = text.lines.iter().map(|l| l.to_string()).collect();
        assert!(said.contains("2026-12-04T09:00:00Z"), "{said}");
        assert!(s
            .output()
            .unwrap()
            .contains(r#""until": "2026-12-04T09:00:00Z""#));
    }

    #[test]
    fn seconds_only_when_set() {
        let j = MODEL.replace("2026-12-01T10:00:00Z", "2026-12-03T17:30:22Z");
        let mut s = sheet(&j);
        let out = screen(&mut s, 160, 30);
        assert!(out.contains("Thu 3 Dec 2026, 17:30:22 UTC"), "{out}");
    }

    #[test]
    fn picking_a_length() {
        let mut s = user_sheet();
        select(&mut s, Row::Header("until".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        let out = screen(&mut s, 100, 30);
        assert!(out.contains("1 year (the most without models)"), "{out}");
        // 1 day is highlighted: down once is 1 week
        send(&mut s, &[key(KeyCode::Up), key(KeyCode::Enter)]);
        assert_eq!(s.draft.scalar("until"), Some("2026-12-03T17:00:00Z"));
        let out = screen(&mut s, 100, 30);
        let row = out.lines().find(|l| l.contains("until   ")).unwrap_or("");
        // and at 80 columns the time still fits beside its length
        let small = screen(&mut s, 80, 24);
        let r80 = small.lines().find(|l| l.contains("until   ")).unwrap_or("");
        assert!(
            r80.contains("3 Dec 2026") && r80.contains("17:00 UTC") && r80.contains("+8 hours"),
            "{small}"
        );
        assert!(
            row.contains("3 Dec 2026") && row.contains("17:00 UTC") && row.contains("+8 hours"),
            "{out}"
        );
    }

    #[test]
    fn a_length_follows_since_and_a_date_stays() {
        // dates that are never today: a since of today is set from the
        // clock, not midnight
        let mut s = user_sheet();
        select(&mut s, Row::Header("since".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("2031-03-05\n"));
        assert_eq!(s.draft.scalar("since"), Some("2031-03-05T00:00:00Z"));
        assert_eq!(
            s.draft.scalar("until"),
            Some("2031-03-06T00:00:00Z"),
            "a length moves with since"
        );
        select(&mut s, Row::Header("until".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("2031-03-12\n"));
        assert_eq!(s.draft.scalar("until"), Some("2031-03-12T00:00:00Z"));
        select(&mut s, Row::Header("since".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("2031-03-07\n"));
        assert_eq!(
            s.draft.scalar("until"),
            Some("2031-03-12T00:00:00Z"),
            "a typed date stays"
        );
    }

    #[test]
    fn typed_lengths_and_refusals() {
        let mut s = user_sheet();
        select(&mut s, Row::Header("until".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("90m\n"));
        assert_eq!(s.draft.scalar("until"), Some("2026-12-03T10:30:00Z"));
        assert!(screen(&mut s, 100, 30).contains("+90 minutes"));
        select(&mut s, Row::Header("until".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("tomorrow\n"));
        assert_eq!(s.draft.scalar("until"), Some("2026-12-03T10:30:00Z"));
        let msg = s.message.clone().map(|(m, _)| m).unwrap_or_default();
        assert!(msg.contains("expected a length (8h, 3d, 2w)"), "{msg}");
        select(&mut s, Row::Header("since".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("2h\n"));
        assert_eq!(s.draft.scalar("since"), Some("2026-12-03T09:00:00Z"));
    }

    #[test]
    fn models_drop_the_longest_note() {
        let mut s = user_sheet();
        s.draft.set("models", Some(HVal::L(vec!["kiosk".into()])));
        s.refresh();
        select(&mut s, Row::Header("until".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        let out = screen(&mut s, 100, 30);
        assert!(
            out.contains("1 year") && !out.contains("the most without"),
            "{out}"
        );
    }

    #[test]
    fn editing_keeps_the_files_until() {
        // edit mode: no --until-for, so until is a time
        let mut s = sheet(USER);
        select(&mut s, Row::Header("since".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("2027-01-01\n"));
        assert_eq!(s.draft.scalar("until"), Some("2027-12-01T10:00:00Z"));
        // d on until makes it a time too
        let mut s = user_sheet();
        select(&mut s, Row::Header("until".into()));
        send(&mut s, &keys("d"));
        assert_eq!(s.until_len, None);
    }

    #[test]
    fn until_for_option() {
        let dir = std::env::temp_dir().join(format!("idiot-until-for-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("d.json");
        std::fs::write(&f, USER).unwrap();
        let a = |extra: &[&str]| -> Vec<String> {
            let mut v = vec![
                f.display().to_string(),
                "--type".into(),
                "system-user".into(),
                "--result".into(),
                dir.join("r").display().to_string(),
            ];
            v.extend(extra.iter().map(|s| s.to_string()));
            v
        };
        // a bad length is a usage error, before any terminal is needed
        assert_eq!(run(&a(&["--until-for", "soon"])), 2);
        assert_eq!(run(&a(&["--until-for", "0h"])), 2);
        let _ = std::fs::remove_file(&f);
        let _ = std::fs::remove_dir(&dir);
    }

    #[test]
    fn s_writes_and_signs() {
        let mut s = user_sheet();
        assert_eq!(send(&mut s, &keys("s")), Some(0));
        assert_eq!(s.result(), "password=none\nsign=1\n");
        // with an error: refused, and nothing to sign
        let mut s = user_sheet();
        s.draft.set("email", None);
        s.refresh();
        assert_eq!(send(&mut s, &keys("s")), None);
        assert!(!s.sign);
        assert!(!s.result().contains("sign="));
        // w alone doesn't sign
        let mut s = user_sheet();
        assert_eq!(send(&mut s, &keys("w")), Some(0));
        assert!(!s.result().contains("sign="));
    }

    #[test]
    fn no_s_for_a_confdb_control() {
        assert!(help_keys("confdb-control").iter().all(|(k, _)| *k != "s"));
        assert!(help_keys("system-user").iter().any(|(k, _)| *k == "s"));
        assert!(help_keys("model").iter().any(|(k, _)| *k == "s"));
    }

    #[test]
    fn password_outside_the_sheet() {
        let mut s = sheet(USER);
        s.choices.insert(
            "ssh-keys".into(),
            vec!["id_ed25519.pub\tdev@laptop\tssh-ed25519 AAAAC3 dev@laptop".into()],
        );
        s.refresh();
        select(&mut s, Row::Header("ssh-keys".into()));
        send(&mut s, &keys("\n \n"));
        assert_eq!(
            s.draft.get("ssh-keys"),
            Some(&HVal::L(vec!["ssh-ed25519 AAAAC3 dev@laptop".into()]))
        );
        assert!(screen(&mut s, 80, 24).contains("dev@laptop"));
        select(&mut s, Row::Header("@password".into()));
        send(
            &mut s,
            &[key(KeyCode::Enter), key(KeyCode::Down), key(KeyCode::Enter)],
        );
        assert_eq!(s.password, "ask");
        assert_eq!(send(&mut s, &keys("w")), Some(0));
        assert_eq!(s.result(), "password=ask\n");
        assert!(!s.out.unwrap().contains("password"));
    }

    #[test]
    fn revision_raised_when_editing() {
        let raised = MODEL.replace(
            r#""grade": "signed","#,
            r#""grade": "signed", "model": "kiosk", "revision": "3","#,
        );
        let mut s = sheet(&raised);
        s.edit = true;
        s.choices.insert("was".into(), vec!["revision\t2".into()]);
        let out = screen(&mut s, 80, 24);
        let row = out.lines().find(|l| l.contains("revision")).unwrap();
        assert!(row.contains('3') && row.contains("file: 2"), "{row}");
        assert!(out.contains("idiot assertion edit"));
        select(&mut s, Row::Header("revision".into()));
        send(&mut s, &keys("\n2\n"));
        assert_eq!(s.draft.scalar("revision"), Some("2"), "can be set back");
    }

    /// What `idiot auth list --tsv --fetch` gives: two saved logins, an
    /// expired one, the first in use, one the store refused, and another
    /// login for work's account only known from a stale cache.
    const LOGINS: &str = "work\tworkAcct00000000000000000000000\t\t4102444800\t
acme\tacmeAcct00000000000000000000000\tacmeStoreId\t4102444800\t
old\toldAcct000000000000000000000000\t*\t1000000000\t
unknown\t\t\t\trejected
admin\tworkAcct00000000000000000000000\tacmeStoreId\t4102444800\tstale
";

    fn account_sheet() -> Sheet {
        let mut s = sheet(MODEL);
        s.accounts_cmd = Some(format!(
            "printf '{}'",
            LOGINS.replace('\t', "\\t").replace('\n', "\\n")
        ));
        s.choices.insert("cred".into(), vec!["work".into()]);
        s.draft
            .set_str("brand-id", "workAcct00000000000000000000000");
        s.draft
            .set_str("authority-id", "workAcct00000000000000000000000");
        s.refresh();
        s
    }

    #[test]
    fn whose_account() {
        let mut s = sheet(MODEL);
        s.choices.insert(
            "names".into(),
            vec![
                "abc\tlauren-brock\twork".into(),
                "abc\tlauren-brock\tadmin".into(),
                "other\tsomeone\tci".into(),
            ],
        );
        s.refresh();
        let out = screen(&mut s, 120, 30);
        let row = out
            .lines()
            .find(|l| l.contains("brand-id    "))
            .unwrap_or("");
        assert!(row.contains("lauren-brock (work, admin)"), "{out}");
        s.draft.set_str("brand-id", "zzz999");
        s.refresh();
        let out = screen(&mut s, 120, 30);
        let row = out
            .lines()
            .find(|l| l.contains("brand-id    "))
            .unwrap_or("");
        assert!(row.contains("not a saved login"), "{out}");
    }

    #[test]
    fn usernames_in_the_account_menu() {
        let mut s = sheet(MODEL);
        s.accounts_cmd = Some("printf 'work\\tabc\\t\\t4102444800\\t\\tlauren-brock\\n'".into());
        select(&mut s, Row::Header("brand-id".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        wait_load(&mut s);
        let out = screen(&mut s, 100, 30);
        let line = out
            .lines()
            .find(|l| l.contains("work ") && l.contains("abc"))
            .unwrap_or("");
        assert!(line.contains("lauren-brock"), "{out}");
        send(&mut s, &[key(KeyCode::Esc)]);
        // the list's names reach the row's note too
        let out = screen(&mut s, 120, 30);
        let row = out
            .lines()
            .find(|l| l.contains("brand-id    "))
            .unwrap_or("");
        assert!(row.contains("lauren-brock (work)"), "{out}");
    }

    #[test]
    fn brand_from_a_saved_login() {
        let mut s = account_sheet();
        select(&mut s, Row::Header("brand-id".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        wait_load(&mut s);
        let out = screen(&mut s, 100, 30);
        assert!(out.contains("acmeAcct"), "{out}");
        assert!(out.contains("expired"), "{out}");
        assert!(
            out.contains("account unknown (rejected)"),
            "a login with no account is listed, with why: {out}"
        );
        let admin = out
            .lines()
            .find(|l| l.contains("admin ") && l.contains("workAcct"))
            .unwrap_or("");
        assert!(
            admin.contains("workAcct") && admin.contains("not checked"),
            "a second login for one account, stale: {out}"
        );
        send(&mut s, &keys("acme"));
        send(&mut s, &[key(KeyCode::Down), key(KeyCode::Enter)]);
        assert_eq!(
            s.draft.scalar("brand-id"),
            Some("acmeAcct00000000000000000000000")
        );
        assert_eq!(
            s.draft.scalar("authority-id"),
            Some("acmeAcct00000000000000000000000"),
            "authority-id follows"
        );
        assert!(s.result().contains("cred=acme\n"), "{}", s.result());
        let msg = s.message.clone().map(|(m, _)| m).unwrap_or_default();
        assert!(msg.contains("'acme'"), "{msg}");
        // back to the one in use: no switch
        select(&mut s, Row::Header("brand-id".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("work"));
        send(&mut s, &[key(KeyCode::Down), key(KeyCode::Enter)]);
        assert!(!s.result().contains("cred="), "{}", s.result());
    }

    #[test]
    fn a_typed_account_and_an_expired_login() {
        let mut s = account_sheet();
        select(&mut s, Row::Header("brand-id".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        wait_load(&mut s);
        send(&mut s, &keys("typedBrand123\n"));
        assert_eq!(s.draft.scalar("brand-id"), Some("typedBrand123"));
        assert!(!s.result().contains("cred="), "a typed ID switches nothing");
        select(&mut s, Row::Header("brand-id".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("oldAcct"));
        send(&mut s, &[key(KeyCode::Down), key(KeyCode::Enter)]);
        assert_eq!(
            s.draft.scalar("brand-id"),
            Some("typedBrand123"),
            "an expired login isn't chosen"
        );
        let msg = s.message.clone().map(|(m, _)| m).unwrap_or_default();
        assert!(msg.contains("'old' has expired"), "{msg}");
    }

    #[test]
    fn an_unknown_account_cant_be_chosen() {
        let mut s = account_sheet();
        select(&mut s, Row::Header("brand-id".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        wait_load(&mut s);
        send(&mut s, &keys("unknown"));
        send(&mut s, &[key(KeyCode::Down), key(KeyCode::Enter)]);
        assert_eq!(
            s.draft.scalar("brand-id"),
            Some("workAcct00000000000000000000000"),
            "unchanged"
        );
        let msg = s.message.clone().map(|(m, _)| m).unwrap_or_default();
        assert!(msg.contains("idiot auth add unknown"), "{msg}");
        // the stale login for the same account is choosable, and switches
        select(&mut s, Row::Header("brand-id".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("admin"));
        send(&mut s, &[key(KeyCode::Down), key(KeyCode::Enter)]);
        assert!(s.result().contains("cred=admin\n"), "{}", s.result());
    }
    #[test]
    fn authority_shown_as_linked() {
        let mut s = sheet(MODEL);
        let out = screen(&mut s, 120, 30);
        let row = out
            .lines()
            .find(|l| l.contains("authority-id  "))
            .unwrap_or("");
        assert!(row.contains("same as brand-id"), "{out}");
        select(&mut s, Row::Header("authority-id".into()));
        let (_, text) = s.detail(40);
        let said: String = text.lines.iter().map(|l| l.to_string()).collect();
        assert!(said.contains("abc"), "the pane gives the ID: {said}");
        assert!(s.output().unwrap().contains(r#""authority-id": "abc""#));
    }

    #[test]
    fn a_choice_that_changes_nothing_checks_again() {
        let mut s = account_sheet();
        // a stale problem, as a path that skipped the re-check left it
        s.problems.push(Problem {
            error: true,
            at: "authority-id".into(),
            msg: "stale".into(),
        });
        select(&mut s, Row::Header("brand-id".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        wait_load(&mut s);
        // an expired login: refused, nothing changes
        send(&mut s, &keys("old"));
        send(&mut s, &[key(KeyCode::Down), key(KeyCode::Enter)]);
        assert!(
            !s.problems.iter().any(|p| p.msg == "stale"),
            "checked again after the choice"
        );
    }

    #[test]
    fn authority_with_no_account_to_start_from() {
        let mut s = sheet(MODEL);
        s.draft.set("brand-id", None);
        s.draft.set_str("authority-id", "");
        s.link_authority();
        assert!(s.auth_linked);
        assert!(s.draft.get("authority-id").is_none(), "never empty");
        assert!(!s.problems.iter().any(|p| p.at == "authority-id"));
        s.commit_edit("brand-id", "abcDEF123");
        s.refresh();
        assert_eq!(s.draft.scalar("authority-id"), Some("abcDEF123"));
        assert!(
            !s.problems.iter().any(|p| p.at == "authority-id"),
            "{:?}",
            s.problems.iter().map(|p| &p.msg).collect::<Vec<_>>()
        );
    }

    #[test]
    fn no_menu_for_the_authority() {
        let mut s = account_sheet();
        s.link_authority();
        select(&mut s, Row::Header("authority-id".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        assert!(matches!(s.mode, Mode::Browse), "no menu, no edit");
        let out = screen(&mut s, 120, 30);
        assert!(out.contains("authority-id follows brand-id"), "{out}");
        assert!(out.contains("--set authority-id=<id>"), "{out}");
    }

    #[test]
    fn unlinking_and_linking_again() {
        let mut s = account_sheet();
        s.given.insert("authority-id".into());
        s.draft.set_str("authority-id", "canonical");
        s.link_authority();
        assert!(!s.auth_linked);
        s.commit_edit("brand-id", "acme");
        assert_eq!(s.draft.scalar("authority-id"), Some("canonical"));
        select(&mut s, Row::Header("authority-id".into()));
        send(&mut s, &[key(KeyCode::Char('d'))]);
        assert!(s.auth_linked);
        let out = screen(&mut s, 120, 30);
        let row = out
            .lines()
            .find(|l| l.contains("authority-id  "))
            .unwrap_or("");
        assert!(row.contains("same as brand-id"), "{out}");
        s.commit_edit("brand-id", "xyzACME99");
        assert_eq!(s.draft.scalar("authority-id"), Some("xyzACME99"));
        assert!(!s.problems.iter().any(|p| p.at == "authority-id"));
    }

    #[test]
    fn another_authority_from_the_editor_stays() {
        let mut s = sheet(MODEL);
        s.draft.set_str("authority-id", "canonical");
        s.link_authority(); // as after e
        assert!(!s.auth_linked);
        s.commit_edit("brand-id", "other");
        assert_eq!(s.draft.scalar("authority-id"), Some("canonical"));
    }

    #[test]
    fn given_authority_not_linked() {
        let mut s = sheet(MODEL);
        s.given.insert("authority-id".into());
        s.link_authority();
        let out = screen(&mut s, 120, 30);
        let row = out
            .lines()
            .find(|l| l.contains("authority-id  "))
            .unwrap_or("");
        assert!(row.contains("abc") && row.contains("given"), "{out}");
        s.draft.set_str("brand-id", "other");
        s.account_changed("brand-id", Some("abc"));
        assert_eq!(s.draft.scalar("authority-id"), Some("abc"));
    }

    #[test]
    fn authority_follows_when_editing() {
        let mut s = Sheet::new(
            Draft::parse(MODEL.as_bytes()).unwrap(),
            Theme { color: true },
            true,
            "amd64",
        );
        s.kept.insert("authority-id".into());
        s.kept.insert("brand-id".into());
        s.link_authority();
        s.commit_edit("brand-id", "xyzACME99");
        assert_eq!(s.draft.scalar("authority-id"), Some("xyzACME99"));
    }

    #[test]
    fn authority_given_stays() {
        let mut s = account_sheet();
        s.given.insert("authority-id".into());
        s.draft.set_str("authority-id", "canonical");
        s.link_authority(); // as run() does after --given
        select(&mut s, Row::Header("brand-id".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        wait_load(&mut s);
        send(&mut s, &keys("acme"));
        send(&mut s, &[key(KeyCode::Down), key(KeyCode::Enter)]);
        assert_eq!(s.draft.scalar("authority-id"), Some("canonical"));
    }

    #[test]
    fn pending_model_snaps_are_looked_up_when_writing() {
        // the proposals as the shell leaves them before the store answers:
        // no id, the role as the type, one of them optional
        let proposed = r#"{"type": "model", "authority-id": "abc", "series": "16", "brand-id": "abc",
            "model": "kiosk", "architecture": "amd64", "base": "core26", "grade": "signed",
            "timestamp": "2026-12-01T10:00:00Z",
            "snaps": [{"name": "snapd", "type": "snapd", "default-channel": "latest/stable"},
                      {"name": "core26", "type": "base", "default-channel": "latest/stable"},
                      {"name": "pc", "type": "gadget", "default-channel": "26/stable"},
                      {"name": "pc-kernel", "type": "kernel", "default-channel": "26/stable"},
                      {"name": "console-conf", "default-channel": "26/stable", "presence": "optional"}]}"#;
        let mut s = sheet(proposed);
        for n in ["snapd", "core26", "pc", "pc-kernel", "console-conf"] {
            s.pending.insert(n.into(), String::new());
        }
        s.refresh();
        assert_eq!(s.blocking(), 0, "the lookups may settle: {:?}", s.problems);
        // a proposed snap's type is shown, its ID is the store's to give
        let out = screen(&mut s, 160, 30);
        assert!(out.contains("gadget · ID filled on write"), "{out}");
        let out = screen(&mut s, 100, 30);
        assert!(
            out.contains("gadget · ID on write") || out.contains("gadget"),
            "{out}"
        );
        let r = s.result();
        assert!(r.contains("snap\tpc\t26/stable\tnew\n"), "{r}");
        assert!(r.contains("snap\tconsole-conf\t26/stable\tnew\n"), "{r}");
        assert_eq!(r.lines().count(), 5, "{r}");
    }

    #[test]
    fn escape_quits_with_only_the_proposals_pending() {
        // a new model's proposals waiting for the store aren't the user's
        // changes: Escape quits without asking
        let proposed = r#"{"type": "model", "authority-id": "abc", "series": "16", "brand-id": "abc",
            "architecture": "amd64", "base": "core26", "grade": "signed",
            "timestamp": "2026-12-01T10:00:00Z",
            "snaps": [{"name": "pc", "type": "gadget", "default-channel": "26/stable"}]}"#;
        let mut s = sheet(proposed);
        s.pending.insert("pc".into(), String::new());
        s.keep_pending();
        s.refresh();
        assert_eq!(send(&mut s, &[key(KeyCode::Esc)]), Some(1));
    }

    #[test]
    fn p_changes_a_model_snap_presence() {
        let with_cc = MODEL.replace(
            r#"  ]"#,
            r#"  ,{"name": "console-conf", "type": "app", "default-channel": "26/stable", "id": "ASctKBEHzVt3f1pbZLoekCvcigRjtuqw", "presence": "optional"}]"#,
        );
        let mut s = sheet(&with_cc);
        select(&mut s, Row::Snap("console-conf".into()));
        send(&mut s, &keys("p"));
        let cc = |s: &Sheet| {
            s.draft
                .snap("console-conf")
                .and_then(|c| c.get("presence"))
                .map(str::to_string)
        };
        assert_eq!(cc(&s).as_deref(), Some("required"));
        send(&mut s, &keys("p"));
        assert_eq!(cc(&s).as_deref(), Some("optional"));
        // an essential snap: nothing changes, and the sheet says why
        select(&mut s, Row::Snap("pc".into()));
        send(&mut s, &keys("p"));
        assert_eq!(s.draft.snap("pc").unwrap().get("presence"), None);
        let msg = s.message.clone().map(|(m, _)| m).unwrap_or_default();
        assert!(msg.contains("pc is an essential snap"), "{msg}");
        select(&mut s, Row::Snap("core26".into()));
        send(&mut s, &keys("p"));
        assert_eq!(s.draft.snap("core26").unwrap().get("presence"), None);
    }

    /// The shell's essentials table for amd64 (as_sheet_essentials).
    const ESSENTIALS: &str = "core\tcore26\tsnapd\tsnapd\tlatest/stable
core\tcore26\tbase\tcore26\tlatest/stable
core\tcore26\tgadget\tpc\t26/stable
core\tcore26\tkernel\tpc-kernel\t26/stable
core\tcore26\textra\tconsole-conf\t26/stable
core\tcore24\tsnapd\tsnapd\tlatest/stable
core\tcore24\tbase\tcore24\tlatest/stable
core\tcore24\tgadget\tpc\t24/stable
core\tcore24\tkernel\tpc-kernel\t24/stable
core\tcore24\textra\tconsole-conf\t24/stable
core\tcore22\tsnapd\tsnapd\tlatest/stable
core\tcore22\tbase\tcore22\tlatest/stable
core\tcore22\tgadget\tpc\t22/stable
core\tcore22\tkernel\tpc-kernel\t22/stable
core\tcore18\tgadget\tpc\t18/stable
core\tcore18\tkernel\tpc-kernel\t18/stable
core\tcore16\tgadget\tpc\tlatest/stable
core\tcore16\tkernel\tpc-kernel\tlatest/stable";

    /// A new core26 model with console-conf and hello, and the table.
    fn based() -> Sheet {
        let mut s = sheet(MODEL);
        s.draft.snaps.push(Snap {
            name: "console-conf".into(),
            fields: vec![
                ("default-channel".into(), "26/stable".into()),
                ("presence".into(), "optional".into()),
            ],
            raw: Vec::new(),
        });
        s.draft.snaps.push(Snap {
            name: "hello".into(),
            fields: vec![
                ("id".into(), "buPKUD3TKqCOgLEjjHx5kSiCpIs5cMuQ".into()),
                ("type".into(), "app".into()),
                ("default-channel".into(), "latest/stable".into()),
                ("presence".into(), "required".into()),
            ],
            raw: Vec::new(),
        });
        s.choices.insert(
            "essentials".into(),
            ESSENTIALS.lines().map(str::to_string).collect(),
        );
        s.refresh();
        s
    }

    fn channels(s: &Sheet) -> Vec<String> {
        s.draft
            .snaps
            .iter()
            .map(|n| format!("{} {}", n.name, n.get("default-channel").unwrap_or("")))
            .collect()
    }

    #[test]
    fn base_from_a_menu() {
        let mut s = based();
        select(&mut s, Row::Header("base".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        let Mode::Menu(m) = &s.mode else {
            panic!("no menu")
        };
        let ks: Vec<&str> = m.choices.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(ks, BASES, "{ks:?}");
        assert!(m.typed, "another base can be typed");
        // a base that isn't Canonical's: listed as a snap of type base
        let mut o = based();
        o.pick_base("core22-desktop");
        assert_eq!(o.base(), "core22-desktop");
        let b = o.draft.snap("core22-desktop").expect("the base's snap");
        assert_eq!(b.get("type"), Some("base"));
        assert!(o.pending.contains_key("core22-desktop"));
        assert!(o.draft.snap("snapd").is_some());
        // a classic model: core20 and later
        let mut c = based();
        c.draft.set_str("classic", "true");
        assert!(!c.bases().iter().any(|b| old_base(b)), "{:?}", c.bases());
    }

    #[test]
    fn a_new_base_reproposes_the_essentials() {
        let mut s = based();
        select(&mut s, Row::Header("base".into()));
        send(
            &mut s,
            &[key(KeyCode::Enter), key(KeyCode::Down), key(KeyCode::Enter)],
        );
        assert_eq!(s.draft.scalar("base"), Some("core24"));
        let ch = channels(&s);
        for want in [
            "snapd latest/stable",
            "core24 latest/stable",
            "pc 24/stable",
            "pc-kernel 24/stable",
            "console-conf 24/stable",
            "hello latest/stable",
        ] {
            assert!(ch.iter().any(|c| c == want), "{want}: {ch:?}");
        }
        assert!(!ch.iter().any(|c| c.starts_with("core26")), "{ch:?}");
        assert_eq!(
            s.pending.get("pc-kernel").map(String::as_str),
            Some("24/stable")
        );
        assert!(!s.pending.contains_key("snapd"), "snapd stays as it was");
        assert!(!s.pending.contains_key("hello"));
    }

    #[test]
    fn a_snap_the_user_chose_is_kept() {
        let mut s = based();
        s.draft
            .snap_mut("pc-kernel")
            .unwrap()
            .set("default-channel", "26/edge");
        s.pick_base("core24");
        s.refresh();
        assert_eq!(
            s.draft
                .snap("pc-kernel")
                .and_then(|n| n.get("default-channel")),
            Some("26/edge")
        );
        assert!(
            s.store
                .iter()
                .any(|p| !p.error && p.at == "snaps[pc-kernel]" && p.msg.contains("24")),
            "{:?}",
            s.store
        );
    }

    #[test]
    fn to_the_old_format_and_back() {
        let mut s = based();
        let was = channels(&s);
        s.pick_base("core18");
        s.refresh();
        assert!(s.draft.snaps.is_empty(), "{:?}", channels(&s));
        assert_eq!(s.draft.scalar("gadget"), Some("pc=18"));
        assert_eq!(s.draft.scalar("kernel"), Some("pc-kernel=18"));
        assert_eq!(
            s.draft.get("required-snaps"),
            Some(&HVal::L(vec!["hello".into()]))
        );
        assert!(s.draft.get("grade").is_none());
        assert!(!s.rows.contains(&Row::SnapsHead));
        assert!(s.rows.contains(&Row::Header("gadget".into())));
        assert!(!s.rows.contains(&Row::Header("grade".into())));
        let j = s.output().unwrap();
        assert!(!j.contains("\"snaps\"") && j.contains("\"pc=18\""), "{j}");

        s.pick_base("core16");
        s.refresh();
        assert!(s.draft.get("base").is_none());
        assert_eq!(s.draft.scalar("gadget"), Some("pc"));
        assert_eq!(s.base(), "core16");
        assert_eq!(s.shown("base").as_deref(), Some("core16 (no base header)"));

        s.pick_base("core26");
        s.refresh();
        let mut now = channels(&s);
        let mut want = was.clone();
        now.sort();
        want.sort();
        assert_eq!(
            now, want,
            "core26 → core18 → core16 → core26 comes back as it was"
        );
        assert_eq!(s.draft.scalar("grade"), Some("signed"));
        assert!(s.draft.get("gadget").is_none() && s.draft.get("required-snaps").is_none());
        assert_eq!(
            s.draft.snap("hello").and_then(|n| n.get("id")),
            Some("buPKUD3TKqCOgLEjjHx5kSiCpIs5cMuQ"),
            "hello's fields come back"
        );
        assert!(s.rows.contains(&Row::SnapsHead));
    }

    #[test]
    fn no_classic_on_an_old_base() {
        let mut s = based();
        s.pick_base("core18");
        s.refresh();
        select(&mut s, Row::Header("@kind".into()));
        send(
            &mut s,
            &[key(KeyCode::Enter), key(KeyCode::Down), key(KeyCode::Enter)],
        );
        assert!(s.draft.scalar("classic").is_none());
        assert!(
            s.message
                .as_ref()
                .is_some_and(|(m, _)| m.contains("core20")),
            "{:?}",
            s.message
        );
    }

    #[test]
    fn a_star_marks_what_is_optional() {
        let mut s = sheet(MODEL);
        let out = screen(&mut s, 100, 30);
        assert!(out.contains("* optional"), "{out}");
        assert!(out.contains("display-name *"), "{out}");
        assert!(!out.contains("model *") && !out.contains("base *"), "{out}");
        assert!(out.contains("Ubuntu Core"), "{out}");
    }

    #[test]
    fn optional_snaps_marked() {
        let j = MODEL.replace(
            r#""id": "pYVQrBcKmBa0mZ4CCN7ExT6jH8rY1hza"}"#,
            r#""id": "pYVQrBcKmBa0mZ4CCN7ExT6jH8rY1hza"}, {"name": "console-conf", "type": "app", "default-channel": "26/stable", "id": "ASctKBEHzVt3f1pbZLoekCvcigRjtuqw", "presence": "optional"}"#,
        );
        let mut s = sheet(&j);
        let out = screen(&mut s, 110, 30);
        let row = |n: &str| {
            out.lines()
                .find(|l| l.contains(&format!(" {n} ")))
                .unwrap_or("")
                .to_string()
        };
        assert!(row("console-conf").contains("console-conf *"), "{out}");
        assert!(!row("pc").contains("pc *"), "{out}");
        assert_eq!(
            row("snapd").matches("snapd").count(),
            1,
            "no type repeating the name: {out}"
        );
        assert!(!out.contains("a: add"), "{out}");
        assert!(
            !out.contains(" model ·"),
            "the title is only the legend: {out}"
        );
    }

    #[test]
    fn nothing_said_twice() {
        let mut s = sheet(MODEL);
        select(&mut s, Row::Header("brand-id".into()));
        let (_, text) = s.detail(60);
        let said: String = text.lines.iter().map(|l| l.to_string()).collect();
        assert!(!said.contains("abc"), "the row shows it: {said}");
        select(&mut s, Row::Header("timestamp".into()));
        let (_, text) = s.detail(60);
        let said: String = text.lines.iter().map(|l| l.to_string()).collect();
        // a time's row is for a person: the pane gives what is written
        assert!(
            said.contains("T10:00:00Z") && !said.to_lowercase().contains("when writing"),
            "{said}"
        );
        let out = screen(&mut s, 110, 30);
        assert_eq!(out.matches("set when writing").count(), 1, "{out}");
        // a value cut short is shown in full
        s.draft.set_str("display-name", &"x".repeat(80));
        select(&mut s, Row::Header("display-name".into()));
        let (_, text) = s.detail(60);
        let said: String = text.lines.iter().map(|l| l.to_string()).collect();
        assert!(said.contains(&"x".repeat(80)), "{said}");
        // a snap: its id, not the channel and type its row shows
        select(&mut s, Row::Snap("pc".into()));
        let (_, text) = s.detail(60);
        let said: String = text.lines.iter().map(|l| l.to_string()).collect();
        assert!(said.contains("UqFziVZDHLSyO3TqSWgNBoAdHbLI4dAH"), "{said}");
        assert!(
            !said.contains("26/stable") && !said.contains("gadget"),
            "{said}"
        );
    }

    #[test]
    fn help_for_the_type() {
        let su = help_keys("system-user");
        assert!(
            !su.iter()
                .any(|(k, d)| k.contains("snap") || d.contains("snap") || *k == "p"),
            "{su:?}"
        );
        assert!(help_keys("validation-set")
            .iter()
            .any(|(k, d)| *k == "Enter on account-id" || d.contains("invalid")));
        assert!(!help_keys("model")
            .iter()
            .any(|(_, d)| d.contains("invalid")));
    }

    #[test]
    fn p_cycles_a_validation_set_snap() {
        let vs = r#"{"type": "validation-set", "authority-id": "abc", "account-id": "abc", "series": "16",
            "name": "set", "sequence": "1", "timestamp": "2026-12-01T10:00:00Z",
            "snaps": [{"name": "hello", "id": "buPKUD3TKqCOgLEjjHx5kSiCpIs5cMuQ", "presence": "required", "revision": "29"}]}"#;
        let mut s = sheet(vs);
        select(&mut s, Row::Snap("hello".into()));
        let now = |s: &Sheet| {
            let h = s.draft.snap("hello").unwrap();
            (
                h.get("presence").map(str::to_string),
                h.get("revision").map(str::to_string),
            )
        };
        send(&mut s, &keys("p"));
        assert_eq!(now(&s), (Some("optional".into()), Some("29".into())));
        send(&mut s, &keys("p"));
        assert_eq!(
            now(&s),
            (Some("invalid".into()), None),
            "invalid drops the revision"
        );
        assert_eq!(
            s.blocking(),
            0,
            "an invalid snap with no revision checks: {:?}",
            s.problems
        );
        send(&mut s, &keys("p"));
        assert_eq!(now(&s), (Some("required".into()), None), "any revision");
        let out = screen(&mut s, 100, 30);
        assert!(out.contains("p presence"), "{out}");
    }

    #[test]
    fn next_revision_or_sequence() {
        let vs = r#"{"type": "validation-set", "authority-id": "abc", "account-id": "abc", "series": "16",
            "name": "set", "sequence": "2", "revision": "4", "timestamp": "2026-12-01T10:00:00Z",
            "snaps": [{"name": "hello", "id": "buPKUD3TKqCOgLEjjHx5kSiCpIs5cMuQ", "presence": "required", "revision": "29"}]}"#;
        let mut s = sheet(vs);
        s.edit = true;
        s.choices
            .insert("next".into(), vec!["r\t2\t4".into(), "s\t3\t".into()]);
        s.refresh();
        let out = screen(&mut s, 80, 24);
        assert!(out.contains("next revision 4 of sequence 2"), "{out}");
        select(&mut s, Row::Header("@next".into()));
        send(
            &mut s,
            &[key(KeyCode::Enter), key(KeyCode::Down), key(KeyCode::Enter)],
        );
        assert_eq!(s.draft.scalar("sequence"), Some("3"));
        assert_eq!(s.draft.scalar("revision"), None);
        assert!(screen(&mut s, 80, 24).contains("new sequence 3"));
    }

    const NEW_SET: &str = r#"{"type": "validation-set", "authority-id": "abc", "account-id": "abc", "series": "16",
        "name": "base-set", "sequence": "4", "timestamp": "2026-12-01T10:00:00Z",
        "snaps": [{"name": "hello", "id": "buPKUD3TKqCOgLEjjHx5kSiCpIs5cMuQ", "presence": "required", "revision": "29"}]}"#;

    fn new_set() -> Sheet {
        let mut s = sheet(NEW_SET);
        s.choices
            .insert("next".into(), vec!["s\t4\t".into(), "r\t3\t2".into()]);
        s.refresh();
        s
    }

    #[test]
    fn ctrl_n_and_alt_k_move_in_a_menu_that_takes_text() {
        let mut s = sheet(MODEL);
        select(&mut s, Row::Header("grade".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        let alt_k = KeyEvent::new(KeyCode::Char('k'), KeyModifiers::ALT);
        let ctrl_n = KeyEvent::new(KeyCode::Char('n'), KeyModifiers::CONTROL);
        // from wherever the menu opened: to the top, then down two
        send(&mut s, &[alt_k, alt_k, alt_k, ctrl_n, ctrl_n]);
        let Mode::Menu(m) = &s.mode else {
            panic!("the menu is still open");
        };
        assert!(m.list.filter.is_empty(), "nothing typed: {}", m.list.filter);
        send(&mut s, &[key(KeyCode::Enter)]);
        assert_eq!(s.draft.scalar("grade"), Some("secured"));
        // browsing rows: the same keys as the arrows
        select(&mut s, Row::Header("grade".into()));
        let at = s.state.selected();
        send(&mut s, &[ctrl_n]);
        assert_eq!(s.state.selected(), at.map(|i| i + 1));
    }

    #[test]
    fn series_is_not_editable_while_it_is_16() {
        let mut s = sheet(MODEL);
        select(&mut s, Row::Header("series".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        assert!(matches!(s.mode, Mode::Browse));
        assert!(screen(&mut s, 100, 30).contains("series is always 16"));
        send(&mut s, &[key(KeyCode::Char('d'))]);
        assert_eq!(s.draft.scalar("series"), Some("16"), "d leaves it");
        // one that isn't 16 (a file's): marked, and can be put right
        s.draft.set_str("series", "18");
        s.refresh();
        assert!(s.problems.iter().any(|p| p.at == "series" && p.error));
        send(&mut s, &[key(KeyCode::Enter)]);
        assert!(matches!(s.mode, Mode::Edit(..)));
    }

    #[test]
    fn revision_or_sequence_for_a_new_validation_set() {
        let mut s = new_set();
        let out = screen(&mut s, 80, 24);
        assert!(out.contains("new sequence 4"), "{out}");
        assert!(s.result().contains("next=s\n"), "{}", s.result());
        select(&mut s, Row::Header("sequence".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        assert!(matches!(s.mode, Mode::Browse), "sequence follows the row");
        select(&mut s, Row::Header("@next".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        let out = screen(&mut s, 80, 24);
        assert!(out.contains("revision 2 of sequence 3"), "{out}");
        assert!(!out.contains("next revision"), "edit's wording: {out}");
        send(&mut s, &[key(KeyCode::Down), key(KeyCode::Enter)]);
        assert_eq!(s.draft.scalar("sequence"), Some("3"));
        assert_eq!(s.draft.scalar("revision"), Some("2"));
        assert!(s.result().contains("next=r\n"), "{}", s.result());
        assert!(screen(&mut s, 80, 24).contains("revision 2 of sequence 3"));
    }

    #[test]
    fn the_name_changed_in_the_sheet() {
        let mut s = new_set();
        select(&mut s, Row::Header("@next".into()));
        send(
            &mut s,
            &[key(KeyCode::Enter), key(KeyCode::Down), key(KeyCode::Enter)],
        );
        s.commit_edit("name", "other-set");
        s.refresh();
        let out = screen(&mut s, 80, 24);
        assert!(out.contains("new revision of the latest sequence"), "{out}");
        assert!(!out.contains("of sequence 3"), "no numbers: {out}");
        assert!(out.contains("sequence         (set when writing)"), "{out}");
        assert!(s.result().contains("next=r\n"), "the choice is kept");
        select(&mut s, Row::Header("@next".into()));
        send(
            &mut s,
            &[key(KeyCode::Enter), key(KeyCode::Up), key(KeyCode::Enter)],
        );
        assert!(screen(&mut s, 80, 24).contains("new sequence"));
        assert!(s.result().contains("next=s\n"), "{}", s.result());
        assert_eq!(
            s.blocking(),
            0,
            "{:?}",
            s.problems.iter().map(|p| &p.msg).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_name_the_store_has_not_got() {
        let mut s = sheet(&NEW_SET.replace(r#""sequence": "4""#, r#""sequence": "1""#));
        s.choices.insert("next".into(), vec!["n\t1\t".into()]);
        s.refresh();
        let out = screen(&mut s, 80, 24);
        assert!(out.contains("sequence 1 (new)"), "{out}");
        select(&mut s, Row::Header("@next".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        assert!(matches!(s.mode, Mode::Browse), "no choice");
        assert!(!s.result().contains("next="), "{}", s.result());
    }

    #[test]
    fn a_store_problem_marks_the_snap() {
        let with_app = MODEL.replace(
            r#"  ]"#,
            r#"  ,{"name": "my-app", "default-channel": "latest/stable"}]"#,
        );
        let mut s = sheet(&with_app);
        select(&mut s, Row::Header("model".into()));
        send(&mut s, &keys("\nkiosk\n"));
        assert_eq!(s.blocking(), 0, "a snap to look up waits: {:?}", s.problems);
        s.store = read_problems("error\tsnaps[my-app]\tthe store doesn't show my-app — find out why: idiot store check my-app\n");
        assert_eq!(s.blocking(), 1);
        select(&mut s, Row::Snap("my-app".into()));
        let out = screen(&mut s, 80, 24);
        let row = out.lines().find(|l| l.contains("my-app")).unwrap();
        assert!(row.contains('✗'), "{row}");
        assert!(out.contains("idiot store check my-app"), "{out}");
        assert_eq!(send(&mut s, &keys("w")), None, "refused");
        send(&mut s, &keys("d"));
        assert_eq!(s.blocking(), 0);
    }

    #[test]
    fn no_colour_and_narrow() {
        let mut s = sheet(MODEL);
        s.t = Theme { color: false };
        let b = render(&mut s, 60, 16);
        assert!(
            b.content
                .iter()
                .all(|c| c.fg == ratatui::style::Color::Reset
                    && c.bg == ratatui::style::Color::Reset),
            "no colour"
        );
        let out = screen(&mut s, 120, 30);
        assert!(out.contains("pc-kernel"));
    }

    /// `cargo test show_sheet -- --ignored --nocapture` prints the sheet.
    #[test]
    #[ignore]
    fn show_sheet() {
        let mut s = sheet(MODEL);
        println!("{}", screen(&mut s, 80, 24));
        println!("{}", screen(&mut s, 120, 30));
        let mut u = sheet(USER);
        println!("{}", screen(&mut u, 80, 24));
    }

    const CONFDB: &str = r#"{"type": "confdb-schema", "authority-id": "abc", "account-id": "abc",
        "name": "network", "timestamp": "2026-11-30T10:00:00Z",
        "views": {
          "wifi-setup": {"summary": "Set up Wi-Fi", "rules": [
            {"request": "ssid", "storage": "wifi.ssid", "access": "read-write"},
            {"request": "psk", "storage": "wifi.psk", "access": "write"},
            {"request": "status", "storage": "wifi.status", "access": "read"}]},
          "wifi-state": {"rules": [{"request": "status", "storage": "wifi.status", "access": "read"}]}},
        "storage": {"schema": {"wifi": "any"}, "aliases": {"n": {"type": "int", "min": 1}}}}"#;

    #[test]
    fn confdb_views_at_a_glance() {
        let mut s = sheet(CONFDB);
        assert!(s.rows.contains(&Row::View("wifi-setup".into())));
        assert!(s.rows.contains(&Row::View("wifi-state".into())));
        assert!(s.rows.contains(&Row::Storage));
        assert!(!s.rows.contains(&Row::SnapsHead));
        assert!(!s.rows.contains(&Row::Header("views".into())));
        assert_eq!(s.blocking(), 0, "{:?}", s.problems);
        let out = screen(&mut s, 120, 30);
        let setup = out.lines().find(|l| l.contains("wifi-setup")).unwrap();
        assert!(
            setup.contains("3 rules") && setup.contains("Set up Wi-Fi"),
            "{setup}"
        );
        let state = out.lines().find(|l| l.contains("wifi-state")).unwrap();
        assert!(state.contains("1 rule"), "{state}");
        let storage = out
            .lines()
            .find(|l| l.contains("storage") && l.contains("schema"))
            .unwrap();
        assert!(storage.contains("aliases, schema"), "{storage}");
        assert!(out.contains("remove view"), "the keys line: {out}");
    }

    const HELLO: &str = r#", {"name": "hello", "type": "app", "default-channel": "latest/stable", "id": "buPKUD3TKqCOgLEjjHx5kSiCpIs5cMuQ"}
  ]"#;

    /// MODEL with an app snap, hello.
    fn with_hello() -> Sheet {
        let i = MODEL.rfind("\n  ]").unwrap();
        let j = format!("{}{HELLO}{}", &MODEL[..i], &MODEL[i + 4..]);
        let mut s = sheet(&j);
        s.draft.set_str("model", "kiosk");
        s.refresh();
        s
    }

    fn out(s: &Sheet) -> serde_json::Value {
        serde_json::from_str(&s.output().unwrap()).unwrap()
    }

    #[test]
    fn a_snap_unfolds_into_its_keys() {
        let mut s = with_hello();
        select(&mut s, Row::Snap("hello".into()));
        assert!(!s.rows.contains(&Row::Field("snaps.hello.modes".into())));
        send(&mut s, &[key(KeyCode::Right)]);
        for k in ["default-channel", "presence", "type", "id", "modes"] {
            assert!(
                s.rows.contains(&Row::Field(format!("snaps.hello.{k}"))),
                "{k}"
            );
        }
        assert!(s.rows.contains(&Row::List("snaps.hello.components".into())));
        // classic: only in a classic model
        assert!(!s.rows.contains(&Row::Field("snaps.hello.classic".into())));
        let shown = screen(&mut s, 100, 60);
        assert!(
            shown.contains("▾ hello") && shown.contains("▸ pc"),
            "{shown}"
        );
        // its modes, typed
        select(&mut s, Row::Field("snaps.hello.modes".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("run, recover\n"));
        assert_eq!(
            out(&s)["snaps"][4]["modes"],
            serde_json::json!(["run", "recover"])
        );
        // id and type are shown and can be changed
        select(&mut s, Row::Field("snaps.hello.type".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        assert!(matches!(&s.mode, Mode::Menu(m) if m.choices.len() == 6));
        send(&mut s, &[key(KeyCode::Esc)]);
        // ← from a key folds the snap and goes back to it
        send(&mut s, &[key(KeyCode::Left)]);
        assert_eq!(s.selected_row(), Some(Row::Snap("hello".into())));
        assert!(!s.rows.contains(&Row::Field("snaps.hello.modes".into())));
        // d on a key clears it
        send(&mut s, &[key(KeyCode::Enter)]);
        select(&mut s, Row::Field("snaps.hello.modes".into()));
        send(&mut s, &keys("d"));
        assert!(out(&s)["snaps"][4].get("modes").is_none());
    }

    #[test]
    fn a_snaps_components() {
        let mut s = with_hello();
        select(&mut s, Row::Snap("hello".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        select(&mut s, Row::List("snaps.hello.components".into()));
        send(&mut s, &keys("a"));
        send(&mut s, &keys("extra\n"));
        // written as its presence alone until it has another key
        assert_eq!(
            out(&s)["snaps"][4]["components"],
            serde_json::json!({"extra": "required"})
        );
        assert_eq!(
            s.selected_row(),
            Some(Row::Entry("snaps.hello.components.extra".into()))
        );
        select(
            &mut s,
            Row::Field("snaps.hello.components.extra.presence".into()),
        );
        send(
            &mut s,
            &[key(KeyCode::Enter), key(KeyCode::Down), key(KeyCode::Enter)],
        );
        assert_eq!(out(&s)["snaps"][4]["components"]["extra"], "optional");
        select(
            &mut s,
            Row::Field("snaps.hello.components.extra.modes".into()),
        );
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("run\n"));
        assert_eq!(
            out(&s)["snaps"][4]["components"]["extra"],
            serde_json::json!({"presence": "optional", "modes": ["run"]})
        );
        assert_eq!(
            s.blocking(),
            0,
            "{:?}",
            s.problems
                .iter()
                .map(|p| (&p.at, &p.msg))
                .collect::<Vec<_>>()
        );
        // d on the component removes it, and the map with its last one
        select(&mut s, Row::Entry("snaps.hello.components.extra".into()));
        send(&mut s, &keys("d"));
        assert!(out(&s)["snaps"][4].get("components").is_none());
    }

    #[test]
    fn a_validation_set_in_a_model() {
        let mut s = with_hello();
        // the list is there with nothing in it
        select(&mut s, Row::List("validation-sets".into()));
        let shown = screen(&mut s, 100, 60);
        assert!(shown.contains("Validation sets (0)"), "{shown}");
        send(&mut s, &keys("a"));
        send(&mut s, &keys("acme/base-set\n"));
        // the mode is asked at once
        let Mode::Menu(m) = &s.mode else {
            panic!("no mode menu")
        };
        let ks: Vec<&str> = m.choices.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(ks, ["enforce", "prefer-enforce"]);
        send(&mut s, &[key(KeyCode::Enter)]);
        assert_eq!(
            out(&s)["validation-sets"],
            serde_json::json!([{"account-id": "acme", "name": "base-set", "mode": "enforce"}])
        );
        assert_eq!(
            s.blocking(),
            0,
            "{:?}",
            s.problems
                .iter()
                .map(|p| (&p.at, &p.msg))
                .collect::<Vec<_>>()
        );
        // its keys are rows; a sequence pins it
        select(&mut s, Row::Field("validation-sets.0.sequence".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("x\n"));
        assert!(s
            .message
            .as_ref()
            .is_some_and(|(m, _)| m.contains("whole number")));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("3\n"));
        assert_eq!(out(&s)["validation-sets"][0]["sequence"], "3");
        // a second, the brand's own; then d removes the first
        send(&mut s, &keys("a"));
        send(&mut s, &keys("other\n"));
        send(&mut s, &[key(KeyCode::Down), key(KeyCode::Enter)]);
        assert_eq!(
            out(&s)["validation-sets"][1],
            serde_json::json!({"name": "other", "mode": "prefer-enforce"})
        );
        select(&mut s, Row::Entry("validation-sets.0".into()));
        send(&mut s, &keys("d"));
        assert_eq!(out(&s)["validation-sets"].as_array().unwrap().len(), 1);
        send(&mut s, &keys("d"));
        assert!(out(&s).get("validation-sets").is_none());
        // read back from a draft that has them, keys in the usual order
        let j = out(&with_hello()).to_string().replacen(
            "\"snaps\"",
            "\"validation-sets\":[{\"mode\":\"enforce\",\"name\":\"n\",\"account-id\":\"a\",\"sequence\":\"2\"}],\"snaps\"",
            1,
        );
        let again = sheet(&j);
        assert!(again.rows.contains(&Row::Entry("validation-sets.0".into())));
        let text = again.output().unwrap();
        let (a, n) = (
            text.find("\"account-id\": \"a\"").unwrap(),
            text.find("\"name\": \"n\"").unwrap(),
        );
        assert!(a < n, "{text}");
    }

    #[test]
    fn a_pinned_revision() {
        let vs = r#"{"type": "validation-set", "authority-id": "abc", "account-id": "abc", "series": "16",
            "name": "set", "sequence": "1", "timestamp": "2026-12-01T10:00:00Z",
            "snaps": [{"name": "hello", "id": "buPKUD3TKqCOgLEjjHx5kSiCpIs5cMuQ", "presence": "required", "revision": "29"}]}"#;
        let mut s = sheet(vs);
        // a snap added, its channel not picked
        s.draft.snaps.push(Snap {
            name: "other".into(),
            fields: Vec::new(),
            raw: Vec::new(),
        });
        s.pending.insert("other".into(), String::new());
        s.refresh();
        select(&mut s, Row::Snap("other".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        select(&mut s, Row::Field("snaps.other.revision".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("42\n"));
        assert_eq!(s.draft.snap("other").unwrap().get("revision"), Some("42"));
        assert!(!s.pending.contains_key("other"));
        // sh looks its ID up, and no channel
        assert!(
            s.result().contains("snap\tother\t=42\tnew"),
            "{}",
            s.result()
        );
        // none: any revision
        send(&mut s, &keys("d"));
        assert_eq!(s.draft.snap("other").unwrap().get("revision"), None);
        // a component of the set's snap, with its revision
        select(&mut s, Row::Snap("hello".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        select(&mut s, Row::List("snaps.hello.components".into()));
        send(&mut s, &keys("a"));
        send(&mut s, &keys("extra\n"));
        select(
            &mut s,
            Row::Field("snaps.hello.components.extra.revision".into()),
        );
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("7\n"));
        assert_eq!(
            out(&s)["snaps"][0]["components"]["extra"],
            serde_json::json!({"presence": "required", "revision": "7"})
        );
    }

    #[test]
    fn a_confdb_control_group() {
        let c =
            r#"{"type": "confdb-control", "brand-id": "acme", "model": "kiosk", "serial": "0001"}"#;
        let mut s = sheet(c);
        assert!(s.rows.contains(&Row::List("groups".into())));
        assert!(!s.rows.contains(&Row::Header("groups".into())));
        // the device signs it: no authority-id follows the brand
        assert!(s.draft.get("authority-id").is_none());
        select(&mut s, Row::List("groups".into()));
        send(&mut s, &keys("a"));
        send(&mut s, &keys("alice\n"));
        assert_eq!(s.selected_row(), Some(Row::Entry("groups.0".into())));
        select(&mut s, Row::Field("groups.0.views".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("acme/network/wifi-setup\n"));
        assert_eq!(
            out(&s)["groups"],
            serde_json::json!([{"operators": ["alice"], "authentications": ["operator-key"], "views": ["acme/network/wifi-setup"]}])
        );
        assert_eq!(
            s.blocking(),
            0,
            "{:?}",
            s.problems
                .iter()
                .map(|p| (&p.at, &p.msg))
                .collect::<Vec<_>>()
        );
        let shown = screen(&mut s, 110, 40);
        assert!(
            shown.contains("Groups (1)") && shown.contains("group 1"),
            "{shown}"
        );
        // a problem in a group is marked on the group
        select(&mut s, Row::Field("groups.0.authentications".into()));
        send(&mut s, &keys("d"));
        assert!(s.blocking() > 0);
        let i = s
            .rows
            .iter()
            .position(|r| *r == Row::Entry("groups.0".into()))
            .unwrap();
        assert!(
            !s.row_problems(i).is_empty(),
            "{:?}",
            s.problems.iter().map(|p| &p.at).collect::<Vec<_>>()
        );
    }

    #[test]
    fn a_views_rules() {
        let mut s = sheet(CONFDB);
        assert!(s.rows.contains(&Row::List("views".into())));
        select(&mut s, Row::View("wifi-state".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        assert!(s
            .rows
            .contains(&Row::Field("views.wifi-state.summary".into())));
        assert!(s
            .rows
            .contains(&Row::Entry("views.wifi-state.rules.0".into())));
        // a rule's keys
        select(&mut s, Row::Entry("views.wifi-state.rules.0".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        select(
            &mut s,
            Row::Field("views.wifi-state.rules.0.request".into()),
        );
        send(&mut s, &[key(KeyCode::Enter)]);
        send(&mut s, &keys("status-state\n"));
        assert_eq!(
            out(&s)["views"]["wifi-state"]["rules"][0]["request"],
            "status-state"
        );
        select(&mut s, Row::Field("views.wifi-state.rules.0.access".into()));
        send(&mut s, &[key(KeyCode::Enter)]);
        assert!(matches!(&s.mode, Mode::Menu(m) if m.choices.len() == 3));
        send(&mut s, &[key(KeyCode::Esc)]);
        // a adds a rule from its storage path
        send(&mut s, &keys("a"));
        send(&mut s, &keys("wifi.ssid\n"));
        assert_eq!(
            out(&s)["views"]["wifi-state"]["rules"][1],
            serde_json::json!({"storage": "wifi.ssid"})
        );
        // its content is a document: the editor, on that value alone
        select(
            &mut s,
            Row::Field("views.wifi-state.rules.1.content".into()),
        );
        assert_eq!(s.key(key(KeyCode::Enter)), Flow::Suspend);
        assert_eq!(
            s.doc_edit.as_deref(),
            Some("views.wifi-state.rules.1.content")
        );
        s.editor = r#"printf '[{"storage": "wifi.ssid.x"}]' >"#.into();
        s.work = std::env::temp_dir();
        s.suspended();
        assert_eq!(
            out(&s)["views"]["wifi-state"]["rules"][1]["content"],
            serde_json::json!([{"storage": "wifi.ssid.x"}])
        );
        // storage too
        select(&mut s, Row::Storage);
        assert_eq!(s.key(key(KeyCode::Enter)), Flow::Suspend);
        s.editor = r#"printf '{"schema": {"wifi": "any"}}' >"#.into();
        s.suspended();
        assert_eq!(
            out(&s)["storage"],
            serde_json::json!({"schema": {"wifi": "any"}})
        );
        // a view added by name
        select(&mut s, Row::List("views".into()));
        send(&mut s, &keys("a"));
        send(&mut s, &keys("wifi-admin\n"));
        assert!(s.rows.contains(&Row::View("wifi-admin".into())));
        assert_eq!(
            out(&s)["views"]["wifi-admin"],
            serde_json::json!({"rules": []})
        );
    }

    #[test]
    fn confdb_d_removes_a_view_and_checks_again() {
        let mut s = sheet(CONFDB);
        select(&mut s, Row::View("wifi-state".into()));
        send(&mut s, &keys("d"));
        assert!(!s.rows.contains(&Row::View("wifi-state".into())));
        assert!(s.rows.contains(&Row::View("wifi-setup".into())));
        let j: serde_json::Value = serde_json::from_str(&s.output().unwrap()).unwrap();
        assert!(j["views"].get("wifi-state").is_none());
        assert_eq!(j["storage"]["aliases"]["n"]["min"], 1);
        assert_eq!(s.blocking(), 0);
        // the last view gone: the check flags it
        select(&mut s, Row::View("wifi-setup".into()));
        send(&mut s, &keys("d"));
        assert!(s.blocking() > 0, "{:?}", s.problems);
        assert!(s.problems.iter().any(|p| p.at == "views"));
    }

    #[test]
    fn confdb_problem_on_its_view_row() {
        let bad = CONFDB.replace(r#""access": "write""#, r#""access": "writ""#);
        let s = sheet(&bad);
        let i = s
            .rows
            .iter()
            .position(|r| *r == Row::View("wifi-setup".into()))
            .unwrap();
        assert!(
            s.row_problems(i)
                .iter()
                .any(|p| p.at == "views.wifi-setup.rules[1].access"),
            "{:?}",
            s.problems
        );
    }
}
