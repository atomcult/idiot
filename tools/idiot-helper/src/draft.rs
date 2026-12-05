//! `draft`: unsigned model, system-user, validation-set and confdb-schema
//! assertions as the JSON `snap sign` takes (every scalar a string), for
//! `idiot assertion`. A confdb schema's `views` and `storage` keep their
//! JSON form (storage may hold numbers); `storage` is what the signed
//! assertion's body `{"storage": …}` holds, lifted out when reading one
//! and put back by `idiot assertion sign`. A confdb-control has no
//! `authority-id` (the device signs it) and its `groups` stay JSON.
//!
//! `draft write <type>` reads tab-separated records on stdin and prints the
//! JSON draft:
//!   h <header> <value>   set a scalar header
//!   l <header> <value>   append to a list header
//!   s <name>             start a `snaps` entry
//!   v <name>             start a `validation-sets` entry (a model's)
//!   f <field> <value>    set a field of the current entry
//!   x <path> <json>      set a value idiot doesn't model, as JSON:
//!                        `<header>`, `snaps[<name>].<field>` or
//!                        `validation-sets[<name>].<field>`
//!   t <type>             the draft's type (ignored when it matches)
//! Headers come out in a fixed order (`type`, `authority-id`, the primary
//! keys, the rest alphabetically, `snaps` last), indented by two spaces.
//!
//! `draft read <file|->` prints those records for a JSON draft, `t` first,
//! so that `read | write` gives the same object back. A signed assertion
//! (or a stream holding exactly one model, system-user or validation-set,
//! as `--chain` and `snap known` give) is read as the draft it was signed
//! from: every header as a string, without `sign-key-sha3-384`,
//! `body-length` and the signature, which isn't checked. After `t` comes
//!   o <signed|draft> <type> <keys> <revision>
//! (`keys`: the primary keys but `series`, joined by `/`; `revision` 0
//! when absent), which `draft write` ignores. Other types are refused.
//!
//! `draft time <since|now> <value>` prints `<since>` plus a length
//! (`90m`, `8h`, `3d`, `2w`, or negative: `-1h`), or a date
//! (`YYYY-MM-DD`, midnight UTC) or RFC 3339 time as given, as RFC 3339
//! UTC; anything else exits 1.
//!
//! `draft check <file|->` prints `error\t<where>\t<message>` and
//! `warning\t<where>\t<message>` lines for what snapd would refuse when
//! signing (asserts/model.go, system_user.go, validation_set.go at snapd
//! 92cc6565e7), `<where>` a header or `snaps[<name>].<field>`.
//!
//! Exit status: 0 ok, 1 an invalid draft (or `check` found an error), 2
//! usage or unreadable input. No network code; it is only ever given a
//! password's hash.

use crate::assertion;
use serde_json::{Map, Value};
use std::io::{Read, Write};

const USAGE: &str =
    "usage: idiot-helper draft write <model|system-user|validation-set|confdb-schema|confdb-control>
       idiot-helper draft read <file|->
       idiot-helper draft set <type> [--add] <path> <value>
       idiot-helper draft check <file|->
       idiot-helper draft triples <file|->
       idiot-helper draft time <since|now> <length|date|time>";

const TYPES: &[&str] = &[
    "model",
    "system-user",
    "validation-set",
    "confdb-schema",
    "confdb-control",
];
const TYPES_TEXT: &str = "model, system-user, validation-set, confdb-schema or confdb-control";

// ---- each type's headers ------------------------------------------------------

/// How a header's value is written and edited.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HKind {
    Str,
    /// A whole number (written, as every scalar, as a string).
    Int,
    /// A list of strings.
    List,
    /// `true` or `false`.
    Bool,
    /// One of these values.
    Choice(&'static [&'static str]),
    /// An account ID.
    Account,
    /// A list of account IDs; with `star`, or the one string `*`.
    Accounts {
        star: bool,
    },
    /// An RFC 3339 time.
    Time,
    /// Entries with keys of their own (`snaps`, `groups`, `views`).
    Entries,
    /// JSON kept as it is, edited as a document (a confdb schema's storage).
    Doc,
}

/// When a header applies to a draft.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum When {
    Always,
    /// A classic model.
    Classic,
    /// A model in the old format (core16, core18: no `snaps`).
    Old,
    /// A model that lists its `snaps`.
    New,
}

/// A header snapd reads for a type. Read from snapd's `asserts/`
/// (model.go, system_user.go, validation_set.go, confdb.go) at 4a9ec98632.
#[derive(Debug)]
pub struct Header {
    pub name: &'static str,
    pub kind: HKind,
    pub when: When,
    /// snapd refuses the assertion without it (where it applies).
    pub required: bool,
    /// The lowest assertion format that has it.
    pub format: u8,
    /// idiot settles it when writing: not for the user to set.
    pub filled: bool,
    /// What it is for, for the sheet's pane.
    pub about: &'static str,
}

const fn hd(name: &'static str, kind: HKind, required: bool, about: &'static str) -> Header {
    Header {
        name,
        kind,
        when: When::Always,
        required,
        format: 0,
        filled: false,
        about,
    }
}

const fn hd_when(
    name: &'static str,
    kind: HKind,
    when: When,
    required: bool,
    about: &'static str,
) -> Header {
    Header {
        name,
        kind,
        when,
        required,
        format: 0,
        filled: false,
        about,
    }
}

const fn hd_format(name: &'static str, kind: HKind, format: u8, about: &'static str) -> Header {
    Header {
        name,
        kind,
        when: When::Always,
        required: false,
        format,
        filled: false,
        about,
    }
}

const fn hd_filled(name: &'static str, kind: HKind, about: &'static str) -> Header {
    Header {
        name,
        kind,
        when: When::Always,
        required: false,
        format: 0,
        filled: true,
        about,
    }
}

/// The bases a model can name without listing them as a snap: Canonical's
/// own, whose snap IDs snapd knows (snap/naming/wellknown.go).
pub const WELL_KNOWN_BASES: &[&str] = &["core16", "core18", "core20", "core22", "core24", "core26"];
pub const GRADES: &[&str] = &["dangerous", "signed", "secured"];
pub const STORAGE_SAFETIES: &[&str] = &["encrypted", "prefer-encrypted", "prefer-unencrypted"];
pub const USER_PRESENCES: &[&str] = &["until-expiration"];

const AUTHORITY: &str = "The account that signs the assertion.";
const REVISION: &str = "The assertion's revision: a higher one replaces what was signed before.";
const SERIES: &str = "The assertion's series: always 16.";
const TIMESTAMP: &str = "When the assertion is made: the key that signs it must be valid then.";

use HKind::{Account, Accounts, Bool, Choice, Doc, Entries, Int, List, Str, Time};

const MODEL: &[Header] = &[
    hd("model", Str, true, "The model's name: with the brand, it says which kind of device this is."),
    hd("display-name", Str, false, "The model's name for people."),
    hd("brand-id", Account, true, "The account ID of the brand the model belongs to."),
    hd("authority-id", Account, true, AUTHORITY),
    hd("architecture", Str, true, "The architecture of the model's devices."),
    hd("classic", Bool, false, "Ubuntu Core, or classic Ubuntu with a model."),
    hd_when("distribution", Str, When::Classic, false, "The classic model's distribution, such as ubuntu."),
    hd("base", Str, true, "The base snap the system runs on. From core20 on, a model lists its snaps."),
    hd_when("gadget", Str, When::Old, true, "The gadget snap (a model before core20 names it here)."),
    hd_when("kernel", Str, When::Old, true, "The kernel snap (a model before core20 names it here)."),
    hd_when("required-snaps", List, When::Old, false, "Snaps the device must have (a model before core20 lists them here)."),
    hd_when("grade", Choice(GRADES), When::New, true, "dangerous allows unsigned snaps; signed needs every snap signed; secured also needs secure boot and an encrypted disk."),
    hd_when("storage-safety", Choice(STORAGE_SAFETIES), When::New, false, "Whether the device's disk is encrypted: always (encrypted), when the device can (prefer-encrypted), or not unless asked (prefer-unencrypted). A secured model takes encrypted only."),
    hd("store", Str, false, "The ID of the brand store the devices use: the global store when left out."),
    hd("serial-authority", Accounts { star: false }, false, "Accounts besides the brand whose serial assertions the model's devices accept."),
    hd("system-user-authority", Accounts { star: true }, false, "Accounts besides the brand whose system-user assertions the model's devices accept, or any account (*)."),
    hd("preseed-authority", Accounts { star: false }, false, "Accounts besides the brand that may sign the preseed of the model's images."),
    hd("validation-sets", Entries, false, "Validation sets the model's devices follow."),
    hd_when("snaps", Entries, When::New, false, "The snaps the model's devices have."),
    hd("revision", Int, false, REVISION),
    hd("series", Str, true, SERIES),
    hd_filled("timestamp", Time, TIMESTAMP),
];

const SYSTEM_USER: &[Header] = &[
    hd(
        "email",
        Str,
        true,
        "The user's email address: a device finds the assertion by it.",
    ),
    hd(
        "username",
        Str,
        true,
        "The login name of the account made on the device.",
    ),
    hd("name", Str, false, "The user's full name."),
    hd(
        "brand-id",
        Account,
        true,
        "The account ID of the brand whose devices take this user.",
    ),
    hd("authority-id", Account, true, AUTHORITY),
    hd(
        "models",
        List,
        false,
        "The brand's models whose devices take this user.",
    ),
    hd_format(
        "serials",
        List,
        1,
        "The serials of the devices that take this user: with exactly one model.",
    ),
    hd(
        "ssh-keys",
        List,
        false,
        "Public SSH keys the user may log in with.",
    ),
    hd(
        "password",
        Str,
        false,
        "A password for the user: only its hash is written.",
    ),
    hd(
        "force-password-change",
        Bool,
        false,
        "Whether the user must change the password at the first login: needs a password.",
    ),
    hd(
        "since",
        Time,
        true,
        "A device makes the user from this time on.",
    ),
    hd(
        "until",
        Time,
        true,
        "A device makes the user up to this time, and not after.",
    ),
    hd_format(
        "user-presence",
        Choice(USER_PRESENCES),
        2,
        "until-expiration: the user's account on the device expires at until.",
    ),
    hd("series", List, true, SERIES),
    hd_filled(
        "format",
        Int,
        "The assertion's format: the lowest that has what its headers need.",
    ),
    hd("revision", Int, false, REVISION),
];

const VALIDATION_SET: &[Header] = &[
    hd(
        "account-id",
        Account,
        true,
        "The account the validation set belongs to.",
    ),
    hd("authority-id", Account, true, AUTHORITY),
    hd(
        "name",
        Str,
        true,
        "The set's name: with the account, how it is referred to.",
    ),
    hd(
        "sequence",
        Int,
        true,
        "The set's sequence: a device may be pinned at one, and a higher one follows it.",
    ),
    hd("snaps", Entries, true, "The snaps the set is about."),
    hd("revision", Int, false, REVISION),
    hd("series", Str, true, SERIES),
    hd_filled("timestamp", Time, TIMESTAMP),
];

const CONFDB_SCHEMA: &[Header] = &[
    hd(
        "account-id",
        Account,
        true,
        "The account the schema belongs to.",
    ),
    hd("authority-id", Account, true, AUTHORITY),
    hd(
        "name",
        Str,
        true,
        "The schema's name: with the account, how it is referred to.",
    ),
    hd(
        "summary",
        Str,
        false,
        "A line saying what the schema is for.",
    ),
    hd(
        "views",
        Entries,
        true,
        "The views: what each lets be read and written, and where in the storage.",
    ),
    hd(
        "storage",
        Doc,
        true,
        "The storage's schema: the shape of what the confdb holds.",
    ),
    hd("revision", Int, false, REVISION),
    hd_filled("timestamp", Time, TIMESTAMP),
];

const CONFDB_CONTROL: &[Header] = &[
    hd(
        "brand-id",
        Account,
        true,
        "The brand of the device that delegates.",
    ),
    hd("model", Str, true, "The device's model."),
    hd("serial", Str, true, "The device's serial."),
    hd(
        "groups",
        Entries,
        false,
        "Who may manage which views on the device, and how they prove who they are.",
    ),
    hd("revision", Int, false, REVISION),
];

/// The headers of a type, in the order the sheet shows them.
pub fn headers(ty: &str) -> &'static [Header] {
    match ty {
        "model" => MODEL,
        "system-user" => SYSTEM_USER,
        "validation-set" => VALIDATION_SET,
        "confdb-schema" => CONFDB_SCHEMA,
        "confdb-control" => CONFDB_CONTROL,
        _ => &[],
    }
}

pub fn header(ty: &str, name: &str) -> Option<&'static Header> {
    headers(ty).iter().find(|h| h.name == name)
}

pub fn run(args: &[String]) -> u8 {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    let res = match a.as_slice() {
        ["write", ty] if TYPES.contains(ty) => read_input("-").and_then(|b| {
            let text = String::from_utf8(b).map_err(|_| (1, "records aren't UTF-8".into()))?;
            write(ty, &text)
        }),
        ["read", path] => read_input(path).and_then(|b| read(&b)),
        ["set", ty, path, value] | ["set", ty, "--add", path, value] => {
            let add = args.len() == 5;
            read_input("-").and_then(|b| {
                let text = String::from_utf8(b).map_err(|_| (1, "records aren't UTF-8".into()))?;
                set_at(ty, &text, path, value, add)
            })
        }
        ["triples", path] => read_input(path).and_then(|b| triples(&b)),
        ["time", since, v] => time_cmd(since, v),
        ["check", path] => {
            return match read_input(path) {
                Ok(b) => check_cmd(&b),
                Err((code, msg)) => {
                    eprintln!("idiot-helper draft: {}", idiot_ui::show_controls(&msg));
                    code
                }
            }
        }
        _ => {
            eprintln!("{USAGE}");
            return 2;
        }
    };
    match res {
        Ok(out) => {
            if std::io::stdout().lock().write_all(out.as_bytes()).is_err() {
                return 2;
            }
            0
        }
        Err((code, msg)) => {
            eprintln!("idiot-helper draft: {}", idiot_ui::show_controls(&msg));
            code
        }
    }
}

pub type Res<T> = Result<T, (u8, String)>;

fn read_input(path: &str) -> Res<Vec<u8>> {
    if path == "-" {
        let mut b = Vec::new();
        std::io::stdin()
            .read_to_end(&mut b)
            .map_err(|e| (2, format!("stdin: {e}")))?;
        Ok(b)
    } else {
        std::fs::read(path).map_err(|e| (2, format!("{path}: {e}")))
    }
}

fn primary_keys(ty: &str) -> &'static [&'static str] {
    match ty {
        "model" => &["series", "brand-id", "model"],
        "system-user" => &["brand-id", "email"],
        "confdb-schema" => &["account-id", "name"],
        "confdb-control" => &["brand-id", "model", "serial"],
        _ => &["series", "account-id", "name", "sequence"],
    }
}

/// Field order inside a `snaps` or `validation-sets` entry; others follow
/// alphabetically.
const ENTRY_ORDER: &[&str] = &[
    "account-id",
    "name",
    "type",
    "default-channel",
    "id",
    "presence",
    "revision",
    "sequence",
    "mode",
    "modes",
    "components",
];

// ---- an ordered JSON value, printed by hand -----------------------------

#[derive(Debug, Clone)]
enum Node {
    Str(String),
    List(Vec<Node>),
    Obj(Vec<(String, Node)>),
    Raw(Value),
}

fn quote(s: &str) -> String {
    Value::String(s.into()).to_string()
}

fn pretty(n: &Node, indent: usize, out: &mut String) {
    let pad = "  ".repeat(indent + 1);
    let end = "  ".repeat(indent);
    match n {
        Node::Str(s) => out.push_str(&quote(s)),
        Node::Raw(v) => {
            let s = serde_json::to_string_pretty(v).unwrap_or_default();
            out.push_str(&s.replace('\n', &format!("\n{end}")));
        }
        Node::List(items) if items.is_empty() => out.push_str("[]"),
        Node::List(items) => {
            out.push_str("[\n");
            for (i, item) in items.iter().enumerate() {
                out.push_str(&pad);
                pretty(item, indent + 1, out);
                out.push_str(if i + 1 < items.len() { ",\n" } else { "\n" });
            }
            out.push_str(&end);
            out.push(']');
        }
        Node::Obj(members) if members.is_empty() => out.push_str("{}"),
        Node::Obj(members) => {
            out.push_str("{\n");
            for (i, (k, v)) in members.iter().enumerate() {
                out.push_str(&format!("{pad}{}: ", quote(k)));
                pretty(v, indent + 1, out);
                out.push_str(if i + 1 < members.len() { ",\n" } else { "\n" });
            }
            out.push_str(&end);
            out.push('}');
        }
    }
}

fn set(members: &mut Vec<(String, Node)>, k: &str, v: Node) {
    match members.iter_mut().find(|(n, _)| n == k) {
        Some(m) => m.1 = v,
        None => members.push((k.into(), v)),
    }
}

fn entry_rank(k: &str) -> (usize, String) {
    (
        ENTRY_ORDER
            .iter()
            .position(|o| *o == k)
            .unwrap_or(ENTRY_ORDER.len()),
        k.to_string(),
    )
}

// ---- write ---------------------------------------------------------------

/// Which list an entry is in, and its index there.
type Current = Option<(&'static str, usize)>;

fn entry_name(e: &Node) -> Option<&str> {
    match e {
        Node::Obj(m) => m
            .iter()
            .find(|(k, _)| k == "name")
            .and_then(|(_, v)| match v {
                Node::Str(s) => Some(s.as_str()),
                _ => None,
            }),
        _ => None,
    }
}

fn entries<'a>(headers: &'a mut Vec<(String, Node)>, list: &str) -> &'a mut Vec<Node> {
    if !headers.iter().any(|(k, _)| k == list) {
        headers.push((list.into(), Node::List(Vec::new())));
    }
    match headers.iter_mut().find(|(k, _)| k == list) {
        Some((_, Node::List(l))) => l,
        Some(slot) => {
            slot.1 = Node::List(Vec::new());
            match &mut slot.1 {
                Node::List(l) => l,
                _ => unreachable!(),
            }
        }
        None => unreachable!(),
    }
}

pub fn write(ty: &str, records: &str) -> Res<String> {
    let mut headers: Vec<(String, Node)> = Vec::new();
    let mut current: Current = None;
    for (n, line) in records.lines().enumerate() {
        let bad = |m: &str| (1, format!("record {}: {m}", n + 1));
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(3, '\t');
        let tag = parts.next().unwrap_or("");
        if tag == "o" {
            continue;
        }
        let a = parts.next();
        let b = parts.next();
        if b.is_some_and(|b| b.contains('\t')) {
            return Err(bad("a value can't hold a tab"));
        }
        match (tag, a, b) {
            ("t", Some(t), None) if t == ty => {}
            ("t", Some(t), None) => return Err(bad(&format!("the draft is a {t}, not a {ty}"))),
            ("h", Some(h), Some(v)) if !h.is_empty() => {
                if h == "type" {
                    if v != ty {
                        return Err(bad(&format!("type {v} in a {ty} draft")));
                    }
                    continue;
                }
                set(&mut headers, h, Node::Str(v.into()));
            }
            ("l", Some(h), Some(v)) if !h.is_empty() => {
                match headers.iter_mut().find(|(k, _)| k == h) {
                    Some((_, Node::List(l))) => l.push(Node::Str(v.into())),
                    Some(slot) => slot.1 = Node::List(vec![Node::Str(v.into())]),
                    None => headers.push((h.into(), Node::List(vec![Node::Str(v.into())]))),
                }
            }
            ("s" | "v", Some(name), None) if !name.is_empty() => {
                let list = if tag == "s" {
                    "snaps"
                } else {
                    "validation-sets"
                };
                let l = entries(&mut headers, list);
                l.push(Node::Obj(vec![("name".into(), Node::Str(name.into()))]));
                current = Some((list, l.len() - 1));
            }
            ("f", Some(field), Some(v)) if !field.is_empty() => {
                let Some((list, i)) = current else {
                    return Err(bad("a field before any s or v record"));
                };
                if let Node::Obj(m) = &mut entries(&mut headers, list)[i] {
                    set(m, field, Node::Str(v.into()));
                }
            }
            ("x", Some(path), Some(json)) => {
                let v: Value =
                    serde_json::from_str(json).map_err(|e| bad(&format!("{path}: {e}")))?;
                set_path(&mut headers, path, v).map_err(|m| bad(&m))?;
            }
            _ => return Err(bad(&format!("not a record: {line}"))),
        }
    }
    Ok(render(ty, headers))
}

/// The keys `--set`/`--add` can reach inside an entry, and whether each
/// holds a list: by the type and the list the entry is in.
fn entry_keys(ty: &str, list: &str) -> &'static [(&'static str, bool)] {
    match (ty, list) {
        ("model", "snaps") => &[
            ("default-channel", false),
            ("presence", false),
            ("type", false),
            ("id", false),
            ("modes", true),
            ("classic", false),
        ],
        ("model", "components") => &[("presence", false), ("modes", true)],
        ("validation-set", "snaps") => &[("presence", false), ("revision", false), ("id", false)],
        ("validation-set", "components") => &[("presence", false), ("revision", false)],
        ("model", "validation-sets") => &[
            ("account-id", false),
            ("name", false),
            ("sequence", false),
            ("mode", false),
        ],
        ("confdb-control", "groups") => &[
            ("operators", true),
            ("authentications", true),
            ("views", true),
        ],
        _ => &[],
    }
}

/// `--set`/`--add <path>=<value>` on a draft's records: a key of an entry,
/// spelled as the check spells it (`snaps[<name>].<key>`,
/// `snaps[<name>].components[<component>].<key>`,
/// `validation-sets[<account-id>/<name>].<key>`, `groups[<n>].<key>`). A
/// validation set or a group that isn't there is made; a snap is not
/// (`--snap` adds one). The records again, changed.
pub fn set_at(ty: &str, records: &str, path: &str, value: &str, add: bool) -> Res<String> {
    let bad = |m: String| (1, m);
    let json = write(ty, records)?;
    let mut o: Map<String, Value> =
        serde_json::from_str(&json).map_err(|e| bad(format!("the draft: {e}")))?;
    let usage = || {
        bad(format!(
            "'{path}' isn't a path: snaps[<name>].<key>, snaps[<name>].components[<component>].<key>, validation-sets[<account-id>/<name>].<key> or groups[<n>].<key>"
        ))
    };
    let (list, rest) = path.split_once('[').ok_or_else(usage)?;
    let (sel, rest) = rest.split_once(']').ok_or_else(usage)?;
    if sel.is_empty() {
        return Err(usage());
    }
    // a component of a snap, or the entry itself
    let (comp, key) = match rest.strip_prefix(".components[") {
        Some(r) if list == "snaps" => {
            let (c, k) = r.split_once("].").ok_or_else(usage)?;
            (Some(c), k)
        }
        _ => (None, rest.strip_prefix('.').ok_or_else(usage)?),
    };
    let table = entry_keys(ty, if comp.is_some() { "components" } else { list });
    if table.is_empty() {
        return Err(bad(format!("a {ty} has no {list} to set a key of")));
    }
    let Some((_, is_list)) = table.iter().find(|(k, _)| *k == key) else {
        let mut keys: Vec<&str> = table.iter().map(|(k, _)| *k).collect();
        if list == "snaps" && comp.is_none() {
            keys.push("components[<component>].<key>");
        }
        return Err(bad(format!(
            "no key '{key}' there — one of: {}",
            keys.join(", ")
        )));
    };
    let entries = o
        .entry(list)
        .or_insert_with(|| Value::Array(Vec::new()))
        .as_array_mut()
        .ok_or_else(|| bad(format!("{list} isn't a list in this draft")))?;
    let entry = match list {
        "snaps" => entries
            .iter_mut()
            .find(|e| e.get("name").and_then(Value::as_str) == Some(sel))
            .ok_or_else(|| {
                bad(format!(
                    "the assertion has no snap {sel} — add it with --snap {sel}"
                ))
            })?,
        "validation-sets" => {
            let (acct, name) = match sel.split_once('/') {
                Some((a, n)) => (Some(a), n),
                None => (None, sel),
            };
            let found = entries.iter().position(|e| {
                e.get("name").and_then(Value::as_str) == Some(name)
                    && (acct.is_none() || e.get("account-id").and_then(Value::as_str) == acct)
            });
            let i = found.unwrap_or_else(|| {
                let mut e = Map::new();
                if let Some(a) = acct {
                    e.insert("account-id".into(), Value::String(a.into()));
                }
                e.insert("name".into(), Value::String(name.into()));
                entries.push(Value::Object(e));
                entries.len() - 1
            });
            &mut entries[i]
        }
        _ => {
            let n: usize = sel.parse().map_err(|_| {
                bad(format!(
                    "{path}: '{sel}' isn't a group's number (0 is the first)"
                ))
            })?;
            if n == entries.len() {
                entries.push(Value::Object(Map::new()));
            }
            let have = entries.len();
            entries.get_mut(n).ok_or_else(|| {
                bad(format!(
                    "there {} only {have} group{} (the next is groups[{have}])",
                    if have == 1 { "is" } else { "are" },
                    if have == 1 { "" } else { "s" }
                ))
            })?
        }
    };
    let entry = entry
        .as_object_mut()
        .ok_or_else(|| bad(format!("{list}[{sel}] isn't an entry in this draft")))?;
    let words = || -> Vec<Value> {
        value
            .split(',')
            .map(str::trim)
            .filter(|w| !w.is_empty())
            .map(|w| Value::String(w.into()))
            .collect()
    };
    // the new value of a key, given what it holds now
    let next = |old: Option<&Value>| -> Res<Value> {
        match (is_list, add) {
            (true, true) => {
                let mut l = old.and_then(Value::as_array).cloned().unwrap_or_default();
                for w in words() {
                    if !l.contains(&w) {
                        l.push(w);
                    }
                }
                Ok(Value::Array(l))
            }
            (true, false) => Ok(Value::Array(words())),
            (false, true) => Err(bad(format!("{key} holds one value — use --set"))),
            (false, false) => Ok(Value::String(value.into())),
        }
    };
    match comp {
        None => {
            let v = next(entry.get(key))?;
            entry.insert(key.into(), v);
        }
        Some(c) => {
            let comps = entry
                .entry("components")
                .or_insert_with(|| Value::Object(Map::new()))
                .as_object_mut()
                .ok_or_else(|| bad(format!("snaps[{sel}].components isn't a map in this draft")))?;
            // a component written as its presence alone stays so until
            // it is given another key
            match (comps.get_mut(c), key) {
                (None | Some(Value::String(_)), "presence") => {
                    comps.insert(c.into(), next(None)?);
                }
                (Some(Value::Object(m)), _) => {
                    let v = next(m.get(key))?;
                    m.insert(key.into(), v);
                }
                (old, _) => {
                    let mut m = Map::new();
                    if let Some(Value::String(p)) = old {
                        m.insert("presence".into(), Value::String(p.clone()));
                    }
                    m.insert(key.into(), next(None)?);
                    comps.insert(c.into(), Value::Object(m));
                }
            }
        }
    }
    let bytes = serde_json::to_vec(&Value::Object(o)).map_err(|e| bad(e.to_string()))?;
    read(&bytes)
}

fn set_path(headers: &mut Vec<(String, Node)>, path: &str, v: Value) -> Result<(), String> {
    for list in ["snaps", "validation-sets"] {
        let Some(rest) = path.strip_prefix(&format!("{list}[")) else {
            continue;
        };
        let (name, field) = rest
            .split_once("].")
            .ok_or_else(|| format!("bad path {path}"))?;
        let l = entries(headers, list);
        let e = l
            .iter_mut()
            .find(|e| entry_name(e) == Some(name))
            .ok_or_else(|| format!("{path}: no entry {name}"))?;
        if let Node::Obj(m) = e {
            set(m, field, Node::Raw(v));
        }
        return Ok(());
    }
    if path.is_empty() || path == "type" {
        return Err(format!("bad path {path}"));
    }
    // a model's validation sets given whole (the sheet's): entries like
    // the v records make, so their keys are written in the same order
    if path == "validation-sets" {
        if let Value::Array(items) = &v {
            if !items.is_empty() && items.iter().all(Value::is_object) {
                let l = items
                    .iter()
                    .filter_map(Value::as_object)
                    .map(|o| {
                        Node::Obj(
                            o.iter()
                                .map(|(k, v)| {
                                    let n = match v {
                                        Value::String(s) => Node::Str(s.clone()),
                                        other => Node::Raw(other.clone()),
                                    };
                                    (k.clone(), n)
                                })
                                .collect(),
                        )
                    })
                    .collect();
                set(headers, path, Node::List(l));
                return Ok(());
            }
        }
    }
    // an empty list kept from the draft: not over entries added since
    let filled = headers
        .iter()
        .any(|(k, n)| k == path && matches!(n, Node::List(l) if !l.is_empty()));
    if filled && matches!(&v, Value::Array(a) if a.is_empty()) {
        return Ok(());
    }
    set(headers, path, Node::Raw(v));
    Ok(())
}

fn render(ty: &str, mut headers: Vec<(String, Node)>) -> String {
    let keys = primary_keys(ty);
    let rank = |k: &str| -> (usize, String) {
        if k == "authority-id" {
            (0, String::new())
        } else if let Some(i) = keys.iter().position(|p| *p == k) {
            (1 + i, String::new())
        } else if k == "snaps" {
            (100, String::new())
        } else if k == "views" {
            (98, String::new())
        } else if k == "storage" || k == "groups" {
            (99, String::new())
        } else {
            (50, k.to_string())
        }
    };
    headers.sort_by_key(|(k, _)| rank(k));
    for (k, v) in headers.iter_mut() {
        if k == "snaps" || k == "validation-sets" {
            if let Node::List(l) = v {
                for e in l.iter_mut() {
                    if let Node::Obj(m) = e {
                        m.sort_by_key(|(f, _)| entry_rank(f));
                    }
                }
            }
        }
    }
    let mut all = vec![("type".to_string(), Node::Str(ty.into()))];
    all.extend(headers);
    let mut out = String::new();
    pretty(&Node::Obj(all), 0, &mut out);
    out.push('\n');
    out
}

// ---- read ----------------------------------------------------------------

/// A signed header value as the JSON a draft holds.
fn v_json(v: &assertion::V) -> Value {
    match v {
        assertion::V::S(s) => Value::String(s.clone()),
        assertion::V::L(l) => Value::Array(l.iter().map(v_json).collect()),
        assertion::V::M(m) => {
            Value::Object(m.iter().map(|(k, v)| (k.clone(), v_json(v))).collect())
        }
    }
}

/// The one model, system-user or validation-set in a signed stream, as a
/// draft.
fn parse_signed(bytes: &[u8]) -> Res<Map<String, Value>> {
    let stream = assertion::decode_stream(bytes).map_err(|e| (1, e.0))?;
    let ty = |a: &assertion::Assertion| match a.h.iter().find(|(k, _)| k == "type") {
        Some((_, assertion::V::S(t))) => t.clone(),
        _ => String::new(),
    };
    let mut ours = stream.iter().filter(|a| TYPES.contains(&ty(a).as_str()));
    let (Some(a), None) = (ours.next(), ours.next()) else {
        let seen: Vec<String> = stream.iter().map(ty).collect();
        let n = seen.iter().filter(|t| TYPES.contains(&t.as_str())).count();
        let what = if n == 0 {
            format!("no {TYPES_TEXT}")
        } else {
            format!("more than one {TYPES_TEXT}: give one")
        };
        return Err((1, format!("the stream holds {}: {what}", seen.join(", "))));
    };
    let mut o: Map<String, Value> =
        a.h.iter()
            .filter(|(k, _)| k != "sign-key-sha3-384" && k != "body-length")
            .map(|(k, v)| (k.clone(), v_json(v)))
            .collect();
    if ty(a) == "confdb-schema" {
        // the body is {"storage": …}: the draft holds the storage itself
        let body: Value = serde_json::from_slice(&a.body)
            .map_err(|e| (1, format!("the confdb-schema's body isn't JSON: {e}")))?;
        match body.get("storage") {
            Some(st) => {
                o.insert("storage".into(), st.clone());
            }
            None => return Err((1, "the confdb-schema's body has no storage".into())),
        }
    } else if !a.body.is_empty() {
        return Err((1, format!("the {} has a body, which it can't have", ty(a))));
    }
    Ok(o)
}

fn is_signed(bytes: &[u8]) -> bool {
    String::from_utf8_lossy(bytes)
        .trim_start()
        .starts_with("type:")
}

fn parse_draft(bytes: &[u8]) -> Res<Map<String, Value>> {
    if is_signed(bytes) {
        return parse_signed(bytes);
    }
    let text = String::from_utf8_lossy(bytes);
    let v: Value =
        serde_json::from_str(&text).map_err(|e| (1, format!("not a JSON draft: {e}")))?;
    match v {
        Value::Object(o) => Ok(o),
        _ => Err((1, "not a JSON draft: not an object".into())),
    }
}

fn draft_type(o: &Map<String, Value>) -> Res<&str> {
    match o.get("type").and_then(Value::as_str) {
        Some(t) if TYPES.contains(&t) => Ok(t),
        Some(t) => Err((
            1,
            format!("a {t} assertion: only {TYPES_TEXT} drafts are supported"),
        )),
        None => Err((1, "the draft has no type".into())),
    }
}

/// A string safe in a record: no tab or newline.
fn plain(v: &Value) -> Option<&str> {
    v.as_str().filter(|s| !s.contains(['\t', '\n', '\r']))
}

/// A scalar as the string snapd reads it: a string, or a JSON number or
/// truth value someone wrote in its place (`"revision": 3`).
fn as_text(v: &Value) -> Option<String> {
    match v {
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => plain(v).map(str::to_string),
    }
}

pub fn read(bytes: &[u8]) -> Res<String> {
    let o = parse_draft(bytes)?;
    let ty = draft_type(&o)?;
    let mut out = format!("t\t{ty}\n");
    let keys: Vec<&str> = primary_keys(ty)
        .iter()
        .filter(|k| **k != "series")
        .map(|k| o.get(*k).and_then(plain).unwrap_or(""))
        .collect();
    out += &format!(
        "o\t{}\t{ty}\t{}\t{}\n",
        if is_signed(bytes) { "signed" } else { "draft" },
        keys.join("/"),
        o.get("revision")
            .and_then(as_text)
            .unwrap_or_else(|| "0".into())
    );
    let raw = |path: &str, v: &Value| format!("x\t{path}\t{v}\n");
    for (k, v) in &o {
        if k == "type" {
            continue;
        }
        match (k.as_str(), v) {
            ("snaps" | "validation-sets", Value::Array(items))
                if !items.is_empty()
                    && items
                        .iter()
                        .all(|e| e.get("name").and_then(plain).is_some()) =>
            {
                let tag = if k == "snaps" { "s" } else { "v" };
                for e in items {
                    let name = e.get("name").and_then(plain).unwrap_or_default();
                    out += &format!("{tag}\t{name}\n");
                    for (f, fv) in e.as_object().into_iter().flatten() {
                        if f == "name" {
                            continue;
                        }
                        match as_text(fv) {
                            Some(s) => out += &format!("f\t{f}\t{s}\n"),
                            None => out += &raw(&format!("{k}[{name}].{f}"), fv),
                        }
                    }
                }
            }
            // an empty list has no items to give records: kept as it is
            // (`snaps: []` is what makes a classic model list its snaps)
            (_, Value::Array(items)) if items.is_empty() => out += &raw(k, v),
            (_, Value::Array(items)) if items.iter().all(|i| plain(i).is_some()) => {
                for i in items {
                    out += &format!("l\t{k}\t{}\n", plain(i).unwrap_or_default());
                }
            }
            // a header snapd reads: its string, whatever JSON type it
            // was written with; any other is kept as it is
            _ => match as_text(v).filter(|_| v.is_string() || header(ty, k).is_some()) {
                Some(s) => out += &format!("h\t{k}\t{s}\n"),
                None => out += &raw(k, v),
            },
        }
    }
    Ok(out)
}

/// A confdb-control's delegations (a draft or the signed assertion), one
/// `<operator>\t<view>\t<authentication>` line each, sorted: what `idiot vm
/// control` lists and compares.
pub fn triples(bytes: &[u8]) -> Res<String> {
    let o = parse_draft(bytes)?;
    if draft_type(&o)? != "confdb-control" {
        return Err((1, "not a confdb-control".into()));
    }
    let strs = |g: &Value, k: &str| -> Vec<String> {
        g.get(k)
            .and_then(Value::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut out: Vec<String> = Vec::new();
    for g in o
        .get("groups")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
    {
        for op in strs(g, "operators") {
            for v in strs(g, "views") {
                for a in strs(g, "authentications") {
                    out.push(format!("{op}\t{v}\t{a}\n"));
                }
            }
        }
    }
    out.sort();
    out.dedup();
    Ok(out.concat())
}

// ---- check ---------------------------------------------------------------

#[derive(Debug, PartialEq, Clone)]
pub struct Problem {
    pub error: bool,
    pub at: String,
    pub msg: String,
}

struct Report(Vec<Problem>);

impl Report {
    fn error(&mut self, at: &str, msg: impl Into<String>) {
        self.0.push(Problem {
            error: true,
            at: at.into(),
            msg: msg.into(),
        });
    }
    fn warning(&mut self, at: &str, msg: impl Into<String>) {
        self.0.push(Problem {
            error: false,
            at: at.into(),
            msg: msg.into(),
        });
    }
}

/// Every problem `draft check` reports for a draft (or signed assertion):
/// one at `-` when it can't be read as a draft at all.
pub fn problems(bytes: &[u8]) -> Vec<Problem> {
    match parse_draft(bytes).and_then(|o| check(&o)) {
        Ok(p) => p,
        Err((_, msg)) => vec![Problem {
            error: true,
            at: "-".into(),
            msg,
        }],
    }
}

/// The lines `draft check` prints: level, where, message, tab-separated;
/// a control character the draft put in either goes out as text.
fn check_lines(problems: &[Problem]) -> String {
    let mut out = String::new();
    for p in problems {
        out += &format!(
            "{}\t{}\t{}\n",
            if p.error { "error" } else { "warning" },
            idiot_ui::show_controls(&p.at),
            idiot_ui::show_controls(&p.msg.replace(['\t', '\n'], " "))
        );
    }
    out
}

fn check_cmd(bytes: &[u8]) -> u8 {
    let problems = problems(bytes);
    let out = check_lines(&problems);
    let _ = std::io::stdout().lock().write_all(out.as_bytes());
    u8::from(problems.iter().any(|p| p.error))
}

/// snapd's snap names: 2-40 of a-z, 0-9 and `-`, a letter somewhere, no
/// leading, trailing or double `-` (snap/naming/validate.go).
pub fn valid_snap_name(n: &str) -> bool {
    (2..=40).contains(&n.len())
        && n.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
        && n.bytes().any(|b| b.is_ascii_lowercase())
        && !n.starts_with('-')
        && !n.ends_with('-')
        && !n.contains("--")
}

fn valid_snap_id(s: &str) -> bool {
    s.len() == 32 && s.bytes().all(|b| b.is_ascii_alphanumeric())
}

/// `^[a-zA-Z0-9](?:-?[a-zA-Z0-9])*$` (or lowercase only).
fn dashed_name(s: &str, upper: bool) -> bool {
    let ok =
        |b: u8| b.is_ascii_digit() || b.is_ascii_lowercase() || (upper && b.is_ascii_uppercase());
    !s.is_empty()
        && !s.starts_with('-')
        && !s.ends_with('-')
        && !s.contains("--")
        && s.bytes().all(|b| ok(b) || b == b'-')
}

fn valid_username(s: &str) -> bool {
    let mut b = s.bytes();
    b.next()
        .is_some_and(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        && b.all(|c| {
            c.is_ascii_lowercase() || c.is_ascii_digit() || matches!(c, b'-' | b'.' | b'_')
        })
}

const RISKS: &[&str] = &["stable", "candidate", "beta", "edge"];

/// Whether a channel names a track, as snapd's channel.ParseVerbatim
/// reads it: `risk`, `risk/branch` don't; `track`, `track/risk`,
/// `track/risk/branch` do. Err for a malformed channel.
pub fn channel_has_track(ch: &str) -> Result<bool, String> {
    let parts: Vec<&str> = ch.split('/').collect();
    if parts.iter().any(|p| p.is_empty()) {
        return Err(format!("'{ch}' isn't a channel"));
    }
    match parts.as_slice() {
        [one] => Ok(!RISKS.contains(one)),
        [a, b] if RISKS.contains(a) => {
            let _ = b;
            Ok(false)
        }
        [_, b] if RISKS.contains(b) => Ok(true),
        [_, b] => Err(format!(
            "'{b}' in '{ch}' isn't a risk (stable, candidate, beta, edge)"
        )),
        [_, b, _] if RISKS.contains(b) => Ok(true),
        _ => Err(format!("'{ch}' isn't a channel")),
    }
}

/// RFC 3339 to Unix seconds.
pub fn rfc3339(s: &str) -> Option<i64> {
    let b = s.as_bytes();
    if b.len() < 20
        || b[4] != b'-'
        || b[7] != b'-'
        || !matches!(b[10], b'T' | b't')
        || b[13] != b':'
        || b[16] != b':'
    {
        return None;
    }
    let num = |r: std::ops::Range<usize>| -> Option<i64> {
        let t = s.get(r)?;
        t.bytes()
            .all(|c| c.is_ascii_digit())
            .then(|| t.parse().ok())?
    };
    let (y, mo, d, h, mi, se) = (
        num(0..4)?,
        num(5..7)?,
        num(8..10)?,
        num(11..13)?,
        num(14..16)?,
        num(17..19)?,
    );
    if !(1..=12).contains(&mo) || !(1..=31).contains(&d) || h > 23 || mi > 59 || se > 60 {
        return None;
    }
    let mut rest = &s[19..];
    if let Some(r) = rest.strip_prefix('.') {
        let n = r.bytes().take_while(u8::is_ascii_digit).count();
        if n == 0 {
            return None;
        }
        rest = &r[n..];
    }
    let off = match rest {
        "Z" | "z" => 0,
        _ => {
            let rb = rest.as_bytes();
            if rb.len() != 6 || !matches!(rb[0], b'+' | b'-') || rb[3] != b':' {
                return None;
            }
            let oh: i64 = rest.get(1..3)?.parse().ok()?;
            let om: i64 = rest.get(4..6)?.parse().ok()?;
            let o = oh * 3600 + om * 60;
            if rb[0] == b'-' {
                -o
            } else {
                o
            }
        }
    };
    // days from civil (Howard Hinnant)
    let (y2, m2) = if mo <= 2 {
        (y - 1, mo + 9)
    } else {
        (y, mo - 3)
    };
    let era = y2.div_euclid(400);
    let yoe = y2 - era * 400;
    let doy = (153 * m2 + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146097 + doe - 719468;
    Some(days * 86400 + h * 3600 + mi * 60 + se - off)
}

/// The same instant one year later in the calendar (Go's AddDate(1,0,0)).
fn year_later(s: &str) -> Option<i64> {
    let y: i64 = s.get(0..4)?.parse().ok()?;
    let mut t = format!("{:04}{}", y + 1, &s[4..]);
    // 29 February plus a year is 1 March, as in Go
    if &t[5..10] == "02-29" {
        t.replace_range(5..10, "03-01");
    }
    rfc3339(&t)
}

/// A length: a whole number then `m`, `h`, `d` or `w` (`90m`, `8h`,
/// `3d`, `2w`), optionally negative; in seconds.
pub fn parse_length(s: &str) -> Option<i64> {
    let (neg, s) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s),
    };
    let unit = match s.as_bytes().last()? {
        b'm' => 60,
        b'h' => 3600,
        b'd' => 86400,
        b'w' => 7 * 86400,
        _ => return None,
    };
    let n = &s[..s.len() - 1];
    if n.is_empty() || !n.bytes().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let v = n.parse::<i64>().ok()?.checked_mul(unit)?;
    Some(if neg { -v } else { v })
}

/// A date (`YYYY-MM-DD`, midnight UTC) or an RFC 3339 time, in Unix
/// seconds.
pub fn parse_when(s: &str) -> Option<i64> {
    if s.len() == 10 {
        let t = rfc3339(&format!("{s}T00:00:00Z"))?;
        // refuse 2026-02-31 and the like: it must format back the same
        return (fmt_rfc3339(t).get(0..10) == Some(s)).then_some(t);
    }
    rfc3339(s)
}

/// Unix seconds as RFC 3339 UTC (`2026-12-03T10:00:00Z`).
pub fn fmt_rfc3339(t: i64) -> String {
    let (days, secs) = (t.div_euclid(86400), t.rem_euclid(86400));
    // civil from days (Howard Hinnant)
    let z = days + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + i64::from(m <= 2);
    format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}Z",
        secs / 3600,
        secs % 3600 / 60,
        secs % 60
    )
}

/// Unix seconds for a person: `Fri 4 Dec 2026, 09:00 UTC`, with `:ss`
/// only when the seconds aren't zero.
pub fn fmt_human(t: i64) -> String {
    const DAYS: [&str; 7] = ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"];
    const MONTHS: [&str; 12] = [
        "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
    ];
    let r = fmt_rfc3339(t);
    let (y, m, d) = (&r[0..4], &r[5..7], &r[8..10]);
    let (hh, mm, ss) = (&r[11..13], &r[14..16], &r[17..19]);
    let wd = DAYS[t.div_euclid(86400).rem_euclid(7) as usize];
    let mon = MONTHS[m.parse::<usize>().unwrap_or(1) - 1];
    let day = d.trim_start_matches('0');
    let secs = if ss == "00" {
        String::new()
    } else {
        format!(":{ss}")
    };
    format!("{wd} {day} {mon} {y}, {hh}:{mm}{secs} UTC")
}

/// `fmt_human` for a narrow row: no weekday or comma (`4 Dec 2026 09:00 UTC`).
pub fn fmt_human_short(t: i64) -> String {
    let h = fmt_human(t);
    let rest = h.split_once(' ').map_or(h.as_str(), |(_, r)| r);
    rest.replacen(", ", " ", 1)
}

/// A span in the largest whole unit that divides it evenly (`1 day`,
/// `36 hours`, `90 minutes`); seconds round down to minutes.
pub fn human_span(secs: i64) -> String {
    let m = secs.abs() / 60;
    let (n, unit) = if m == 0 {
        (0, "minute")
    } else if m % (7 * 1440) == 0 {
        (m / (7 * 1440), "week")
    } else if m % 1440 == 0 {
        (m / 1440, "day")
    } else if m % 60 == 0 {
        (m / 60, "hour")
    } else {
        (m, "minute")
    };
    format!("{n} {unit}{}", if n == 1 { "" } else { "s" })
}

pub const WHEN_HELP: &str = "expected a length (8h, 3d, 2w), a date or an RFC 3339 time";

/// The current time in Unix seconds.
pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0)
}

/// `draft time <since|now> <value>`: a length after since, or a date or
/// time as given, as RFC 3339 UTC.
fn time_cmd(since: &str, v: &str) -> Res<String> {
    let base = if since == "now" {
        now()
    } else {
        parse_when(since).ok_or((1, format!("'{since}' isn't a date or an RFC 3339 time")))?
    };
    let t = match parse_length(v) {
        Some(l) => base + l,
        None => parse_when(v).ok_or((1, format!("{WHEN_HELP}, not '{v}'")))?,
    };
    Ok(format!("{}\n", fmt_rfc3339(t)))
}

fn valid_email(s: &str) -> bool {
    let addr = match (s.find('<'), s.strip_suffix('>')) {
        (Some(i), Some(_)) => &s[i + 1..s.len() - 1],
        _ => s,
    };
    let Some((local, domain)) = addr.rsplit_once('@') else {
        return false;
    };
    !local.is_empty()
        && !domain.is_empty()
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains("..")
        && !addr
            .chars()
            .any(|c| c.is_whitespace() || matches!(c, '<' | '>' | ',' | ';'))
}

/// crypt(3): `$id$salt$hash` or `$id$rounds=N$salt$hash`, id ≥ 6.
pub fn check_password(pw: &str) -> Result<(), String> {
    let l: Vec<&str> = pw.splitn(5, '$').collect();
    if (l.len() != 4 && l.len() != 5) || !l[0].is_empty() {
        return Err("must be a crypt(3) hash ($<id>$<salt>$<hash>) of type 6 or higher".into());
    }
    let (id, rounds, salt, hash) = if l.len() == 4 {
        if l[2].starts_with("rounds=") {
            return Err("is missing its hash field".into());
        }
        (l[1], "", l[2], l[3])
    } else {
        (l[1], l[2], l[3], l[4])
    };
    match id.parse::<u32>() {
        Ok(n) if n >= 6 => {}
        Ok(_) => return Err("must be a crypt(3) hash of type 6 (sha512crypt) or higher".into()),
        Err(_) => {
            return Err("must be a crypt(3) hash ($<id>$<salt>$<hash>) of type 6 or higher".into())
        }
    }
    if let Some(r) = rounds.strip_prefix("rounds=") {
        match r.parse::<u64>() {
            Ok(n) if (5000..=999_999_999).contains(&n) => {}
            _ => return Err(format!("has rounds={r}, outside 5000-999999999")),
        }
    }
    let cs = |s: &str| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'/')
    };
    if !cs(salt) {
        return Err("has characters a crypt(3) salt can't hold".into());
    }
    if !cs(hash) {
        return Err("has characters a crypt(3) hash can't hold".into());
    }
    Ok(())
}

fn non_strings(v: &Value, at: &str, r: &mut Report) {
    match v {
        Value::String(_) => {}
        Value::Array(a) => {
            for (i, item) in a.iter().enumerate() {
                let name = item.get("name").and_then(Value::as_str);
                let at = match name {
                    Some(n) => format!("{at}[{n}]"),
                    None => format!("{at}[{i}]"),
                };
                non_strings(item, &at, r);
            }
        }
        Value::Object(o) => {
            for (k, item) in o {
                non_strings(item, &format!("{at}.{k}"), r);
            }
        }
        Value::Null => r.error(at, "is null: give a string, or leave it out"),
        other => r.error(
            at,
            format!("must be a string (\"{other}\"), as snap sign expects"),
        ),
    }
}

fn s<'a>(o: &'a Map<String, Value>, k: &str) -> Option<&'a str> {
    o.get(k).and_then(Value::as_str)
}

fn need(o: &Map<String, Value>, k: &str, r: &mut Report) -> Option<String> {
    match o.get(k) {
        None => {
            r.error(k, "is required");
            None
        }
        Some(Value::String(v)) if v.is_empty() => {
            r.error(k, "is empty");
            None
        }
        Some(Value::String(v)) => Some(v.clone()),
        Some(_) => None, // reported as a non-string
    }
}

fn int_header(o: &Map<String, Value>, k: &str, r: &mut Report) -> Option<i64> {
    let v = s(o, k)?;
    match v.parse::<i64>() {
        Ok(n) if v.bytes().all(|b| b.is_ascii_digit()) => Some(n),
        _ => {
            r.error(k, format!("must be a whole number, not '{v}'"));
            None
        }
    }
}

fn str_list(o: &Map<String, Value>, k: &str, r: &mut Report) -> Vec<String> {
    match o.get(k) {
        None => Vec::new(),
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|v| v.as_str().map(String::from))
            .collect(),
        Some(_) => {
            r.error(k, "must be a list");
            Vec::new()
        }
    }
}

fn time_header(o: &Map<String, Value>, k: &str, r: &mut Report) -> Option<i64> {
    let v = need(o, k, r)?;
    let t = rfc3339(&v);
    if t.is_none() {
        r.error(
            k,
            format!("must be an RFC 3339 time (e.g. 2026-11-27T10:00:00Z), not '{v}'"),
        );
    }
    t
}

pub fn check(o: &Map<String, Value>) -> Res<Vec<Problem>> {
    let ty = draft_type(o)?;
    let mut r = Report(Vec::new());
    for (k, v) in o {
        // a confdb schema's storage is snapd's schema: any JSON
        if ty == "confdb-schema" && k == "storage" {
            continue;
        }
        non_strings(v, k, &mut r);
    }
    // a confdb-control is signed by the device, with no authority-id
    if ty != "confdb-control" {
        need(o, "authority-id", &mut r);
    }
    only_series(o, &mut r);
    if o.contains_key("format") {
        // snap sign refuses a format above the highest it knows for the
        // type (asserts/asserts.go:289, 1282-1284)
        let max = max_format(ty);
        if int_header(o, "format", &mut r).is_some_and(|f| f > max) {
            r.error(
                "format",
                format!("can be at most {max} for a {ty}: the highest snapd knows"),
            );
        }
    }
    // a header snapd reads as a string can't be a list or a map
    // (asserts/headers.go checkNotEmptyString and friends)
    for h in headers(ty) {
        let scalar = matches!(
            h.kind,
            HKind::Str | HKind::Int | HKind::Bool | HKind::Choice(_) | HKind::Account | HKind::Time
        );
        if scalar && matches!(o.get(h.name), Some(Value::Array(_) | Value::Object(_))) {
            r.error(h.name, "must be a string, not a list or a map");
        }
    }
    if o.contains_key("revision") {
        int_header(o, "revision", &mut r);
    }
    match ty {
        "model" => check_model(o, &mut r),
        "system-user" => check_system_user(o, &mut r),
        "confdb-schema" => check_confdb_schema(o, &mut r),
        "confdb-control" => check_confdb_control(o, &mut r),
        _ => check_validation_set(o, &mut r),
    }
    Ok(r.0)
}

/// The highest format snapd knows for a type (asserts/asserts.go:285-292):
/// 2 for a system-user, 0 for the others idiot writes.
pub fn max_format(ty: &str) -> i64 {
    match ty {
        "system-user" => 2,
        _ => 0,
    }
}

/// A mode's name, as snapd's validSnapMode has it (asserts/model.go:185).
fn valid_mode(m: &str) -> bool {
    m.len() >= 2
        && m.as_bytes()[0].is_ascii_lowercase()
        && m.bytes().all(|b| b.is_ascii_lowercase() || b == b'-')
}

/// An old-format model's gadget or kernel: a snap name, or name=track
/// (asserts/model.go:413-447).
fn check_snap_with_track(o: &Map<String, Value>, h: &str, r: &mut Report) {
    let Some(v) = s(o, h) else { return };
    let (name, track) = match v.split_once('=') {
        Some((n, t)) => (n, Some(t)),
        None => (v, None),
    };
    if !valid_snap_name(name) {
        r.error(h, format!("'{name}' isn't a snap name"));
    }
    match track {
        Some(t) if t.contains('/') => r.error(
            h,
            format!("takes a track alone after '=' (e.g. {name}=18), not '{t}'"),
        ),
        Some(t) if ["stable", "candidate", "beta", "edge", ""].contains(&t) => r.error(
            h,
            format!("takes a track after '=' (e.g. {name}=18), not '{t}'"),
        ),
        _ => {}
    }
}

/// An old-format model's required-snaps: snap names
/// (asserts/model.go:1172-1182).
fn check_required_snaps(o: &Map<String, Value>, r: &mut Report) {
    if !o.contains_key("required-snaps") {
        return;
    }
    for n in str_list(o, "required-snaps", r) {
        if !valid_snap_name(&n) {
            r.error("required-snaps", format!("'{n}' isn't a snap name"));
        }
    }
}

/// A model snap's modes: a list of mode names (asserts/model.go:200-218).
/// Those the snap is in, for its components: run alone when none are given.
fn snap_modes(e: &Map<String, Value>, at: &str, r: &mut Report) -> Vec<String> {
    let modes = match e.get("modes") {
        None => Vec::new(),
        Some(Value::Array(a)) => a
            .iter()
            .filter_map(|v| v.as_str().map(String::from))
            .collect(),
        Some(_) => {
            r.error(at, "must be a list of modes");
            Vec::new()
        }
    };
    for m in &modes {
        if !valid_mode(m) {
            r.error(
                at,
                format!("'{m}' isn't a mode: lowercase letters and '-' (e.g. run, ephemeral)"),
            );
        }
    }
    if modes.is_empty() {
        vec!["run".into()]
    } else {
        modes
    }
}

/// A model snap's components (asserts/model.go:341-409): each a presence,
/// or a map of presence and modes within the snap's own modes.
fn check_model_components(snap: &str, c: &Value, modes: &[String], r: &mut Report) {
    let Some(map) = c.as_object() else {
        r.error(
            &format!("snaps[{snap}].components"),
            "must be a map of components",
        );
        return;
    };
    for (name, comp) in map {
        let at = format!("snaps[{snap}].components.{name}");
        if !valid_snap_name(name) {
            r.error(&at, format!("'{name}' isn't a component name"));
        }
        let presence = match comp {
            Value::String(p) => Some(p.as_str()),
            Value::Object(f) => {
                for k in f.keys() {
                    if k != "presence" && k != "modes" {
                        r.error(
                            &format!("{at}.{k}"),
                            "isn't a key of a component: presence and modes are",
                        );
                    }
                }
                if f.contains_key("modes") {
                    let mat = format!("{at}.modes");
                    for m in snap_modes(f, &mat, r) {
                        if !modes.contains(&m) {
                            r.error(
                                &mat,
                                format!("'{m}' isn't one of {snap}'s modes ({})", modes.join(", ")),
                            );
                        }
                    }
                }
                if !f.contains_key("presence") {
                    r.error(
                        &format!("{at}.presence"),
                        "is required (required or optional)",
                    );
                }
                s(f, "presence")
            }
            _ => {
                r.error(&at, "must be a presence or a map of presence and modes");
                continue;
            }
        };
        if let Some(p) = presence {
            if p != "required" && p != "optional" {
                r.error(
                    &format!("{at}.presence"),
                    format!("must be required or optional, not '{p}'"),
                );
            }
        }
    }
}

/// `series` is 16 in every assertion that has one (a system-user's is the
/// list holding it): the only series there is. Whether it is there at all
/// is each type's own rule.
fn only_series(o: &Map<String, Value>, r: &mut Report) {
    let ok = match o.get("series") {
        None => true,
        Some(Value::String(s)) => s == "16",
        Some(Value::Array(a)) => a.len() == 1 && a[0].as_str() == Some("16"),
        // not a string or a list: said by the type's rules
        Some(_) => true,
    };
    if !ok {
        r.error("series", "must be 16: the only series there is");
    }
}

/// An authority-id that isn't the type's account (`what`: brand or
/// account): a warning. snapd refuses to sign one today, which is its
/// rule to keep or change; an empty one is an error already.
fn other_authority(o: &Map<String, Value>, what: &str, acct: Option<&str>, r: &mut Report) {
    if let (Some(a), Some(b)) = (s(o, "authority-id"), acct) {
        if !a.is_empty() && a != b {
            r.warning(
                "authority-id",
                format!("isn't the {what} ('{a}' isn't '{b}'): snapd refuses to sign one today"),
            );
        }
    }
}

fn check_model(o: &Map<String, Value>, r: &mut Report) {
    need(o, "series", r);
    let brand = need(o, "brand-id", r);
    other_authority(o, "brand", brand.as_deref(), r);
    if let Some(m) = need(o, "model", r) {
        if m.bytes().any(|b| b.is_ascii_uppercase()) {
            r.error("model", "can't hold uppercase letters");
        } else if !dashed_name(&m, true) {
            r.error(
                "model",
                format!("'{m}' isn't a model name: letters and digits, single '-' between them"),
            );
        }
    }
    time_header(o, "timestamp", r);
    let classic = s(o, "classic") == Some("true");
    if let Some(c) = s(o, "classic") {
        if c != "true" && c != "false" {
            r.error("classic", "must be 'true' or 'false'");
        }
    }
    // distribution: an os-release ID, in a classic model with snaps only
    match (classic && o.contains_key("snaps"), s(o, "distribution")) {
        (true, None) | (true, Some("")) => r.error(
            "distribution",
            "is required in a classic model (an os-release ID, e.g. ubuntu)",
        ),
        (true, Some(d))
            if !d
                .bytes()
                .all(|b| matches!(b, b'a'..=b'z' | b'0'..=b'9' | b'.' | b'_' | b'-')) =>
        {
            r.error(
                "distribution",
                format!(
                    "'{d}' isn't an os-release ID: lowercase letters, digits, '.', '_' and '-'"
                ),
            )
        }
        (false, Some(_)) => r.error(
            "distribution",
            "is only for a classic model with the extended snaps header",
        ),
        _ => {}
    }
    check_authorities(o, r);
    let Some(snaps) = o.get("snaps") else {
        // classic and pre-UC20 models: the old headers
        for h in ["grade", "storage-safety"] {
            if o.contains_key(h) {
                r.error(h, "needs the extended snaps header");
            }
        }
        if classic {
            for h in ["kernel", "base"] {
                if o.contains_key(h) {
                    r.error(
                        h,
                        "can't be given in a classic model without the extended snaps header",
                    );
                }
            }
        } else {
            for h in ["architecture", "gadget", "kernel"] {
                need(o, h, r);
            }
        }
        for h in ["gadget", "kernel"] {
            check_snap_with_track(o, h, r);
        }
        check_required_snaps(o, r);
        return;
    };
    for h in ["gadget", "kernel", "required-snaps"] {
        if o.contains_key(h) {
            r.error(
                h,
                "can't be given with the snaps header: list the snap in snaps instead",
            );
        }
    }
    need(o, "architecture", r);
    let base = need(o, "base", r).unwrap_or_default();
    if !base.is_empty() && !valid_snap_name(&base) {
        r.error("base", format!("'{base}' isn't a snap name"));
    }
    let grade = s(o, "grade").unwrap_or("signed");
    // snapd completes a base that has no snaps entry only when it knows
    // the base's snap ID; any other needs its entry, unless the grade is
    // dangerous (asserts/model.go:1143-1151)
    let listed = snaps.as_array().is_some_and(|l| {
        l.iter()
            .any(|e| e.get("name").and_then(Value::as_str) == Some(&base))
    });
    if valid_snap_name(&base)
        && !WELL_KNOWN_BASES.contains(&base.as_str())
        && !listed
        && grade != "dangerous"
    {
        r.error(
            "base",
            format!("'{base}' isn't a base snapd knows by itself: the model needs a snap entry for it, of type base"),
        );
    }
    if !["dangerous", "signed", "secured"].contains(&grade) {
        r.error(
            "grade",
            format!("must be dangerous, signed or secured, not '{grade}'"),
        );
    }
    if let Some(ss) = s(o, "storage-safety") {
        if !["encrypted", "prefer-encrypted", "prefer-unencrypted"].contains(&ss) {
            r.error(
                "storage-safety",
                format!("must be encrypted, prefer-encrypted or prefer-unencrypted, not '{ss}'"),
            );
        } else if grade == "secured" && ss != "encrypted" {
            r.error(
                "storage-safety",
                "can only be 'encrypted' in a secured model",
            );
        }
    }
    let Some(list) = snaps.as_array() else {
        r.error("snaps", "must be a list of snaps");
        return;
    };
    let (mut gadgets, mut kernels, mut snapds) = (Vec::new(), Vec::new(), Vec::new());
    let mut names: Vec<String> = Vec::new();
    let mut ids: Vec<(String, String)> = Vec::new();
    for (i, e) in list.iter().enumerate() {
        let Some(e) = e.as_object() else {
            r.error(&format!("snaps[{i}]"), "must be a snap entry (an object)");
            continue;
        };
        let Some(name) = s(e, "name").filter(|n| !n.is_empty()) else {
            r.error(&format!("snaps[{i}]"), "has no name");
            continue;
        };
        let at = |f: &str| format!("snaps[{name}].{f}");
        if !valid_snap_name(name) {
            r.error(
                &format!("snaps[{name}]"),
                format!("'{name}' isn't a snap name"),
            );
        }
        if names.iter().any(|n| n == name) {
            r.error(&format!("snaps[{name}]"), "is listed twice");
        }
        names.push(name.into());
        match s(e, "id") {
            Some(id) if !valid_snap_id(id) => r.error(
                &at("id"),
                format!("'{id}' isn't a snap ID (32 letters and digits)"),
            ),
            Some(id) => {
                if let Some((other, _)) = ids.iter().find(|(_, i)| i == id) {
                    r.error(&at("id"), format!("is also the ID of {other}"));
                }
                ids.push((name.into(), id.into()));
            }
            None if !e.contains_key("id") && grade != "dangerous" => {
                r.error(&at("id"), format!("is mandatory in a {grade} model (only dangerous models may list a snap without one)"));
            }
            None => {}
        }
        let ty = s(e, "type").unwrap_or("app");
        if !["app", "base", "gadget", "kernel", "core", "snapd"].contains(&ty) {
            r.error(
                &at("type"),
                format!("must be app, base, gadget, kernel, core or snapd, not '{ty}'"),
            );
        }
        match ty {
            "gadget" => gadgets.push(name.to_string()),
            "kernel" => kernels.push(name.to_string()),
            "snapd" => snapds.push(name.to_string()),
            _ => {}
        }
        if name == base && ty != "base" {
            r.error(
                &at("type"),
                format!("must be 'base' for the model's base, not '{ty}'"),
            );
        }
        let essential = matches!(ty, "snapd" | "kernel" | "gadget") || name == base;
        match s(e, "presence") {
            Some(_) if essential => r.error(
                &at("presence"),
                "can't be given for an essential snap (snapd, kernel, gadget or the base)",
            ),
            Some(p) if p != "required" && p != "optional" => r.error(
                &at("presence"),
                format!("must be required or optional, not '{p}'"),
            ),
            _ => {}
        }
        let modes = snap_modes(e, &at("modes"), r);
        if e.contains_key("modes") && essential {
            r.error(
                &at("modes"),
                "can't be given for an essential snap: it is in every mode",
            );
        }
        if let Some(ch) = s(e, "default-channel") {
            match channel_has_track(ch) {
                Ok(true) => {}
                Ok(false) => r.error(
                    &at("default-channel"),
                    format!("must give a track ('{ch}' has none: e.g. latest/{ch}, or 24/{ch} for a UC24 gadget or kernel)"),
                ),
                Err(m) => r.error(&at("default-channel"), m),
            }
        }
        // asserts/model.go:293-306
        match s(e, "classic") {
            Some("true") => {
                if !classic {
                    r.error(
                        &at("classic"),
                        "only a classic model can have classic snaps",
                    );
                } else if ty != "app" {
                    r.error(&at("classic"), "only an app snap can be classic");
                } else if modes != ["run"] {
                    r.error(&at("classic"), "a classic snap is in run mode alone");
                }
            }
            Some("false") | None => {}
            Some(c) => r.error(
                &at("classic"),
                format!("must be 'true' or 'false', not '{c}'"),
            ),
        }
        if let Some(c) = e.get("components") {
            let modes = if essential {
                vec!["run".to_string(), "ephemeral".to_string()]
            } else {
                modes
            };
            check_model_components(name, c, &modes, r);
        }
    }
    if classic && !kernels.is_empty() && gadgets.is_empty() {
        r.error(
            "snaps",
            "a classic model can list a kernel only with a gadget",
        );
    }
    if !classic {
        if gadgets.is_empty() {
            r.error(
                "snaps",
                "must list the model's gadget (a snap of type gadget)",
            );
        }
        if kernels.is_empty() {
            r.error(
                "snaps",
                "must list the model's kernel (a snap of type kernel)",
            );
        }
    }
    for (kind, l) in [
        ("gadget", &gadgets),
        ("kernel", &kernels),
        ("snapd", &snapds),
    ] {
        if l.len() > 1 {
            r.error(
                "snaps",
                format!("lists more than one {kind}: {}", l.join(", ")),
            );
        }
    }
    if let Some(vs) = o.get("validation-sets") {
        check_model_validation_sets(vs, brand.as_deref().unwrap_or_default(), r);
    }
}

/// Who else may sign for a model's devices, in either format
/// (asserts/model.go:831-872): a list of account IDs, or for system
/// users alone the string `*`. Never `*` inside a list.
fn check_authorities(o: &Map<String, Value>, r: &mut Report) {
    for h in [
        "serial-authority",
        "system-user-authority",
        "preseed-authority",
    ] {
        let any = h == "system-user-authority";
        let what = if any {
            "must be '*' or a list of account IDs"
        } else {
            "must be a list of account IDs"
        };
        match o.get(h) {
            None => {}
            Some(Value::String(v)) if any && v == "*" => {}
            Some(Value::Array(l)) => {
                for a in l.iter().filter_map(Value::as_str) {
                    if a == "*" && any {
                        r.error(
                            h,
                            "'*' is the whole value (\"*\"), not an entry of the list",
                        );
                    } else if a == "*" {
                        r.error(
                            h,
                            "can't be any account ('*'): only system-user-authority can",
                        );
                    } else if !confdb_account(a) {
                        r.error(h, format!("'{a}' isn't an account ID"));
                    }
                }
            }
            Some(_) => r.error(h, what),
        }
    }
}

fn check_model_validation_sets(vs: &Value, brand: &str, r: &mut Report) {
    let Some(list) = vs.as_array() else {
        r.error("validation-sets", "must be a list of validation sets");
        return;
    };
    let mut seen = Vec::new();
    for (i, e) in list.iter().enumerate() {
        let Some(e) = e.as_object() else {
            r.error(&format!("validation-sets[{i}]"), "must be an object");
            continue;
        };
        let name = s(e, "name").unwrap_or_default();
        let at = |f: &str| {
            format!(
                "validation-sets[{}].{f}",
                if name.is_empty() {
                    i.to_string()
                } else {
                    name.to_string()
                }
            )
        };
        if name.is_empty() {
            r.error(&at("name"), "is required");
        } else if !dashed_name(name, false) {
            r.error(&at("name"), format!("'{name}' isn't a validation set name"));
        }
        // left out, it is the brand's (asserts/model.go:874-885)
        let acct = match s(e, "account-id") {
            Some("") => {
                r.error(
                    &at("account-id"),
                    "is empty: leave it out for the brand's own",
                );
                brand
            }
            Some(a) => a,
            None => brand,
        };
        let key = format!("{acct}/{name}");
        if seen.contains(&key) {
            r.error(&at("name"), format!("{key} is listed twice"));
        }
        seen.push(key);
        if let Some(seq) = s(e, "sequence") {
            if seq.parse::<u64>().map_or(true, |n| n == 0) {
                r.error(
                    &at("sequence"),
                    format!(
                        "must be a number above 0, or left out to track the latest, not '{seq}'"
                    ),
                );
            }
        }
        match s(e, "mode") {
            Some("enforce" | "prefer-enforce") => {}
            Some(m) => r.error(
                &at("mode"),
                format!("must be enforce or prefer-enforce, not '{m}'"),
            ),
            None => r.error(&at("mode"), "is required (enforce or prefer-enforce)"),
        }
    }
}

fn check_system_user(o: &Map<String, Value>, r: &mut Report) {
    // another account may sign a brand's system-user: the model's
    // system-user-authority says which (asserts/system_user.go:250-252)
    need(o, "brand-id", r);
    if let Some(e) = need(o, "email", r) {
        if !valid_email(&e) {
            r.error("email", format!("'{e}' isn't an RFC 5322 email address"));
        }
    }
    str_list(o, "series", r);
    let models = str_list(o, "models", r);
    let serials = str_list(o, "serials", r);
    let format = s(o, "format")
        .and_then(|f| f.parse::<u32>().ok())
        .unwrap_or(0);
    // the format a header needs, as the table has it
    let needs = |h: &str| header("system-user", h).map_or(0, |h| u32::from(h.format));
    if !serials.is_empty() {
        if format < needs("serials") {
            r.error(
                "format",
                format!("must be at least {} with serials", needs("serials")),
            );
        }
        if models.len() != 1 {
            r.error("serials", "needs exactly one model in models");
        }
    }
    if let Some(u) = need(o, "username", r) {
        if !valid_username(&u) {
            r.error("username", format!("'{u}' isn't a username: a lowercase letter or digit, then lowercase letters, digits, '-', '.' or '_'"));
        }
    }
    let pw = s(o, "password").unwrap_or_default();
    if !pw.is_empty() {
        if let Err(m) = check_password(pw) {
            r.error("password", m);
        }
    }
    if let Some(f) = s(o, "force-password-change") {
        if f != "true" && f != "false" {
            r.error("force-password-change", "must be 'true' or 'false'");
        } else if f == "true" && pw.is_empty() {
            r.error("force-password-change", "needs a password");
        }
    }
    let keys = str_list(o, "ssh-keys", r);
    if keys.is_empty() && pw.is_empty() {
        r.warning(
            "ssh-keys",
            "no SSH keys and no password: the user can't log in",
        );
    }
    let since = time_header(o, "since", r);
    let until = time_header(o, "until", r);
    if let (Some(a), Some(b)) = (since, until) {
        if b < a {
            r.error("until", "can't be before since");
        } else if models.is_empty() && s(o, "since").and_then(year_later).is_some_and(|y| b > y) {
            r.error(
                "until",
                "can be at most 365 days after since when no models are given",
            );
        }
    }
    if let Some(p) = s(o, "user-presence") {
        if format < needs("user-presence") {
            r.error(
                "format",
                format!(
                    "must be at least {} with user-presence",
                    needs("user-presence")
                ),
            );
        }
        if p != "until-expiration" {
            r.error(
                "user-presence",
                format!("can only be until-expiration, not '{p}'"),
            );
        }
    }
}

/// snapd's confdb subkeys, names and view names: `[a-z](?:-?[a-z0-9])*`
/// (confdb/confdb.go subkeyRegex).
fn confdb_name(s: &str) -> bool {
    s.as_bytes().first().is_some_and(u8::is_ascii_lowercase) && dashed_name(s, false)
}

/// A confdb schema's structure, as snapd's assembleConfdbSchema and
/// NewSchema check it (asserts/confdb.go, confdb/confdb.go); storage types
/// and paths are left to snap sign.
fn check_confdb_schema(o: &Map<String, Value>, r: &mut Report) {
    let acct = need(o, "account-id", r);
    other_authority(o, "account", acct.as_deref(), r);
    if let Some(n) = need(o, "name", r) {
        if !confdb_name(&n) {
            r.error("name", format!("'{n}' isn't a confdb schema name: lowercase letters and digits, single '-' between them, starting with a letter"));
        }
    }
    time_header(o, "timestamp", r);
    match o.get("views") {
        None => r.error("views", "is required: at least one view"),
        Some(Value::Object(views)) if views.is_empty() => {
            r.error("views", "needs at least one view")
        }
        Some(Value::Object(views)) => {
            for (name, view) in views {
                let at = format!("views.{name}");
                if !confdb_name(name) {
                    r.error(&at, format!("'{name}' isn't a view name: lowercase letters and digits, single '-' between them, starting with a letter"));
                }
                let Some(v) = view.as_object() else {
                    r.error(&at, "must be an object with rules");
                    continue;
                };
                match v.get("rules") {
                    Some(Value::Array(rules)) if !rules.is_empty() => {
                        confdb_rules(rules, &format!("{at}.rules"), false, r)
                    }
                    _ => r.error(&format!("{at}.rules"), "must be a non-empty list of rules"),
                }
            }
        }
        Some(_) => r.error("views", "must be an object of views"),
    }
    match o.get("storage") {
        None => r.error(
            "storage",
            "is required: the storage schema (the signed body's \"storage\")",
        ),
        Some(Value::Object(st)) if st.contains_key("schema") => {}
        Some(Value::Object(_)) => r.error("storage", "needs a \"schema\" entry"),
        Some(_) => r.error("storage", "must be an object with a \"schema\" entry"),
    }
}

/// snapd's account IDs for confdb (confdb/confdb_control.go
/// validAccountID): 32 letters and digits, or 2-28 of a-z, 0-9 and `-`.
fn confdb_account(s: &str) -> bool {
    (s.len() == 32 && s.bytes().all(|b| b.is_ascii_alphanumeric()))
        || ((2..=28).contains(&s.len())
            && s.bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-'))
}

/// A confdb-control (asserts/confdb.go assembleConfdbControl,
/// confdb/confdb_control.go): the device, and groups of operators, views
/// and authentications.
fn check_confdb_control(o: &Map<String, Value>, r: &mut Report) {
    if o.contains_key("authority-id") {
        r.error(
            "authority-id",
            "a confdb-control has none: the device signs it with its own key",
        );
    }
    if let Some(b) = need(o, "brand-id", r) {
        if !confdb_account(&b) {
            r.error("brand-id", format!("'{b}' isn't an account ID"));
        }
    }
    // asserts/confdb.go:186
    if let Some(m) = need(o, "model", r) {
        if !dashed_name(&m, true) {
            r.error(
                "model",
                format!("'{m}' isn't a model name: letters and digits, single '-' between them"),
            );
        }
    }
    if let Some(sn) = need(o, "serial", r) {
        let ok = sn.as_bytes().first().is_some_and(u8::is_ascii_alphanumeric)
            && sn.as_bytes().last().is_some_and(u8::is_ascii_alphanumeric)
            && sn
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b":+-".contains(&b))
            && !sn
                .as_bytes()
                .windows(2)
                .any(|w| b":+-".contains(&w[0]) && b":+-".contains(&w[1]));
        if !ok {
            r.error("serial", format!("'{sn}' isn't a serial: letters and digits, single ':', '+' or '-' between them"));
        }
    }
    let groups = match o.get("groups") {
        None => return,
        Some(Value::Array(g)) => g,
        Some(_) => {
            r.error("groups", "must be a list of groups");
            return;
        }
    };
    for (i, g) in groups.iter().enumerate() {
        let at = format!("groups[{i}]");
        let Some(m) = g.as_object() else {
            r.error(
                &at,
                "must be an object with operators, views and authentications",
            );
            continue;
        };
        let list = |k: &str, r: &mut Report| -> Vec<String> {
            match m.get(k) {
                Some(Value::Array(a)) if !a.is_empty() => a
                    .iter()
                    .filter_map(|v| v.as_str().map(String::from))
                    .collect(),
                _ => {
                    r.error(&format!("{at}.{k}"), "must be a non-empty list");
                    Vec::new()
                }
            }
        };
        for op in list("operators", r) {
            if !confdb_account(&op) {
                r.error(
                    &format!("{at}.operators"),
                    format!("'{op}' isn't an account ID"),
                );
            }
        }
        for v in list("views", r) {
            let parts: Vec<&str> = v.split('/').collect();
            let ok = parts.len() == 3
                && confdb_account(parts[0])
                && confdb_name(parts[1])
                && confdb_name(parts[2]);
            if !ok {
                r.error(
                    &format!("{at}.views"),
                    format!("'{v}' isn't a view: <account>/<confdb-schema>/<view>"),
                );
            }
        }
        for a in list("authentications", r) {
            if a != "operator-key" && a != "store" {
                r.error(
                    &format!("{at}.authentications"),
                    format!("'{a}' isn't operator-key or store"),
                );
            }
        }
    }
}

/// Each rule of `rules` at `at`: a storage string, an optional non-empty
/// request string, an access of read, write or read-write (not in a nested
/// rule, which inherits it), and its content's rules.
fn confdb_rules(rules: &[Value], at: &str, nested: bool, r: &mut Report) {
    for (i, rule) in rules.iter().enumerate() {
        let at = format!("{at}[{i}]");
        let Some(m) = rule.as_object() else {
            r.error(&at, "must be an object");
            continue;
        };
        match m.get("storage") {
            Some(Value::String(st)) if !st.is_empty() => {}
            _ => r.error(
                &format!("{at}.storage"),
                "is required: the storage path the rule maps to",
            ),
        }
        match m.get("request") {
            None => {}
            Some(Value::String(q)) if !q.is_empty() => {}
            Some(_) => r.error(
                &format!("{at}.request"),
                "must be a non-empty string, if given",
            ),
        }
        match m.get("access") {
            None => {}
            Some(_) if nested => r.error(
                &format!("{at}.access"),
                "can't be set in a nested content rule: it inherits its parent's",
            ),
            Some(Value::String(a)) if ["read", "write", "read-write"].contains(&a.as_str()) => {}
            Some(a) => r.error(
                &format!("{at}.access"),
                format!("must be read, write or read-write, not {a}"),
            ),
        }
        match m.get("content") {
            None => {}
            Some(Value::Array(c)) if !c.is_empty() => {
                confdb_rules(c, &format!("{at}.content"), true, r)
            }
            Some(_) => r.error(
                &format!("{at}.content"),
                "must be a non-empty list of rules",
            ),
        }
    }
}

fn check_validation_set(o: &Map<String, Value>, r: &mut Report) {
    need(o, "series", r);
    let acct = need(o, "account-id", r);
    other_authority(o, "account", acct.as_deref(), r);
    if let Some(n) = need(o, "name", r) {
        if !dashed_name(&n, false) {
            r.error("name", format!("'{n}' isn't a validation set name: lowercase letters and digits, single '-' between them"));
        }
    }
    if need(o, "sequence", r).is_some() {
        if let Some(n) = int_header(o, "sequence", r) {
            if n < 1 {
                r.error("sequence", "must be 1 or more");
            }
        }
    }
    time_header(o, "timestamp", r);
    let Some(snaps) = o.get("snaps") else {
        r.error("snaps", "is required");
        return;
    };
    let Some(list) = snaps.as_array() else {
        r.error("snaps", "must be a list of snaps");
        return;
    };
    let mut names: Vec<&str> = Vec::new();
    let mut ids: Vec<(&str, &str)> = Vec::new();
    for (i, e) in list.iter().enumerate() {
        let Some(e) = e.as_object() else {
            r.error(&format!("snaps[{i}]"), "must be a snap entry (an object)");
            continue;
        };
        let Some(name) = s(e, "name").filter(|n| !n.is_empty()) else {
            r.error(&format!("snaps[{i}]"), "has no name");
            continue;
        };
        let at = |f: &str| format!("snaps[{name}].{f}");
        if !valid_snap_name(name) {
            r.error(
                &format!("snaps[{name}]"),
                format!("'{name}' isn't a snap name"),
            );
        }
        if names.contains(&name) {
            r.error(&format!("snaps[{name}]"), "is listed twice");
        }
        names.push(name);
        match s(e, "id") {
            None => r.error(&at("id"), "is required"),
            Some(id) if !valid_snap_id(id) => r.error(
                &at("id"),
                format!("'{id}' isn't a snap ID (32 letters and digits)"),
            ),
            Some(id) => {
                if let Some((other, _)) = ids.iter().find(|(_, i)| *i == id) {
                    r.error(&at("id"), format!("is also the ID of {other}"));
                }
                ids.push((name, id));
            }
        }
        let presence = s(e, "presence").unwrap_or("required");
        if !["required", "optional", "invalid"].contains(&presence) {
            r.error(
                &at("presence"),
                format!("must be required, optional or invalid, not '{presence}'"),
            );
        }
        if let Some(rev) = s(e, "revision") {
            match rev.parse::<u64>() {
                Ok(n) if n > 0 && rev.bytes().all(|b| b.is_ascii_digit()) => {
                    if presence == "invalid" {
                        r.error(
                            &at("revision"),
                            "can't be given for a snap whose presence is invalid",
                        );
                    }
                }
                _ => r.error(
                    &at("revision"),
                    format!("must be a revision number above 0, not '{rev}'"),
                ),
            }
        }
        if let Some(c) = e.get("components") {
            let snap_rev = s(e, "revision").is_some_and(|r| r.parse::<u64>().is_ok_and(|n| n > 0));
            check_vs_components(name, c, snap_rev, r);
        }
    }
}

/// A validation set snap's components, as snapd checks them: each a
/// presence string, or an object with presence and an optional revision;
/// no revision when invalid, and one exactly when the snap has one.
fn check_vs_components(snap: &str, c: &Value, snap_rev: bool, r: &mut Report) {
    let Some(map) = c.as_object() else {
        r.error(
            &format!("snaps[{snap}].components"),
            "must be a map of components",
        );
        return;
    };
    for (name, comp) in map {
        let at = format!("snaps[{snap}].components.{name}");
        let (presence, rev) = match comp {
            Value::String(p) => (p.as_str(), None),
            // a map names its presence (asserts/validation_set.go:63-72, 186)
            Value::Object(o) => {
                if !o.contains_key("presence") {
                    r.error(
                        &format!("{at}.presence"),
                        "is required (required, optional or invalid)",
                    );
                    continue;
                }
                (s(o, "presence").unwrap_or_default(), s(o, "revision"))
            }
            _ => {
                r.error(&at, "must be a presence or an object");
                continue;
            }
        };
        if !valid_snap_name(name) {
            r.error(&at, format!("'{name}' isn't a component name"));
        }
        if !["required", "optional", "invalid"].contains(&presence) {
            r.error(
                &format!("{at}.presence"),
                format!("must be required, optional or invalid, not '{presence}'"),
            );
        }
        match rev {
            Some(v) if !v.parse::<u64>().is_ok_and(|n| n > 0) => r.error(
                &format!("{at}.revision"),
                format!("must be a revision number above 0, not '{v}'"),
            ),
            Some(_) if presence == "invalid" => r.error(
                &format!("{at}.revision"),
                "can't be given for a component whose presence is invalid",
            ),
            Some(_) if !snap_rev => r.error(
                &format!("{at}.revision"),
                format!("can't be given when {snap} has no revision"),
            ),
            None if snap_rev && presence != "invalid" => r.error(
                &format!("{at}.revision"),
                format!("is required since {snap} has a revision"),
            ),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    const UC24_AMD64: &str = include_str!("testdata/models/ubuntu-core-24-amd64.json");
    const UC24_PI: &str = include_str!("testdata/models/ubuntu-core-24-pi-arm64.json");
    const UC24_SIGNED: &str = include_str!("testdata/models/ubuntu-core-24-amd64.model");

    fn obj(v: Value) -> Map<String, Value> {
        v.as_object().unwrap().clone()
    }

    /// The headers of the audit's tables (snapd's asserts/ at
    /// 4a9ec98632): every one has a row, described.
    #[test]
    fn every_audited_header_is_in_the_table() {
        let audited = [
            ("model", "model brand-id authority-id display-name architecture classic distribution base grade storage-safety store gadget kernel required-snaps serial-authority system-user-authority preseed-authority validation-sets snaps revision series timestamp"),
            ("system-user", "brand-id authority-id email username name series models serials user-presence password force-password-change ssh-keys since until format revision"),
            ("validation-set", "account-id authority-id name sequence snaps revision series timestamp"),
            ("confdb-schema", "account-id authority-id name summary views storage revision timestamp"),
            ("confdb-control", "brand-id model serial groups"),
        ];
        for (ty, names) in audited {
            for n in names.split(' ') {
                let h = header(ty, n).unwrap_or_else(|| panic!("{ty}: no {n}"));
                assert!(!h.about.is_empty(), "{ty} {n}");
            }
        }
        assert_eq!(header("system-user", "serials").map(|h| h.format), Some(1));
        assert_eq!(
            header("system-user", "user-presence").map(|h| h.format),
            Some(2)
        );
        assert!(header("confdb-control", "authority-id").is_none());
        assert!(header("model", "colour").is_none());
    }

    #[test]
    fn lengths() {
        assert_eq!(parse_length("90m"), Some(5400));
        assert_eq!(parse_length("8h"), Some(8 * 3600));
        assert_eq!(parse_length("3d"), Some(3 * 86400));
        assert_eq!(parse_length("2w"), Some(14 * 86400));
        assert_eq!(parse_length("-1h"), Some(-3600));
        for bad in ["tomorrow", "h", "1", "1.5d", "1 d", "", "-", "1y"] {
            assert_eq!(parse_length(bad), None, "{bad}");
        }
    }

    #[test]
    fn dates_and_times() {
        assert_eq!(
            fmt_rfc3339(parse_when("2026-12-12").unwrap()),
            "2026-12-12T00:00:00Z"
        );
        assert_eq!(
            fmt_rfc3339(parse_when("2028-02-29").unwrap()),
            "2028-02-29T00:00:00Z"
        );
        assert_eq!(parse_when("2027-02-29"), None);
        assert_eq!(parse_when("tomorrow"), None);
        for t in [
            "2026-12-03T10:00:00Z",
            "1970-01-01T00:00:00Z",
            "2000-02-29T23:59:59Z",
            "2100-03-01T00:00:00Z",
        ] {
            assert_eq!(fmt_rfc3339(rfc3339(t).unwrap()), t);
        }
        assert_eq!(
            fmt_rfc3339(parse_when("2026-12-03T12:00:00+02:00").unwrap()),
            "2026-12-03T10:00:00Z"
        );
    }

    #[test]
    fn human_times() {
        let h = |s: &str| fmt_human(rfc3339(s).unwrap());
        assert_eq!(h("2026-12-04T09:00:00Z"), "Fri 4 Dec 2026, 09:00 UTC");
        assert_eq!(h("2026-12-03T17:30:22Z"), "Thu 3 Dec 2026, 17:30:22 UTC");
        assert_eq!(h("2028-02-29T00:00:00Z"), "Tue 29 Feb 2028, 00:00 UTC");
        assert_eq!(h("1970-01-01T00:00:00Z"), "Thu 1 Jan 1970, 00:00 UTC");
        assert_eq!(h("1969-12-31T23:59:59Z"), "Wed 31 Dec 1969, 23:59:59 UTC");
        assert_eq!(
            fmt_human_short(rfc3339("2026-12-04T09:00:00Z").unwrap()),
            "4 Dec 2026 09:00 UTC"
        );
    }

    #[test]
    fn spans() {
        assert_eq!(human_span(86400), "1 day");
        assert_eq!(human_span(36 * 3600), "36 hours");
        assert_eq!(human_span(5400), "90 minutes");
        assert_eq!(human_span(14 * 86400), "2 weeks");
        assert_eq!(human_span(365 * 86400), "365 days");
        assert_eq!(human_span(-3600), "1 hour");
        assert_eq!(human_span(30), "0 minutes");
    }

    #[test]
    fn time_subcommand() {
        let t = |a: &str, b: &str| time_cmd(a, b).map(|s| s.trim_end().to_string());
        assert_eq!(
            t("2026-12-03T09:00:00Z", "8h").unwrap(),
            "2026-12-03T17:00:00Z"
        );
        assert_eq!(
            t("2026-12-03T09:00:00Z", "3d").unwrap(),
            "2026-12-06T09:00:00Z"
        );
        assert_eq!(
            t("2026-12-03T09:00:00Z", "2026-12-12").unwrap(),
            "2026-12-12T00:00:00Z"
        );
        let e = t("2026-12-03T09:00:00Z", "tomorrow").unwrap_err();
        assert!(e.0 == 1 && e.1.contains("expected a length"), "{e:?}");
        let ago = rfc3339(&t("now", "-1h").unwrap()).unwrap();
        assert!((now() - 3600 - ago).abs() <= 2);
    }

    fn round_trip(text: &str) -> Value {
        let ty = serde_json::from_str::<Value>(text).unwrap()["type"]
            .as_str()
            .unwrap()
            .to_string();
        let records = read(text.as_bytes()).unwrap();
        serde_json::from_str(&write(&ty, &records).unwrap()).unwrap()
    }

    #[test]
    fn canonical_models_round_trip() {
        for m in [UC24_AMD64, UC24_PI] {
            let v: Value = serde_json::from_str(m).unwrap();
            assert_eq!(round_trip(m), v);
            assert!(check(v.as_object().unwrap()).unwrap().is_empty(), "{m}");
        }
    }

    #[test]
    fn header_order_and_indent() {
        let out = write(
            "model",
            "h\tmodel\tkiosk\nh\tbrand-id\tabc\nh\tauthority-id\tabc\nh\tseries\t16\ns\tpc\nf\tid\tX\nf\ttype\tgadget\nh\tarchitecture\tamd64\n",
        )
        .unwrap();
        assert_eq!(
            out,
            "{\n  \"type\": \"model\",\n  \"authority-id\": \"abc\",\n  \"series\": \"16\",\n  \"brand-id\": \"abc\",\n  \"model\": \"kiosk\",\n  \"architecture\": \"amd64\",\n  \"snaps\": [\n    {\n      \"name\": \"pc\",\n      \"type\": \"gadget\",\n      \"id\": \"X\"\n    }\n  ]\n}\n"
        );
    }

    #[test]
    fn empty_lists_and_numbers_are_kept() {
        // an empty list stays; a number or truth value is read as the
        // string snapd reads
        let v = round_trip(
            r#"{"type":"model","authority-id":"a","brand-id":"a","model":"m","series":"16","classic":true,"revision":3,"snaps":[],"validation-sets":[],"models":[]}"#,
        );
        assert_eq!(v["snaps"], json!([]));
        assert_eq!(v["validation-sets"], json!([]));
        assert_eq!(v["models"], json!([]));
        assert_eq!(v["revision"], json!("3"));
        assert_eq!(v["classic"], json!("true"));
        let recs = read(br#"{"type":"validation-set","account-id":"a","name":"s","revision":3,"snaps":[{"name":"hello","revision":7}]}"#).unwrap();
        assert!(
            recs.contains("o\tdraft\tvalidation-set\ta/s/\t3\n"),
            "{recs}"
        );
        assert!(recs.contains("h\trevision\t3\n"), "{recs}");
        assert!(recs.contains("f\trevision\t7\n"), "{recs}");
        // entries added after the empty list was read are not lost to it
        let j = write(
            "model",
            "s\thello\nx\tsnaps\t[]\nl\tmodels\tm\nx\tmodels\t[]\n",
        )
        .unwrap();
        let v: Value = serde_json::from_str(&j).unwrap();
        assert_eq!(v["snaps"][0]["name"], json!("hello"));
        assert_eq!(v["models"], json!(["m"]));
    }

    #[test]
    fn a_base_snapd_does_not_know() {
        // asserts/model.go:1143-1151: such a base needs its snap entry,
        // unless the grade is dangerous
        let m = |base: &str, grade: &str, snaps: &str| {
            let j = format!(
                r#"{{"type":"model","authority-id":"a","brand-id":"a","model":"m","series":"16","architecture":"amd64","base":"{base}","grade":"{grade}","timestamp":"2024-01-01T00:00:00+00:00","snaps":[{{"name":"pc","id":"UqFziVZDHLSyO3TqSWgNBoAdHbLI4dAH","type":"gadget"}},{{"name":"pc-kernel","id":"pYVQrBcKmBa0mZ4CCN7ExT6jH8rY1hza","type":"kernel"}}{snaps}]}}"#
            );
            problems(j.as_bytes())
                .into_iter()
                .filter(|p| p.at == "base")
                .map(|p| p.msg)
                .collect::<Vec<_>>()
        };
        let own =
            r#",{"name":"core22-desktop","id":"qRLbXAUOCD1EbrmuRm3yVwyIXyrXmdJP","type":"base"}"#;
        assert_eq!(m("core22-desktop", "signed", "").len(), 1);
        assert!(m("core22-desktop", "signed", own).is_empty());
        assert!(m("core22-desktop", "dangerous", "").is_empty());
        assert!(m("core24", "signed", "").is_empty());
    }

    #[test]
    fn strings_survive() {
        let name = "Kiosk \"Pro\" \\ ünïcødé ✓";
        let out = write("model", &format!("h\tdisplay-name\t{name}\n")).unwrap();
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["display-name"], name);
        assert_eq!(round_trip(&out), v);
    }

    #[test]
    fn unmodelled_fields_kept() {
        let d = json!({"type": "model", "authority-id": "a", "brand-id": "a", "series": "16",
            "snaps": [{"name": "app", "modes": ["run", "ephemeral"],
                       "components": {"c1": "required", "c2": {"presence": "optional", "modes": ["run"]}}}],
            "body": "line one\nline two", "odd": 3});
        assert_eq!(round_trip(&d.to_string()), d);
    }

    #[test]
    fn refused_records() {
        assert!(write("model", "h\tdisplay-name\ta\tb\n").is_err());
        assert!(write("model", "f\tname\tx\n").is_err());
        assert!(write("model", "t\tsystem-user\n").is_err());
        assert!(write("model", "q\tx\n").is_err());
        assert!(write("model", "h\ttype\tsystem-user\n").is_err());
    }

    /// A signed-looking assertion: headers, a blank line, a dummy signature.
    fn fake_signed(headers: &str) -> String {
        format!("{headers}\nsign-key-sha3-384: abc\n\nAcLBUgQAAQoABgUC\n")
    }

    #[test]
    fn signed_model_read() {
        let records = read(UC24_SIGNED.as_bytes()).unwrap();
        assert!(records.starts_with("t\tmodel\no\tsigned\tmodel\tcanonical/ubuntu-core-24-amd64\t"));
        let v: Value = serde_json::from_str(&write("model", &records).unwrap()).unwrap();
        assert!(v.get("sign-key-sha3-384").is_none());
        assert!(v.get("body-length").is_none());
        // the signed model holds what its draft does, as strings
        let draft: Value = serde_json::from_str(UC24_AMD64).unwrap();
        for k in ["brand-id", "model", "architecture", "base", "grade"] {
            assert_eq!(v[k], draft[k], "{k}");
        }
        let names = |x: &Value| -> Vec<String> {
            x["snaps"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| e["name"].as_str().unwrap().to_string())
                .collect()
        };
        assert_eq!(names(&v), names(&draft));
        assert!(v["snaps"][0]["id"].is_string());
        assert!(check(v.as_object().unwrap())
            .unwrap()
            .iter()
            .all(|p| !p.error));
        // a draft says so
        assert!(read(UC24_AMD64.as_bytes())
            .unwrap()
            .contains("\no\tdraft\tmodel\tcanonical/ubuntu-core-24-amd64\t"));
    }

    #[test]
    fn signed_streams() {
        let account = fake_signed("type: account\nauthority-id: canonical\naccount-id: x");
        let key = fake_signed("type: account-key\nauthority-id: canonical\naccount-id: x");
        let vs = fake_signed(
            "type: validation-set\nauthority-id: x\nseries: 16\naccount-id: x\nname: base\nsequence: 3\nrevision: 2\nsnaps:\n  -\n    name: core24\n    id: abc\n    presence: required\n    revision: 2307",
        );
        let r = read(format!("{account}\n{key}\n{vs}").as_bytes()).unwrap();
        assert!(
            r.starts_with("t\tvalidation-set\no\tsigned\tvalidation-set\tx/base/3\t2\n"),
            "{r}"
        );
        assert!(r.contains("s\tcore24\n") && r.contains("f\trevision\t2307\n"));
        let e = read(format!("{account}\n{key}").as_bytes()).unwrap_err();
        assert!(
            e.1.contains("holds account, account-key: no model"),
            "{}",
            e.1
        );
        let e = read(format!("{vs}\n{vs}").as_bytes()).unwrap_err();
        assert!(e.1.contains("more than one"), "{}", e.1);
        let body = "type: model\nauthority-id: x\nbrand-id: x\nseries: 16\nmodel: m\nbody-length: 2\nsign-key-sha3-384: abc\n\nhi\n\nAcLBUgQAAQoABgUC\n";
        assert!(read(body.as_bytes()).unwrap_err().1.contains("has a body"));
    }

    /// snapd's asserts/confdb_test.go example, signed (a dummy signature).
    fn confdb_signed() -> String {
        let body = "{\n  \"storage\": {\n    \"schema\": {\n      \"wifi\": {\n        \"type\": \"map\",\n        \"values\": \"any\"\n      }\n    }\n  }\n}";
        format!(
            "type: confdb-schema\nauthority-id: brand-id1\naccount-id: brand-id1\nname: my-network\nsummary: confdb description\nviews:\n  wifi-setup:\n    rules:\n      -\n        request: ssids\n        storage: wifi.ssids\n      -\n        request: ssid\n        storage: wifi.ssid\n        access: read-write\n      -\n        request: password\n        storage: wifi.psk\n        access: write\n      -\n        request: status\n        storage: wifi.status\n        access: read\n      -\n        request: private.{{key}}\n        storage: wifi.{{key}}\ntimestamp: 2026-11-30T10:00:00Z\nsign-key-sha3-384: jv8_jihiizjvco9m55ppdqsdwuvuhfdibjus-3vw7f_idjix7ffn5qmxb21zquij\nbody-length: {}\n\n{body}\n\nAXNpZw==\n",
            body.len()
        )
    }

    fn confdb() -> Value {
        json!({"type": "confdb-schema", "authority-id": "abc", "account-id": "abc",
            "name": "network", "timestamp": "2026-11-30T10:00:00Z",
            "views": {"wifi-setup": {"rules": [
                {"request": "ssid", "storage": "wifi.ssid", "access": "read-write"},
                {"request": "ssids", "storage": "wifi.ssids",
                 "content": [{"request": "{n}", "storage": "{n}"}]}]}},
            "storage": {"schema": {"wifi": {"type": "map", "values": "any"}},
                "aliases": {"n": {"type": "int", "min": 1}}}})
    }

    #[test]
    fn confdb_signed_round_trip() {
        let recs = read(confdb_signed().as_bytes()).unwrap();
        assert!(
            recs.starts_with(
                "t\tconfdb-schema\no\tsigned\tconfdb-schema\tbrand-id1/my-network\t0\n"
            ),
            "{recs}"
        );
        let out = write("confdb-schema", &recs).unwrap();
        let v: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["storage"]["schema"]["wifi"]["type"], "map");
        assert_eq!(v["views"]["wifi-setup"]["rules"][1]["access"], "read-write");
        assert!(v.get("body").is_none() && v.get("body-length").is_none());
        assert!(errors(v.clone()).is_empty(), "{:?}", errors(v));
        // headers first, views then storage last
        assert!(out.find("\"name\"").unwrap() < out.find("\"views\"").unwrap());
        assert!(out.find("\"views\"").unwrap() < out.find("\"storage\"").unwrap());
        // and a draft reads back the same, numbers in storage kept
        let d = write(
            "confdb-schema",
            &read(confdb().to_string().as_bytes()).unwrap(),
        )
        .unwrap();
        let back: Value = serde_json::from_str(&d).unwrap();
        assert_eq!(back["storage"]["aliases"]["n"]["min"], 1);
        assert_eq!(back["views"], confdb()["views"]);
    }

    #[test]
    fn confdb_rules() {
        assert!(errors(confdb()).is_empty(), "{:?}", errors(confdb()));
        let with = |path: &[&str], v: Value| {
            let mut c = confdb();
            let mut at = &mut c;
            for p in path {
                at = if let Ok(i) = p.parse::<usize>() {
                    &mut at[i]
                } else {
                    &mut at[*p]
                };
            }
            *at = v;
            errors(c)
        };
        let e = with(
            &["views", "wifi-setup", "rules", "0", "access"],
            json!("readwrite"),
        );
        assert!(
            has(
                &e,
                "views.wifi-setup.rules[0].access",
                "read, write or read-write"
            ),
            "{e:?}"
        );
        let e = with(&["views", "wifi-setup", "rules", "0", "request"], json!(""));
        assert!(
            has(&e, "views.wifi-setup.rules[0].request", "non-empty"),
            "{e:?}"
        );
        let e = with(
            &[
                "views",
                "wifi-setup",
                "rules",
                "1",
                "content",
                "0",
                "access",
            ],
            json!("read"),
        );
        assert!(
            has(
                &e,
                "views.wifi-setup.rules[1].content[0].access",
                "inherits"
            ),
            "{e:?}"
        );
        let e = with(&["views", "wifi-setup", "rules"], json!([]));
        assert!(has(&e, "views.wifi-setup.rules", "non-empty"), "{e:?}");
        let e = with(&["views", "Wifi"], json!({"rules": [{"storage": "a"}]}));
        assert!(has(&e, "views.Wifi", "isn't a view name"), "{e:?}");
        let e = with(
            &["views", "wifi-setup", "rules", "0"],
            json!({"request": "x"}),
        );
        assert!(
            has(&e, "views.wifi-setup.rules[0].storage", "is required"),
            "{e:?}"
        );
        let e = with(&["storage"], json!({"aliases": {}}));
        assert!(has(&e, "storage", "\"schema\""), "{e:?}");
        let e = with(&["authority-id"], json!("other"));
        assert!(!has(&e, "authority-id", ""), "a warning: {e:?}");
        let e = with(&["name"], json!("2net"));
        assert!(has(&e, "name", "isn't a confdb schema name"), "{e:?}");
        let mut c = confdb();
        c.as_object_mut().unwrap().remove("views");
        assert!(has(&errors(c), "views", "is required"));
        // numbers are fine in storage, not in the headers
        let e = with(&["summary"], json!(3));
        assert!(has(&e, "summary", "must be a string"), "{e:?}");
    }

    fn control() -> Value {
        json!({"type": "confdb-control", "brand-id": "my-brand", "model": "kiosk",
            "serial": "abc123", "groups": [
                {"operators": ["op-account"], "views": ["my-brand/network/wifi-setup"],
                 "authentications": ["operator-key"]},
                {"operators": ["aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY"], "views": ["my-brand/network/wifi-state"],
                 "authentications": ["operator-key", "store"]}]})
    }

    #[test]
    fn confdb_control_triples() {
        let t = triples(control().to_string().as_bytes()).unwrap();
        assert_eq!(
            t,
            "aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY\tmy-brand/network/wifi-state\toperator-key\n\
             aB3dE5fG7hJ9kL1mN3pQ5rS7tU9vW1xY\tmy-brand/network/wifi-state\tstore\n\
             op-account\tmy-brand/network/wifi-setup\toperator-key\n"
        );
        assert!(triples(confdb().to_string().as_bytes()).is_err());
    }

    #[test]
    fn confdb_control_round_trip_and_rules() {
        assert!(errors(control()).is_empty(), "{:?}", errors(control()));
        let recs = read(control().to_string().as_bytes()).unwrap();
        assert!(
            recs.starts_with(
                "t\tconfdb-control\no\tdraft\tconfdb-control\tmy-brand/kiosk/abc123\t0\n"
            ),
            "{recs}"
        );
        let back: Value = serde_json::from_str(&write("confdb-control", &recs).unwrap()).unwrap();
        assert_eq!(back["groups"], control()["groups"]);
        let with = |path: &[&str], v: Value| {
            let mut c = control();
            let mut at = &mut c;
            for p in path {
                at = if let Ok(i) = p.parse::<usize>() {
                    &mut at[i]
                } else {
                    &mut at[*p]
                };
            }
            *at = v;
            errors(c)
        };
        // snapd's confdb_control_test.go cases the structure covers
        let e = with(&["groups", "0", "views"], json!(["network/wifi-setup"]));
        assert!(
            has(&e, "groups[0].views", "<account>/<confdb-schema>/<view>"),
            "{e:?}"
        );
        let e = with(&["groups", "0", "views"], json!(["my-brand/Network/wifi"]));
        assert!(has(&e, "groups[0].views", "isn't a view"), "{e:?}");
        let e = with(&["groups", "0", "operators", "0"], json!("_op"));
        assert!(
            has(&e, "groups[0].operators", "isn't an account ID"),
            "{e:?}"
        );
        let e = with(&["groups", "0", "authentications"], json!(["password"]));
        assert!(
            has(&e, "groups[0].authentications", "operator-key or store"),
            "{e:?}"
        );
        let e = with(&["groups", "1", "operators"], json!([]));
        assert!(has(&e, "groups[1].operators", "non-empty"), "{e:?}");
        let e = with(&["serial"], json!("abc--1"));
        assert!(has(&e, "serial", "isn't a serial"), "{e:?}");
        let e = with(&["authority-id"], json!("my-brand"));
        assert!(has(&e, "authority-id", "the device signs it"), "{e:?}");
        let mut c = control();
        c.as_object_mut().unwrap().remove("serial");
        assert!(has(&errors(c), "serial", "is required"));
    }

    #[test]
    fn foreign_input() {
        let e = read(fake_signed("type: serial\nauthority-id: x").as_bytes()).unwrap_err();
        assert!(
            e.1.contains("no model, system-user, validation-set, confdb-schema or confdb-control"),
            "{}",
            e.1
        );
        let e = read(br#"{"type": "serial"}"#).unwrap_err();
        assert!(e
            .1
            .contains("only model, system-user, validation-set, confdb-schema or confdb-control"));
        assert!(read(b"[1]").is_err());
    }

    fn errors(v: Value) -> Vec<(String, String)> {
        check(&obj(v))
            .unwrap()
            .into_iter()
            .filter(|p| p.error)
            .map(|p| (p.at, p.msg))
            .collect()
    }

    fn model() -> Value {
        serde_json::from_str(UC24_AMD64).unwrap()
    }

    #[test]
    fn series_is_always_16() {
        let su = json!({"type": "system-user", "authority-id": "abc", "brand-id": "abc",
            "series": ["16"]});
        for d in [model(), vset(), su.clone()] {
            assert!(!has(&errors(d), "series", ""));
        }
        for mut d in [model(), vset()] {
            d["series"] = json!("18");
            assert!(has(&errors(d), "series", "must be 16"));
        }
        for bad in [json!(["18"]), json!(["16", "18"]), json!([])] {
            let mut d = su.clone();
            d["series"] = bad;
            assert!(has(&errors(d), "series", "must be 16"));
        }
    }

    #[test]
    fn another_authority_is_a_warning() {
        let su = json!({"type": "system-user", "authority-id": "abc", "brand-id": "abc"});
        let mut empty = su.clone();
        empty["authority-id"] = json!("");
        assert!(has(&errors(empty), "authority-id", "is empty"));
        let schema = json!({"type": "confdb-schema", "authority-id": "abc", "account-id": "abc"});
        // a system-user may be signed by another account: no warning
        let mut other = su.clone();
        other["authority-id"] = json!("someone-else");
        assert!(!check(&obj(other))
            .unwrap()
            .iter()
            .any(|p| p.at == "authority-id"));
        for (mut d, what) in [(model(), "brand"), (vset(), "account"), (schema, "account")] {
            d["authority-id"] = json!("someone-else");
            let all = check(&obj(d.clone())).unwrap();
            let at: Vec<&Problem> = all.iter().filter(|p| p.at == "authority-id").collect();
            assert_eq!(
                at.len(),
                1,
                "{what}: {:?}",
                at.iter().map(|p| &p.msg).collect::<Vec<_>>()
            );
            assert!(!at[0].error);
            assert!(at[0]
                .msg
                .contains(&format!("isn't the {what} ('someone-else' isn't")));
            assert!(at[0].msg.contains("snapd refuses to sign one today"));
            d["authority-id"] = json!("");
            let all = check(&obj(d)).unwrap();
            let at: Vec<&Problem> = all.iter().filter(|p| p.at == "authority-id").collect();
            assert_eq!(
                at.len(),
                1,
                "empty: {:?}",
                at.iter().map(|p| &p.msg).collect::<Vec<_>>()
            );
            assert!(at[0].error && at[0].msg.contains("is empty"));
        }
    }

    fn has(errs: &[(String, String)], at: &str, needle: &str) -> bool {
        errs.iter().any(|(a, m)| a == at && m.contains(needle))
    }

    #[test]
    fn model_rules() {
        let mut m = model();
        m["snaps"][0]["default-channel"] = json!("stable");
        assert!(has(
            &errors(m),
            "snaps[pc].default-channel",
            "must give a track"
        ));

        let mut m = model();
        m["snaps"][4].as_object_mut().unwrap().remove("id");
        assert!(has(
            &errors(m.clone()),
            "snaps[console-conf].id",
            "mandatory in a signed model"
        ));
        m["grade"] = json!("dangerous");
        assert!(errors(m).is_empty());

        let mut m = model();
        m["authority-id"] = json!("other");
        assert!(!has(&errors(m), "authority-id", ""));

        let mut m = model();
        m["model"] = json!("Kiosk");
        assert!(has(&errors(m), "model", "uppercase"));
        let mut m = model();
        m["model"] = json!("kiosk--x");
        assert!(has(&errors(m), "model", "isn't a model name"));

        let mut m = model();
        m["grade"] = json!("insecure");
        assert!(has(&errors(m), "grade", "dangerous, signed or secured"));
        let mut m = model();
        m["grade"] = json!("secured");
        m["storage-safety"] = json!("prefer-encrypted");
        assert!(has(&errors(m), "storage-safety", "only be 'encrypted'"));

        let mut m = model();
        m["snaps"][0]["presence"] = json!("optional");
        assert!(has(&errors(m), "snaps[pc].presence", "essential"));
        let mut m = model();
        m["snaps"][2]["modes"] = json!(["run"]);
        assert!(has(&errors(m), "snaps[core24].modes", "essential"));
        let mut m = model();
        m["snaps"][4]["presence"] = json!("maybe");
        assert!(has(
            &errors(m),
            "snaps[console-conf].presence",
            "required or optional"
        ));
        let mut m = model();
        m["snaps"][4]["type"] = json!("os");
        assert!(has(&errors(m), "snaps[console-conf].type", "app, base"));

        let mut m = model();
        m["snaps"].as_array_mut().unwrap().remove(1);
        assert!(has(&errors(m), "snaps", "kernel"));
        let mut m = model();
        let k = m["snaps"][1].clone();
        let mut k2 = k.clone();
        k2["name"] = json!("other-kernel");
        m["snaps"].as_array_mut().unwrap().push(k2);
        let e = errors(m.clone());
        assert!(has(&e, "snaps", "more than one kernel"));
        assert!(has(
            &e,
            "snaps[other-kernel].id",
            "also the ID of pc-kernel"
        ));
        m["snaps"].as_array_mut().unwrap().push(k);
        assert!(has(&errors(m), "snaps[pc-kernel]", "listed twice"));

        let mut m = model();
        m.as_object_mut().unwrap().remove("base");
        assert!(has(&errors(m), "base", "required"));
        let mut m = model();
        m["kernel"] = json!("pc-kernel");
        assert!(has(
            &errors(m),
            "kernel",
            "can't be given with the snaps header"
        ));

        let mut m = model();
        m["validation-sets"] =
            json!([{"account-id": "a", "name": "s", "sequence": "0", "mode": "strict"}]);
        let e = errors(m);
        assert!(has(&e, "validation-sets[s].sequence", "above 0"));
        assert!(has(
            &e,
            "validation-sets[s].mode",
            "enforce or prefer-enforce"
        ));

        let mut m = model();
        m["revision"] = json!(3);
        assert!(has(&errors(m), "revision", "must be a string"));
        let mut m = model();
        m["snaps"][0]["id"] = json!(true);
        assert!(has(&errors(m), "snaps[pc].id", "must be a string"));
        let mut m = model();
        m["timestamp"] = json!("yesterday");
        assert!(has(&errors(m), "timestamp", "RFC 3339"));
    }

    fn user() -> Value {
        json!({"type": "system-user", "authority-id": "abc", "brand-id": "abc",
               "email": "dev@example.com", "series": ["16"], "models": ["kiosk"],
               "username": "dev", "name": "Dev",
               "ssh-keys": ["ssh-ed25519 AAAA dev@host"],
               "since": "2026-11-27T10:00:00Z", "until": "2027-11-27T10:00:00Z"})
    }

    #[test]
    fn system_user_rules() {
        assert!(errors(user()).is_empty());
        let mut u = user();
        u["models"] = json!([]);
        u["until"] = json!("2027-12-31T10:00:00Z");
        assert!(has(&errors(u.clone()), "until", "365 days"));
        u["until"] = json!("2027-11-27T10:00:00Z");
        assert!(errors(u.clone()).is_empty());
        u["until"] = json!("2026-11-26T10:00:00Z");
        assert!(has(&errors(u), "until", "before since"));

        let mut u = user();
        u["password"] = json!("hunter2");
        assert!(has(&errors(u.clone()), "password", "crypt(3) hash"));
        u["password"] = json!("$1$salt$hash");
        assert!(has(&errors(u.clone()), "password", "type 6"));
        u["password"] = json!("$6$rounds=100$salt$hash");
        assert!(has(&errors(u.clone()), "password", "rounds"));
        u["password"] = json!("$6$sa!t$hash");
        assert!(has(&errors(u.clone()), "password", "salt"));
        u["password"] = json!("$6$rounds=5000$saltsalt$abcdefghijklmnopqrstuvwxyz./0123456789");
        assert!(errors(u).is_empty());

        let mut u = user();
        u["force-password-change"] = json!("true");
        assert!(has(&errors(u), "force-password-change", "needs a password"));

        let mut u = user();
        u["serials"] = json!(["SN123"]);
        assert!(has(&errors(u.clone()), "format", "at least 1"));
        u["format"] = json!("1");
        assert!(errors(u.clone()).is_empty());
        u["models"] = json!(["a", "b"]);
        assert!(has(&errors(u), "serials", "exactly one model"));

        let mut u = user();
        u["user-presence"] = json!("until-expiration");
        assert!(has(&errors(u.clone()), "format", "at least 2"));
        u["format"] = json!("2");
        assert!(errors(u.clone()).is_empty());
        u["user-presence"] = json!("forever");
        assert!(has(&errors(u), "user-presence", "until-expiration"));

        let mut u = user();
        u["username"] = json!("Dev");
        assert!(has(&errors(u), "username", "isn't a username"));
        let mut u = user();
        u["email"] = json!("not an email");
        assert!(has(&errors(u), "email", "RFC 5322"));
        let mut u = user();
        u["ssh-keys"] = json!([]);
        let p = check(&obj(u)).unwrap();
        assert!(p.iter().any(|p| !p.error && p.at == "ssh-keys"));
        assert!(p.iter().all(|p| !p.error));
    }

    fn vset() -> Value {
        json!({"type": "validation-set", "authority-id": "abc", "account-id": "abc",
               "series": "16", "name": "base-set", "sequence": "4",
               "timestamp": "2026-11-27T10:00:00Z",
               "snaps": [{"name": "core24", "id": "dwTAh7MZZ01zyriOZErqd1JynQLiOGvM",
                          "presence": "required", "revision": "2307"}]})
    }

    #[test]
    fn validation_set_rules() {
        assert!(errors(vset()).is_empty());
        let mut v = vset();
        v["authority-id"] = json!("x");
        assert!(!has(&errors(v), "authority-id", ""), "a warning");
        let mut v = vset();
        v["name"] = json!("Base_Set");
        assert!(has(&errors(v), "name", "isn't a validation set name"));
        let mut v = vset();
        v["sequence"] = json!("0");
        assert!(has(&errors(v), "sequence", "1 or more"));
        let mut v = vset();
        v["snaps"][0]["presence"] = json!("invalid");
        assert!(has(&errors(v), "snaps[core24].revision", "invalid"));
        let mut v = vset();
        v["snaps"][0]["revision"] = json!("-1");
        assert!(has(&errors(v), "snaps[core24].revision", "above 0"));
        let mut v = vset();
        v["snaps"][0].as_object_mut().unwrap().remove("id");
        assert!(has(&errors(v), "snaps[core24].id", "required"));
        let mut v = vset();
        v.as_object_mut().unwrap().remove("snaps");
        assert!(has(&errors(v), "snaps", "required"));
        let mut v = vset();
        v.as_object_mut().unwrap().remove("timestamp");
        assert!(has(&errors(v), "timestamp", "required"));
        let mut v = vset();
        v["snaps"][0]["presence"] = json!("sometimes");
        assert!(has(
            &errors(v),
            "snaps[core24].presence",
            "required, optional or invalid"
        ));
    }

    #[test]
    fn classic_model_rules() {
        let classic = || {
            let mut m = model();
            m["classic"] = json!("true");
            m["distribution"] = json!("ubuntu");
            m
        };
        assert!(errors(classic()).is_empty());
        let mut m = classic();
        m.as_object_mut().unwrap().remove("distribution");
        assert!(has(
            &errors(m),
            "distribution",
            "required in a classic model"
        ));
        let mut m = classic();
        m["distribution"] = json!("Ubuntu");
        assert!(has(&errors(m), "distribution", "os-release ID"));
        let mut m = model();
        m["distribution"] = json!("ubuntu");
        assert!(has(&errors(m), "distribution", "only for a classic model"));
        // a kernel needs a gadget; neither is fine
        let mut m = classic();
        let snaps: Vec<Value> = m["snaps"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["type"] != "gadget")
            .cloned()
            .collect();
        m["snaps"] = json!(snaps);
        assert!(has(&errors(m), "snaps", "kernel only with a gadget"));
        let mut m = classic();
        let snaps: Vec<Value> = m["snaps"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["type"] != "gadget" && e["type"] != "kernel")
            .cloned()
            .collect();
        m["snaps"] = json!(snaps);
        assert!(errors(m).is_empty());
        // old style: no snaps
        let old = json!({"type": "model", "authority-id": "acme", "brand-id": "acme",
            "series": "16", "model": "desk", "classic": "true",
            "timestamp": "2026-11-27T10:00:00Z"});
        assert!(errors(old.clone()).is_empty());
        let mut m = old.clone();
        m["kernel"] = json!("pc-kernel");
        assert!(has(
            &errors(m),
            "kernel",
            "without the extended snaps header"
        ));
        let mut m = old.clone();
        m["base"] = json!("core24");
        assert!(has(&errors(m), "base", "without the extended snaps header"));
        let mut m = old;
        m["distribution"] = json!("ubuntu");
        assert!(has(&errors(m), "distribution", "only for a classic model"));
    }

    #[test]
    fn paths_into_entries() {
        let recs = "h\tmodel\tkiosk\ns\thello\nf\ttype\tapp\n";
        let set = |recs: &str, p: &str, v: &str, add: bool| set_at("model", recs, p, v, add);
        let json =
            |recs: &str| -> Value { serde_json::from_str(&write("model", recs).unwrap()).unwrap() };
        // a snap's modes, a list from commas; --add adds to it
        let r = set(recs, "snaps[hello].modes", "run,recover", false).unwrap();
        assert_eq!(json(&r)["snaps"][0]["modes"], json!(["run", "recover"]));
        let r = set(&r, "snaps[hello].modes", "install", true).unwrap();
        assert_eq!(
            json(&r)["snaps"][0]["modes"],
            json!(["run", "recover", "install"])
        );
        // a component: its presence alone, then a map
        let r = set(
            &r,
            "snaps[hello].components[extra].presence",
            "optional",
            false,
        )
        .unwrap();
        assert_eq!(
            json(&r)["snaps"][0]["components"]["extra"],
            json!("optional")
        );
        let r = set(&r, "snaps[hello].components[extra].modes", "run", false).unwrap();
        assert_eq!(
            json(&r)["snaps"][0]["components"]["extra"],
            json!({"presence": "optional", "modes": ["run"]})
        );
        // a validation set is made by its first key
        let r = set(
            &r,
            "validation-sets[acme/base].mode",
            "prefer-enforce",
            false,
        )
        .unwrap();
        let r = set(&r, "validation-sets[acme/base].sequence", "3", false).unwrap();
        assert_eq!(
            json(&r)["validation-sets"],
            json!([{"account-id": "acme", "name": "base", "sequence": "3", "mode": "prefer-enforce"}])
        );
        // a snap is not
        let e = set(recs, "snaps[nosuch].modes", "run", false).unwrap_err();
        assert!(e.1.contains("the assertion has no snap nosuch"), "{}", e.1);
        // a key the entry hasn't got, a path that isn't one, --add on a scalar
        let e = set(recs, "snaps[hello].colour", "red", false).unwrap_err();
        assert!(
            e.1.contains("no key 'colour'") && e.1.contains("modes"),
            "{}",
            e.1
        );
        assert!(set(recs, "snaps[hello]", "x", false)
            .unwrap_err()
            .1
            .contains("isn't a path"));
        assert!(set(recs, "snaps[hello].type", "app", true)
            .unwrap_err()
            .1
            .contains("use --set"));
        // a control's groups, by number
        let c = "h\tbrand-id\tacme\n";
        let r = set_at(
            "confdb-control",
            c,
            "groups[0].operators",
            "alice, bob",
            false,
        )
        .unwrap();
        let r = set_at(
            "confdb-control",
            &r,
            "groups[0].views",
            "acme/network/wifi",
            true,
        )
        .unwrap();
        let v: Value = serde_json::from_str(&write("confdb-control", &r).unwrap()).unwrap();
        assert_eq!(
            v["groups"],
            json!([{"operators": ["alice", "bob"], "views": ["acme/network/wifi"]}])
        );
        let e = set_at("confdb-control", c, "groups[2].views", "x", false).unwrap_err();
        assert!(e.1.contains("only 0 groups"), "{}", e.1);
    }

    #[test]
    fn nested_keys_round_trip() {
        // every nested key of a model, a validation set and a control
        // survives read and write as it was
        for (ty, text) in [
            (
                "model",
                r#"{"type":"model","authority-id":"a","brand-id":"a","model":"m","series":"16",
                "validation-sets":[{"account-id":"a","name":"s","sequence":"2","mode":"enforce"}],
                "snaps":[{"name":"hello","id":"X","type":"app","default-channel":"latest/stable","presence":"optional",
                  "modes":["run","recover"],"classic":"true",
                  "components":{"one":"optional","two":{"presence":"required","modes":["run"]}}}]}"#,
            ),
            (
                "validation-set",
                r#"{"type":"validation-set","authority-id":"a","account-id":"a","name":"s","series":"16","sequence":"1",
                "snaps":[{"name":"hello","id":"X","presence":"required","revision":"7",
                  "components":{"one":"invalid","two":{"presence":"required","revision":"3"}}}]}"#,
            ),
            (
                "confdb-control",
                r#"{"type":"confdb-control","brand-id":"a","model":"m","serial":"1",
                "groups":[{"operators":["alice"],"authentications":["operator-key","store"],"views":["a/network/wifi"]}]}"#,
            ),
        ] {
            let was: Value = serde_json::from_str(text).unwrap();
            let recs = read(text.as_bytes()).unwrap();
            let now: Value = serde_json::from_str(&write(ty, &recs).unwrap()).unwrap();
            assert_eq!(was, now, "{ty}");
        }
    }

    #[test]
    fn authorities() {
        let with = |h: &str, v: Value| {
            let mut m = model();
            m[h] = v;
            errors(m)
        };
        assert!(with("serial-authority", json!(["partner"])).is_empty());
        assert!(with("system-user-authority", json!("*")).is_empty());
        assert!(with(
            "preseed-authority",
            json!(["abcdefghijklmnopqrstuvwxyz012345"])
        )
        .is_empty());
        assert!(has(
            &with("serial-authority", json!(["*"])),
            "serial-authority",
            "can't be any account"
        ));
        assert!(has(
            &with("serial-authority", json!("*")),
            "serial-authority",
            "list of account IDs"
        ));
        assert!(has(
            &with("system-user-authority", json!(["*"])),
            "system-user-authority",
            "whole value"
        ));
        assert!(has(
            &with("preseed-authority", json!(["Not An Account"])),
            "preseed-authority",
            "isn't an account ID"
        ));
        // the old model format too
        let old = json!({"type": "model", "authority-id": "abc", "brand-id": "abc", "series": "16",
            "model": "old", "architecture": "amd64", "gadget": "pc", "kernel": "pc-kernel",
            "timestamp": "2024-01-01T00:00:00+00:00", "serial-authority": ["*"]});
        assert!(has(
            &errors(old),
            "serial-authority",
            "can't be any account"
        ));
        // "*" survives a round trip as a string
        let v = round_trip(
            r#"{"type":"model","authority-id":"a","brand-id":"a","model":"m","series":"16","system-user-authority":"*"}"#,
        );
        assert_eq!(v["system-user-authority"], json!("*"));
    }

    #[test]
    fn a_validation_set_without_an_account() {
        let mut m = model();
        m["validation-sets"] = json!([{"name": "base-set", "mode": "enforce"}]);
        assert!(errors(m.clone()).is_empty(), "{:?}", errors(m));
        // twice the brand's, once named and once not
        let brand = m["brand-id"].clone();
        m["validation-sets"] = json!([
            {"name": "base-set", "mode": "enforce"},
            {"account-id": brand, "name": "base-set", "mode": "enforce"}
        ]);
        assert!(has(&errors(m), "validation-sets[base-set].name", "twice"));
    }

    #[test]
    fn model_snap_modes_classic_and_components() {
        let with = |f: &str, v: Value| {
            let mut m = model();
            let mut e =
                json!({"name": "hello", "id": "mVyGrEwiqSi5PugCwyH7WgpoQLemtTd6", "type": "app"});
            e[f] = v;
            m["snaps"].as_array_mut().unwrap().push(e);
            errors(m)
        };
        assert!(with("modes", json!(["run", "ephemeral"])).is_empty());
        assert!(has(
            &with("modes", json!(["Run"])),
            "snaps[hello].modes",
            "isn't a mode"
        ));
        assert!(has(
            &with("modes", json!("run")),
            "snaps[hello].modes",
            "list of modes"
        ));
        assert!(has(
            &with("classic", json!("yes")),
            "snaps[hello].classic",
            "'true' or 'false'"
        ));
        assert!(with("components", json!({"extra": "optional"})).is_empty());
        assert!(with(
            "components",
            json!({"extra": {"presence": "required", "modes": ["run"]}})
        )
        .is_empty());
        assert!(has(
            &with(
                "components",
                json!({"extra": {"presence": "optional", "colour": "red"}})
            ),
            "snaps[hello].components.extra.colour",
            "isn't a key of a component"
        ));
        assert!(has(
            &with("components", json!({"extra": {"modes": ["run"]}})),
            "snaps[hello].components.extra.presence",
            "is required"
        ));
        assert!(has(
            &with(
                "components",
                json!({"extra": {"presence": "optional", "modes": ["recover"]}})
            ),
            "snaps[hello].components.extra.modes",
            "isn't one of hello's modes"
        ));
        assert!(has(
            &with("components", json!({"extra": "invalid"})),
            "snaps[hello].components.extra.presence",
            "required or optional"
        ));
    }

    #[test]
    fn old_format_snaps() {
        let old = |h: &str, v: Value| {
            let mut m = json!({"type": "model", "authority-id": "abc", "brand-id": "abc", "series": "16",
                "model": "old", "architecture": "amd64", "gadget": "pc=18", "kernel": "pc-kernel",
                "timestamp": "2024-01-01T00:00:00+00:00"});
            m[h] = v;
            errors(m)
        };
        assert!(old("required-snaps", json!(["hello"])).is_empty());
        assert!(has(
            &old("gadget", json!("pc=18/stable")),
            "gadget",
            "a track alone"
        ));
        assert!(has(
            &old("kernel", json!("pc-kernel=edge")),
            "kernel",
            "takes a track"
        ));
        assert!(has(
            &old("gadget", json!("PC")),
            "gadget",
            "isn't a snap name"
        ));
        assert!(has(
            &old("required-snaps", json!(["Hello"])),
            "required-snaps",
            "isn't a snap name"
        ));
    }

    #[test]
    fn formats_and_string_headers() {
        let mut u = user();
        u["format"] = json!("9");
        assert!(has(&errors(u), "format", "at most 2"));
        let mut m = model();
        m["format"] = json!("1");
        assert!(has(&errors(m), "format", "at most 0"));
        let mut m = model();
        m["store"] = json!(["a-store"]);
        assert!(has(&errors(m), "store", "must be a string"));
        let mut m = model();
        m["display-name"] = json!(["Kiosk"]);
        assert!(has(&errors(m), "display-name", "must be a string"));
        let mut c = control();
        c["model"] = json!("not a model");
        assert!(has(&errors(c), "model", "isn't a model name"));
    }

    #[test]
    fn validation_set_components() {
        let with = |comps: Value, rev: bool| {
            let mut v = vset();
            if !rev {
                v["snaps"][0].as_object_mut().unwrap().remove("revision");
            }
            v["snaps"][0]["components"] = comps;
            errors(v)
        };
        assert!(with(
            json!({"extra": {"presence": "required", "revision": "3"}}),
            true
        )
        .is_empty());
        assert!(with(json!({"extra": "optional"}), false).is_empty());
        assert!(with(json!({"extra": "invalid"}), true).is_empty());
        assert!(has(
            &with(json!({"extra": "required"}), true),
            "snaps[core24].components.extra.revision",
            "required since core24 has a revision"
        ));
        assert!(has(
            &with(
                json!({"extra": {"presence": "invalid", "revision": "3"}}),
                true
            ),
            "snaps[core24].components.extra.revision",
            "presence is invalid"
        ));
        assert!(has(
            &with(
                json!({"extra": {"presence": "required", "revision": "3"}}),
                false
            ),
            "snaps[core24].components.extra.revision",
            "core24 has no revision"
        ));
        // a map names its presence
        assert!(has(
            &with(json!({"extra": {"revision": "3"}}), true),
            "snaps[core24].components.extra.presence",
            "is required"
        ));
        assert!(has(
            &with(json!({"extra": "sometimes"}), false),
            "snaps[core24].components.extra.presence",
            "required, optional or invalid"
        ));
        assert!(has(
            &with(json!(["extra"]), false),
            "snaps[core24].components",
            "map of components"
        ));
    }

    #[test]
    fn channels() {
        assert_eq!(channel_has_track("stable"), Ok(false));
        assert_eq!(channel_has_track("stable/fix"), Ok(false));
        assert_eq!(channel_has_track("24"), Ok(true));
        assert_eq!(channel_has_track("24/stable"), Ok(true));
        assert_eq!(channel_has_track("latest/edge/fix"), Ok(true));
        assert!(channel_has_track("24/bogus").is_err());
        assert!(channel_has_track("a//b").is_err());
    }

    #[test]
    fn times() {
        assert_eq!(rfc3339("1970-01-01T00:00:00Z"), Some(0));
        assert_eq!(rfc3339("1970-01-01T01:00:00+01:00"), Some(0));
        assert_eq!(rfc3339("2024-04-19T08:42:32+00:00"), Some(1713516152));
        assert_eq!(
            rfc3339("2026-11-27T10:00:00.123Z"),
            rfc3339("2026-11-27T10:00:00Z")
        );
        assert_eq!(rfc3339("2026-11-27 10:00:00Z"), None);
        assert_eq!(rfc3339("2026-13-27T10:00:00Z"), None);
        assert_eq!(
            year_later("2024-02-29T00:00:00Z"),
            rfc3339("2025-03-01T00:00:00Z")
        );
    }

    #[test]
    fn names() {
        assert!(valid_snap_name("pc-kernel"));
        assert!(!valid_snap_name("pc--kernel"));
        assert!(!valid_snap_name("123"));
        assert!(!valid_snap_name("a"));
        assert!(valid_username("dev.ops_1"));
        assert!(!valid_username("-dev"));
    }

    #[test]
    fn check_lines_show_control_characters() {
        let p = [Problem {
            error: true,
            at: "mo\x1bdel".into(),
            msg: "'pi\x07\t5' isn't a model name".into(),
        }];
        assert_eq!(
            check_lines(&p),
            "error\tmo\\x1bdel\t'pi\\x07 5' isn't a model name\n"
        );
    }

    #[test]
    fn problems_as_data() {
        let p = problems(b"{ not json");
        assert_eq!(p.len(), 1);
        assert!(p[0].error && p[0].at == "-" && p[0].msg.starts_with("not a JSON draft"));
        let p = problems(br#"{"type": "model", "series": "16"}"#);
        assert!(p.iter().any(|p| p.error && p.at == "model"), "{p:?}");
    }
}
