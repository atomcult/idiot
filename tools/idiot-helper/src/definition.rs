//! `idiot-helper definition` - read and check a classic image definition,
//! the YAML file `ubuntu-image classic` builds from.
//!
//!   read <file>    the definition as records, one per line:
//!                    t  definition
//!                    h  <path>  <value>   a scalar; <path> is the keys
//!                                         joined with dots, a list's
//!                                         entries numbered from 0
//!                    x  <path>  <json>    a scalar holding a tab or a
//!                                         line break, as a JSON string
//!   check <file>   the structural problems, one per line:
//!                    e  <key>  <message>  an error
//!                    w  <key>  <message>  a warning
//!   key <path>     the type a value at <path> has (text, number, mode,
//!                  boolean, document), or exit 1: no such key, or one
//!                  that holds a list or a mapping
//!   write [--base <file>] [--rebase <old-dir> <new-dir>]
//!                  records on stdin (read's h and x; `f <path> <file>`
//!                  is the file's text; an empty value, or `d <path>`,
//!                  removes the key) to YAML on stdout: block
//!                  style, the top-level keys in ubuntu-image's order,
//!                  nothing empty. With --base the records are applied
//!                  over that definition, whose other parts are kept as
//!                  they are. --rebase rewrites the relative paths idiot
//!                  knows (model-assertion, a directory or prebuilt
//!                  gadget's url, a file:// tarball, copy-file sources)
//!                  so they name the same files from <new-dir>.
//!
//! A definition is read as ubuntu-image (YAML 1.1) reads it: `0755` is an
//! octal number and `yes` a truth value, and both are written back as
//! they were found.
//!
//! Exit status: 0 ok (check: no errors), 1 not a definition (check: at
//! least one error), 2 usage or an unreadable file. sh owns the wording
//! around these lines, and the checks that need the filesystem or a model.

use std::io::{Read, Write};
use std::path::{Component, Path, PathBuf};

use yaml_rust2::parser::{Event, EventReceiver, Parser};
use yaml_rust2::scanner::TScalarStyle;
use yaml_rust2::yaml::Hash;
use yaml_rust2::{Yaml, YamlEmitter};

use crate::schema::{self, Ty};

const USAGE: &str = "usage: idiot-helper definition read <file>
       idiot-helper definition check <file>
       idiot-helper definition key <path>
       idiot-helper definition write [--base <file>] [--rebase <old-dir> <new-dir>]";

type Res<T> = Result<T, (u8, String)>;

pub use crate::schema::{ARCHES, CLASSES, GADGET_TYPES};
pub const ROOTFS_SOURCES: &[&str] = &["seed", "tarball", "archive-tasks"];
/// Artifacts that are disks: they need a gadget.
pub const DISK_ARTIFACTS: &[&str] = &["img", "iso", "qcow2"];

const TOP_KEYS: &[&str] = &[
    "name",
    "display-name",
    "revision",
    "architecture",
    "series",
    "class",
    "kernel",
    "gadget",
    "model-assertion",
    "rootfs",
    "customization",
    "artifacts",
];
pub const ARTIFACT_KEYS: &[&str] = &[
    "img",
    "iso",
    "qcow2",
    "manifest",
    "manifest-v2",
    "filelist",
    "changelog",
    "rootfs-tarball",
];

pub fn run(args: &[String]) -> u8 {
    let a: Vec<&str> = args.iter().map(String::as_str).collect();
    if a.first() == Some(&"write") {
        return run_write(&a[1..]);
    }
    if let ["key", path] = a.as_slice() {
        return match schema::scalar_type(path) {
            Some(t) => {
                println!("{}", t.name());
                0
            }
            None => 1,
        };
    }
    let (check, path) = match a.as_slice() {
        ["read", path] => (false, path),
        ["check", path] => (true, path),
        _ => {
            eprintln!("{USAGE}");
            return 2;
        }
    };
    let res = std::fs::read(path)
        .map_err(|e| (2, format!("can't read {path}: {e}")))
        .and_then(|b| parse(&b))
        .and_then(|doc| {
            if check {
                let problems = problems(&doc);
                let failed = problems.iter().any(|p| p.error);
                Ok((problem_lines(&problems), u8::from(failed)))
            } else {
                records(&doc).map(|out| (out, 0))
            }
        });
    match res {
        Ok((out, code)) => {
            if std::io::stdout().lock().write_all(out.as_bytes()).is_err() {
                return 2;
            }
            code
        }
        Err((code, msg)) => {
            eprintln!("idiot-helper definition: {}", idiot_ui::show_controls(&msg));
            code
        }
    }
}

fn run_write(mut a: &[&str]) -> u8 {
    let mut base = None;
    let mut rebase = None;
    loop {
        match a {
            ["--base", f, rest @ ..] => {
                base = Some(*f);
                a = rest;
            }
            ["--rebase", old, new, rest @ ..] => {
                rebase = Some((PathBuf::from(old), PathBuf::from(new)));
                a = rest;
            }
            [] => break,
            _ => {
                eprintln!("{USAGE}");
                return 2;
            }
        }
    }
    let res = (|| {
        let doc = match base {
            Some(f) => {
                let b = std::fs::read(f).map_err(|e| (2, format!("can't read {f}: {e}")))?;
                parse(&b)?
            }
            None => Yaml::Hash(Hash::new()),
        };
        let mut records = String::new();
        std::io::stdin()
            .read_to_string(&mut records)
            .map_err(|e| (2, format!("can't read the records: {e}")))?;
        let doc = apply(doc, &records)?;
        let doc = match &rebase {
            Some((old, new)) => rebased(doc, old, new),
            None => doc,
        };
        emit(&doc)
    })();
    match res {
        Ok(out) => {
            if std::io::stdout().lock().write_all(out.as_bytes()).is_err() {
                return 2;
            }
            0
        }
        Err((code, msg)) => {
            eprintln!("idiot-helper definition: {}", idiot_ui::show_controls(&msg));
            code
        }
    }
}

/// The definition as YAML: block style, the top-level keys in
/// ubuntu-image's order (others after them), text over several lines as
/// a literal block.
pub fn emit(doc: &Yaml) -> Res<String> {
    let doc = match doc {
        Yaml::Hash(h) => {
            let mut ordered = Hash::new();
            for k in TOP_KEYS {
                let key = Yaml::String((*k).to_string());
                if let Some(v) = h.get(&key) {
                    ordered.insert(key, v.clone());
                }
            }
            for (k, v) in h {
                if !ordered.contains_key(k) {
                    ordered.insert(k.clone(), v.clone());
                }
            }
            Yaml::Hash(ordered)
        }
        other => other.clone(),
    };
    let mut out = String::new();
    let mut e = YamlEmitter::new(&mut out);
    e.multiline_strings(true);
    e.dump(&doc)
        .map_err(|e| (1, format!("can't be written as YAML: {e}")))?;
    let out = out.strip_prefix("---\n").unwrap_or(&out).to_string();
    Ok(out + "\n")
}

/// The words ubuntu-image's YAML reads as a truth value.
fn truth(text: &str) -> Option<bool> {
    match text {
        "y" | "Y" | "yes" | "Yes" | "YES" | "on" | "On" | "ON" | "true" | "True" | "TRUE" => {
            Some(true)
        }
        "n" | "N" | "no" | "No" | "NO" | "off" | "Off" | "OFF" | "false" | "False" | "FALSE" => {
            Some(false)
        }
        _ => None,
    }
}

/// A mode as typed (`755`, `0755`, `0o755`): its octal digits.
fn mode(text: &str) -> Option<u32> {
    let digits = text.strip_prefix("0o").unwrap_or(text);
    if digits.is_empty() || digits.len() > 5 || !digits.bytes().all(|b| (b'0'..=b'7').contains(&b))
    {
        return None;
    }
    u32::from_str_radix(digits, 8).ok().filter(|m| *m <= 0o7777)
}

/// The value of a record as YAML, with the type its key has: text unless
/// the schema says a number, a mode or a truth value. A key the schema
/// doesn't have is text. Fails for a value that doesn't fit the type.
fn typed(path: &str, text: &str) -> Res<Yaml> {
    let bad = |takes: &str| (1, format!("'{path}' takes {takes}, not '{text}'"));
    Ok(match schema::scalar_type(path) {
        Some(Ty::Int) => Yaml::Integer(text.parse::<i64>().map_err(|_| bad("a whole number"))?),
        Some(Ty::Bool) => Yaml::Boolean(truth(text).ok_or_else(|| bad("true or false"))?),
        // written as ubuntu-image reads an octal number: 0755
        Some(Ty::Mode) => Yaml::Real(format!(
            "{:04o}",
            mode(text).ok_or_else(|| bad("a mode in octal, such as 0755"))?
        )),
        _ => Yaml::String(text.into()),
    })
}

fn empty(v: &Yaml) -> bool {
    match v {
        Yaml::Null | Yaml::BadValue => true,
        Yaml::String(s) => s.is_empty(),
        Yaml::Hash(h) => h.is_empty(),
        Yaml::Array(a) => a.is_empty(),
        _ => false,
    }
}

/// Apply records (read's lines) over `doc`.
pub fn apply(mut doc: Yaml, records: &str) -> Res<Yaml> {
    for line in records.lines() {
        let mut f = line.splitn(3, '\t');
        let (kind, path, value) = (f.next().unwrap_or(""), f.next(), f.next());
        let (path, value) = match (kind, path, value) {
            ("t" | "", ..) => continue,
            ("h", Some(p), v) => (p, Some(v.unwrap_or("").to_string())),
            ("x", Some(p), Some(v)) => (
                p,
                Some(
                    serde_json::from_str::<String>(v)
                        .map_err(|_| (1, format!("'{p}': not a JSON string")))?,
                ),
            ),
            // a document's text, from a file
            ("f", Some(p), Some(file)) => (
                p,
                Some(
                    std::fs::read_to_string(file)
                        .map_err(|e| (2, format!("'{p}': can't read {file}: {e}")))?,
                ),
            ),
            ("d", Some(p), _) => (p, None),
            _ => return Err((1, format!("not a record: {line}"))),
        };
        let segs: Vec<&str> = path.split('.').collect();
        if segs.iter().any(|s| s.is_empty()) {
            return Err((1, format!("'{path}' isn't a path")));
        }
        let value = match value.filter(|v| !v.is_empty()) {
            Some(v) => Some(typed(path, &v)?),
            None => None,
        };
        set(&mut doc, &segs, value, path)?;
    }
    Ok(doc)
}

/// Set (or with None remove) the scalar at `segs` below `node`, making
/// the mappings and lists on the way; what a removal leaves empty goes
/// too. A mapping or list is never replaced by a scalar, nor the reverse.
fn set(node: &mut Yaml, segs: &[&str], value: Option<Yaml>, path: &str) -> Res<()> {
    let (seg, rest) = (segs[0], &segs[1..]);
    let index = seg
        .parse::<usize>()
        .ok()
        .filter(|_| !matches!(node, Yaml::Hash(_)));
    if empty(node) && !matches!(node, Yaml::Hash(_) | Yaml::Array(_)) {
        if value.is_none() {
            return Ok(());
        }
        *node = if index.is_some() {
            Yaml::Array(Vec::new())
        } else {
            Yaml::Hash(Hash::new())
        };
    }
    match (node, index) {
        (Yaml::Array(a), Some(i)) => {
            if i > a.len() {
                return Err((1, format!("'{path}': entry {i} comes after a missing one")));
            }
            if i == a.len() {
                if value.is_none() {
                    return Ok(());
                }
                a.push(Yaml::Null);
            }
            set_child(&mut a[i], rest, value, path)?;
            if empty(&a[i]) {
                a.remove(i);
            }
        }
        (Yaml::Hash(h), None) => {
            let key = Yaml::String(seg.to_string());
            if !h.contains_key(&key) {
                if value.is_none() {
                    return Ok(());
                }
                h.insert(key.clone(), Yaml::Null);
            }
            let Some(child) = h.get_mut(&key) else {
                return Ok(());
            };
            set_child(child, rest, value, path)?;
            if empty(child) {
                h.remove(&key);
            }
        }
        (Yaml::Array(_), None) => {
            return Err((1, format!("'{path}': '{seg}' isn't an entry of a list")))
        }
        _ => return Err((1, format!("'{path}': '{seg}' is below a plain value"))),
    }
    Ok(())
}

fn set_child(child: &mut Yaml, rest: &[&str], value: Option<Yaml>, path: &str) -> Res<()> {
    if !rest.is_empty() {
        return set(child, rest, value, path);
    }
    if matches!(child, Yaml::Hash(_) | Yaml::Array(_)) && !empty(child) && value.is_some() {
        return Err((
            1,
            format!("'{path}' holds other keys: it isn't a plain value"),
        ));
    }
    *child = value.unwrap_or(Yaml::Null);
    Ok(())
}

/// `p` without `.` and `..` (not resolving links: the files may not be
/// there yet).
fn lexical(p: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::ParentDir => {
                out.pop();
            }
            c => out.push(c),
        }
    }
    out
}

/// A local path of a definition in `old`, as one that names the same file
/// from `new`: relative when the file is in or below `new`, else
/// absolute. A URL (but file://) and an absolute path stay.
fn rebase_one(v: &str, old: &Path, new: &Path) -> String {
    let (scheme, rel) = match v.strip_prefix("file://") {
        Some(r) => ("file://", r),
        None => ("", v),
    };
    if rel.is_empty() || (scheme.is_empty() && rel.contains("://")) || Path::new(rel).is_absolute()
    {
        return v.to_string();
    }
    let at = lexical(&old.join(rel));
    let shown = match at.strip_prefix(lexical(new)) {
        Ok(r) if r.as_os_str().is_empty() => ".".into(),
        Ok(r) => r.to_string_lossy().into_owned(),
        Err(_) => at.to_string_lossy().into_owned(),
    };
    format!("{scheme}{shown}")
}

fn rebased(mut doc: Yaml, old: &Path, new: &Path) -> Yaml {
    let fix = |v: &mut Yaml| {
        if let Yaml::String(s) = v {
            *s = rebase_one(s, old, new);
        }
    };
    let key = |k: &str| Yaml::String(k.to_string());
    let Yaml::Hash(top) = &mut doc else {
        return doc;
    };
    if let Some(v) = top.get_mut(&key("model-assertion")) {
        fix(v);
    }
    if let Some(Yaml::Hash(g)) = top.get_mut(&key("gadget")) {
        let local = matches!(
            g.get(&key("type")).and_then(Yaml::as_str),
            Some("directory" | "prebuilt")
        );
        if let (true, Some(v)) = (local, g.get_mut(&key("url"))) {
            fix(v);
        }
    }
    if let Some(Yaml::Hash(fs)) = top.get_mut(&key("rootfs")) {
        if let Some(Yaml::Hash(tb)) = fs.get_mut(&key("tarball")) {
            if let Some(v) = tb.get_mut(&key("url")) {
                if v.as_str().is_some_and(|s| s.starts_with("file://")) {
                    fix(v);
                }
            }
        }
    }
    if let Some(Yaml::Hash(c)) = top.get_mut(&key("customization")) {
        if let Some(Yaml::Hash(m)) = c.get_mut(&key("manual")) {
            if let Some(Yaml::Array(files)) = m.get_mut(&key("copy-file")) {
                for f in files {
                    if let Yaml::Hash(f) = f {
                        if let Some(v) = f.get_mut(&key("source")) {
                            fix(v);
                        }
                    }
                }
            }
        }
    }
    doc
}

/// Builds the tree as yaml-rust2's own loader does, but keeps the text
/// of a plain scalar that ubuntu-image's YAML 1.1 reads differently from
/// YAML 1.2 (as `Yaml::Real`, which is written back as it is): a number
/// with a leading zero or a `+`, and the truth words `yes`, `no`, `on`,
/// `off`. So `0755` stays an octal number and `yes` a truth value.
#[derive(Default)]
struct Loader {
    docs: Vec<Yaml>,
    stack: Vec<(Yaml, usize)>,
    keys: Vec<Yaml>,
    anchors: std::collections::BTreeMap<usize, Yaml>,
}

impl Loader {
    fn insert(&mut self, node: (Yaml, usize)) {
        if node.1 > 0 {
            self.anchors.insert(node.1, node.0.clone());
        }
        let Some(parent) = self.stack.last_mut() else {
            self.stack.push(node);
            return;
        };
        match &mut parent.0 {
            Yaml::Array(v) => v.push(node.0),
            Yaml::Hash(h) => {
                if let Some(cur) = self.keys.last_mut() {
                    if cur.is_badvalue() {
                        *cur = node.0;
                    } else {
                        let key = std::mem::replace(cur, Yaml::BadValue);
                        h.insert(key, node.0);
                    }
                }
            }
            _ => {}
        }
    }

    fn plain(text: String) -> Yaml {
        let digits = text.strip_prefix(['+', '-']).unwrap_or(&text);
        let odd_number = (text.starts_with('+') || (digits.len() > 1 && digits.starts_with('0')))
            && digits.bytes().all(|b| b.is_ascii_digit());
        match Yaml::from_str(&text) {
            Yaml::Integer(_) if odd_number => Yaml::Real(text),
            Yaml::String(s) if truth(&s).is_some() => Yaml::Real(s),
            other => other,
        }
    }
}

impl EventReceiver for Loader {
    fn on_event(&mut self, ev: Event) {
        match ev {
            Event::DocumentEnd => {
                let doc = self.stack.pop().map_or(Yaml::BadValue, |n| n.0);
                self.docs.push(doc);
            }
            Event::SequenceStart(aid, _) => self.stack.push((Yaml::Array(Vec::new()), aid)),
            Event::MappingStart(aid, _) => {
                self.stack.push((Yaml::Hash(Hash::new()), aid));
                self.keys.push(Yaml::BadValue);
            }
            Event::SequenceEnd => {
                if let Some(node) = self.stack.pop() {
                    self.insert(node);
                }
            }
            Event::MappingEnd => {
                self.keys.pop();
                if let Some(node) = self.stack.pop() {
                    self.insert(node);
                }
            }
            Event::Scalar(v, style, aid, tag) => {
                let node = if style != TScalarStyle::Plain {
                    Yaml::String(v)
                } else if tag.is_some() {
                    // an explicit tag says what it is: YAML 1.2's reading
                    Yaml::from_str(&v)
                } else {
                    Self::plain(v)
                };
                self.insert((node, aid));
            }
            Event::Alias(id) => {
                let node = self.anchors.get(&id).cloned().unwrap_or(Yaml::BadValue);
                self.insert((node, 0));
            }
            _ => {}
        }
    }
}

/// The file's one YAML document, when it is an image definition: a mapping
/// with a `class` or a `rootfs` key (so another YAML file is told apart
/// from a definition with mistakes in it).
pub fn parse(bytes: &[u8]) -> Res<Yaml> {
    let text = std::str::from_utf8(bytes).map_err(|_| (1, "not UTF-8 text".to_string()))?;
    let mut loader = Loader::default();
    Parser::new_from_str(text)
        .load(&mut loader, true)
        .map_err(|e| (1, format!("not valid YAML: {e}")))?;
    let mut docs = loader.docs;
    if docs.len() != 1 {
        return Err((1, "not one YAML document".into()));
    }
    let doc = docs.remove(0);
    let Yaml::Hash(h) = &doc else {
        return Err((1, "not a YAML mapping".into()));
    };
    let has = |k: &str| h.keys().any(|key| key.as_str() == Some(k));
    if !has("class") && !has("rootfs") {
        return Err((1, "no class or rootfs key".into()));
    }
    Ok(doc)
}

/// A scalar as the text the definition means: YAML's own types aren't
/// kept apart, since every value idiot reads is a name, a path or a URL.
fn scalar(v: &Yaml) -> Option<String> {
    match v {
        Yaml::String(s) | Yaml::Real(s) => Some(s.clone()),
        Yaml::Integer(i) => Some(i.to_string()),
        Yaml::Boolean(b) => Some(b.to_string()),
        Yaml::Null => Some(String::new()),
        _ => None,
    }
}

fn records(doc: &Yaml) -> Res<String> {
    let mut out = String::from("t\tdefinition\n");
    walk(doc, "", &mut out)?;
    Ok(out)
}

fn walk(v: &Yaml, path: &str, out: &mut String) -> Res<()> {
    match v {
        Yaml::Hash(h) => {
            for (k, child) in h {
                let key = scalar(k).ok_or((1, format!("a key under '{path}' isn't a scalar")))?;
                // a path is split on dots and read by line
                if key.is_empty() || key.contains(['.', '\t', '\n', '\r']) {
                    return Err((1, format!("the key '{key}' can't be read")));
                }
                walk(child, &join(path, &key), out)?;
            }
        }
        Yaml::Array(items) => {
            for (i, child) in items.iter().enumerate() {
                walk(child, &join(path, &i.to_string()), out)?;
            }
        }
        _ => {
            let Some(s) = scalar(v) else {
                return Err((1, format!("'{path}' can't be read")));
            };
            if s.contains(['\t', '\n', '\r']) {
                let json = serde_json::Value::String(s).to_string();
                out.push_str(&format!("x\t{path}\t{json}\n"));
            } else {
                out.push_str(&format!("h\t{path}\t{s}\n"));
            }
        }
    }
    Ok(())
}

fn join(path: &str, key: &str) -> String {
    if path.is_empty() {
        key.to_string()
    } else {
        format!("{path}.{key}")
    }
}

#[derive(Debug, PartialEq)]
pub struct Problem {
    pub error: bool,
    pub at: String,
    pub msg: String,
}

fn problem_lines(problems: &[Problem]) -> String {
    problems
        .iter()
        .map(|p| {
            format!(
                "{}\t{}\t{}\n",
                if p.error { "e" } else { "w" },
                idiot_ui::show_controls(&p.at),
                idiot_ui::show_controls(&p.msg)
            )
        })
        .collect()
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

fn get<'a>(v: &'a Yaml, key: &str) -> Option<&'a Yaml> {
    match v {
        Yaml::Hash(h) => h
            .iter()
            .find(|(k, _)| k.as_str() == Some(key))
            .map(|(_, v)| v),
        _ => None,
    }
}

/// The node at `path` (keys joined with dots, a list's entries numbered
/// from 0), if the definition has one.
pub fn at<'a>(doc: &'a Yaml, path: &str) -> Option<&'a Yaml> {
    let mut v = doc;
    for seg in path.split('.') {
        v = match v {
            Yaml::Hash(_) => get(v, seg)?,
            Yaml::Array(a) => a.get(seg.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(v)
}

/// The scalar at `path` as text, when there is one that isn't blank.
pub fn text_at(doc: &Yaml, path: &str) -> Option<String> {
    at(doc, path)
        .and_then(scalar)
        .filter(|s| !s.trim().is_empty())
}

/// A key's value as text, when it is a scalar that isn't blank.
fn text(v: &Yaml, key: &str) -> Option<String> {
    get(v, key)
        .and_then(scalar)
        .filter(|s| !s.trim().is_empty())
}

fn is_map(v: Option<&Yaml>) -> bool {
    matches!(v, Some(Yaml::Hash(_)))
}

/// Everything the schema says of the tree below `v` (at `path`): a key
/// it doesn't have is a warning, at any depth; a value of the wrong
/// type or outside its key's fixed values is an error; so is a list
/// entry without a field its key requires.
fn by_schema(v: &Yaml, path: &str, r: &mut Report) {
    let pat = schema::pattern(path);
    match v {
        Yaml::Hash(h) => {
            let known = schema::children(&pat);
            for (k, child) in h {
                let key = scalar(k).unwrap_or_default();
                let at = join(path, &key);
                if known.contains(&key.as_str()) {
                    by_schema(child, &at, r);
                } else {
                    r.warning(&at, "idiot doesn't know this key (ubuntu-image may)");
                }
            }
        }
        Yaml::Array(items) => match schema::key(path) {
            Some((k, false)) if k.ty == Ty::Entries => {
                let fields = schema::entry_keys(k.path);
                for (i, item) in items.iter().enumerate() {
                    let at = join(path, &i.to_string());
                    if !matches!(item, Yaml::Hash(_)) {
                        r.error(&at, "isn't a mapping");
                        continue;
                    }
                    for f in fields.iter().filter(|f| f.required) {
                        let name = f.path.rsplit('.').next().unwrap_or_default();
                        if text(item, name).is_none() {
                            r.error(&join(&at, name), "is missing or blank");
                        }
                    }
                    by_schema(item, &at, r);
                }
            }
            Some((k, false)) if k.ty == Ty::Words => {
                for (i, item) in items.iter().enumerate() {
                    if matches!(item, Yaml::Hash(_) | Yaml::Array(_)) {
                        r.error(&join(path, &i.to_string()), "isn't a plain value");
                    }
                }
            }
            _ => r.error(path, "is a list: it takes one value"),
        },
        Yaml::Null | Yaml::BadValue => {}
        _ => {
            let Some((k, false)) = schema::key(path) else {
                return;
            };
            let s = scalar(v).unwrap_or_default();
            let fits = match k.ty {
                Ty::Int => {
                    matches!(v, Yaml::Integer(_))
                        || (matches!(v, Yaml::Real(_)) && s.parse::<i64>().is_ok())
                }
                Ty::Bool => {
                    matches!(v, Yaml::Boolean(_))
                        || (matches!(v, Yaml::Real(_)) && truth(&s).is_some())
                }
                // a quoted mode isn't a number to ubuntu-image
                Ty::Mode => !matches!(v, Yaml::String(_)) && s.parse::<u32>().is_ok(),
                Ty::Words | Ty::Entries => false,
                Ty::Str | Ty::Doc => true,
            };
            if !fits {
                let takes = match k.ty {
                    Ty::Int => "a whole number",
                    Ty::Bool => "true or false",
                    Ty::Mode => "a mode in octal, such as 0755",
                    Ty::Words | Ty::Entries => "a list",
                    Ty::Str | Ty::Doc => "text",
                };
                // never the value: it may be one that must stay private
                r.error(path, format!("takes {takes}"));
            } else {
                // ubuntu-image takes a pocket capitalised too
                let pocket =
                    k.path.ends_with("pocket") && k.values.contains(&s.to_lowercase().as_str());
                let allowed = k.values.is_empty() || k.values.contains(&s.as_str()) || pocket;
                if !allowed && !k.secret {
                    r.error(path, format!("is '{s}', not {}", list(k.values)));
                }
            }
        }
    }
}

/// A required key that is missing from a mapping the definition has
/// (the definition itself, its gadget, the root filesystem's source).
/// Artifacts' names have their own check.
fn required(doc: &Yaml, r: &mut Report) {
    for k in schema::KEYS {
        if !k.required || k.path.contains("[]") || k.path.starts_with("artifacts.") {
            continue;
        }
        let parent = k.path.rsplit_once('.').map_or("", |(p, _)| p);
        if !parent.is_empty() && !matches!(at(doc, parent), Some(Yaml::Hash(_))) {
            continue;
        }
        let missing = match at(doc, k.path) {
            Some(Yaml::Array(a)) => a.is_empty(),
            Some(v) => scalar(v).is_none_or(|s| s.trim().is_empty()),
            None => true,
        };
        if missing {
            r.error(k.path, "is missing or blank");
        }
    }
}

/// The rules between keys that ubuntu-image checks itself (classic.go:
/// validateExtraPPAs, validateManual*, the struct tags' patterns).
fn cross_checks(doc: &Yaml, r: &mut Report) {
    let entries = |path: &str| -> Vec<(String, &Yaml)> {
        match at(doc, path) {
            Some(Yaml::Array(a)) => a
                .iter()
                .enumerate()
                .map(|(i, e)| (format!("{path}.{i}"), e))
                .collect(),
            _ => Vec::new(),
        }
    };
    let word = |s: &str| {
        !s.is_empty()
            && s.chars()
                .all(|c| c.is_ascii_alphanumeric() || "_.+-".contains(c))
    };
    for (at, ppa) in entries("customization.extra-ppas") {
        if let Some(name) = text(ppa, "name") {
            if !name
                .split_once('/')
                .is_some_and(|(o, n)| word(o) && word(n))
            {
                r.error(&join(&at, "name"), format!("'{name}' isn't <owner>/<name>"));
            }
        }
        if let Some(auth) = text(ppa, "auth") {
            // never the value
            if !auth.split_once(':').is_some_and(|(u, p)| {
                word(u) && !p.is_empty() && p.chars().all(|c| c.is_ascii_alphanumeric())
            }) {
                r.error(&join(&at, "auth"), "isn't <user>:<password>");
            }
            if text(ppa, "fingerprint").is_none() {
                r.error(
                    &join(&at, "fingerprint"),
                    "is missing: a private PPA needs its signing key's fingerprint",
                );
            }
        }
    }
    for (list, field) in [
        ("customization.manual.make-dirs", "path"),
        ("customization.manual.copy-file", "destination"),
        ("customization.manual.touch-file", "path"),
    ] {
        for (at, e) in entries(list) {
            if let Some(p) = text(e, field) {
                if !p.starts_with('/') || p.contains("/../") {
                    r.error(
                        &join(&at, field),
                        format!("'{p}' isn't an absolute path in the image"),
                    );
                }
            }
        }
    }
    if let Some(sum) = text_at(doc, "rootfs.tarball.sha256sum") {
        if sum.len() != 64 || !sum.bytes().all(|b| b.is_ascii_hexdigit()) {
            r.error(
                "rootfs.tarball.sha256sum",
                "isn't a SHA256: 64 hexadecimal digits",
            );
        }
    }
    if matches!(at(doc, "artifacts.iso"), Some(Yaml::Array(a)) if !a.is_empty()) {
        r.warning(
            "artifacts.iso",
            "ubuntu-image no longer builds ISO artifacts (it did before 2025)",
        );
    }
}

/// "a, b or c".
fn list(words: &[&str]) -> String {
    match words {
        [] => String::new(),
        [one] => (*one).to_string(),
        [head @ .., last] => format!("{} or {last}", head.join(", ")),
    }
}

/// Every structural problem in a definition: what `idiot image check`
/// reports before it looks at the filesystem or a model.
pub fn problems(doc: &Yaml) -> Vec<Problem> {
    let mut r = Report(Vec::new());
    by_schema(doc, "", &mut r);
    required(doc, &mut r);
    cross_checks(doc, &mut r);

    let gadget = get(doc, "gadget");
    match gadget {
        None | Some(Yaml::Null) => {}
        Some(g @ Yaml::Hash(_)) => {
            // ubuntu-image: a prebuilt gadget may come without a url
            // (classic.go validateGadget)
            if text(g, "url").is_none() && text(g, "type").as_deref() != Some("prebuilt") {
                r.error("gadget.url", "is missing or blank");
            }
        }
        Some(_) => r.error("gadget", "isn't a mapping"),
    }
    let has_gadget = is_map(gadget);

    match get(doc, "rootfs") {
        Some(fs @ Yaml::Hash(_)) => {
            let given: Vec<&str> = ROOTFS_SOURCES
                .iter()
                .copied()
                .filter(|k| !matches!(get(fs, k), None | Some(Yaml::Null)))
                .collect();
            match given.len() {
                0 => r.error("rootfs", format!("has none of {}", list(ROOTFS_SOURCES))),
                1 => {}
                _ => r.error(
                    "rootfs",
                    format!("has {}: it takes one", given.join(" and ")),
                ),
            }
        }
        None | Some(Yaml::Null) => r.error("rootfs", "is missing"),
        Some(_) => r.error("rootfs", "isn't a mapping"),
    }

    match get(doc, "artifacts") {
        Some(a @ Yaml::Hash(h)) if !h.is_empty() => {
            let mut seen: Vec<String> = Vec::new();
            for (at, name) in artifact_names(a) {
                let kind = at.split('.').nth(1).unwrap_or_default();
                if DISK_ARTIFACTS.contains(&kind) && !has_gadget {
                    r.error(&at, format!("a {kind} artifact needs a gadget"));
                }
                match name {
                    None => r.error(&at, "has no name"),
                    Some(n) if n.contains('/') => {
                        r.error(
                            &at,
                            format!("'{n}' holds a /: an artifact's name is a file name"),
                        );
                    }
                    Some(n) if seen.contains(&n) => {
                        r.error(&at, format!("'{n}' names two artifacts"));
                    }
                    Some(n) => seen.push(n),
                }
            }
        }
        None | Some(Yaml::Null | Yaml::Hash(_)) => r.warning(
            "artifacts",
            "none named: ubuntu-image would only build a root filesystem",
        ),
        Some(_) => r.error("artifacts", "isn't a mapping"),
    }
    r.0
}

/// Each artifact a definition names, as (`artifacts.<kind>[.<n>]`, name).
/// img, iso and qcow2 are lists; the others hold one.
pub fn artifact_names(artifacts: &Yaml) -> Vec<(String, Option<String>)> {
    let Yaml::Hash(h) = artifacts else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (k, v) in h {
        let kind = scalar(k).unwrap_or_default();
        if !ARTIFACT_KEYS.contains(&kind.as_str()) {
            continue;
        }
        match v {
            Yaml::Array(items) => {
                for (i, item) in items.iter().enumerate() {
                    out.push((format!("artifacts.{kind}.{i}"), text(item, "name")));
                }
            }
            Yaml::Hash(_) => out.push((format!("artifacts.{kind}"), text(v, "name"))),
            _ => {}
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const GOOD: &str = "name: desk
display-name: Desk
revision: 1
architecture: amd64
series: noble
class: preinstalled
kernel: linux-image-generic
gadget:
  url: file://gadget
  type: prebuilt
rootfs:
  seed:
    urls:
      - git://git.launchpad.net/~ubuntu-core-dev/ubuntu-seeds/+git/
    names: [server, minimal]
    branch: noble
customization:
  manual:
    execute:
      - path: /usr/local/bin/setup.sh
artifacts:
  img:
    - name: desk.img
  manifest:
    name: desk.manifest
";

    fn doc(text: &str) -> Yaml {
        parse(text.as_bytes()).unwrap()
    }

    fn errors(text: &str) -> Vec<String> {
        problems(&doc(text))
            .into_iter()
            .filter(|p| p.error)
            .map(|p| p.at)
            .collect()
    }

    fn warnings(text: &str) -> Vec<String> {
        problems(&doc(text))
            .into_iter()
            .filter(|p| !p.error)
            .map(|p| p.at)
            .collect()
    }

    #[test]
    fn a_good_definition_has_no_problems() {
        assert_eq!(problems(&doc(GOOD)), Vec::new());
    }

    #[test]
    fn records_use_dotted_paths() {
        let out = records(&doc(GOOD)).unwrap();
        assert!(out.starts_with("t\tdefinition\n"));
        assert!(out.contains("h\tname\tdesk\n"));
        assert!(out.contains("h\trevision\t1\n"));
        assert!(out.contains("h\tgadget.type\tprebuilt\n"));
        assert!(out.contains("h\trootfs.seed.names.1\tminimal\n"));
        assert!(out.contains("h\tcustomization.manual.execute.0.path\t/usr/local/bin/setup.sh\n"));
        assert!(out.contains("h\tartifacts.img.0.name\tdesk.img\n"));
        assert!(out.contains("h\tartifacts.manifest.name\tdesk.manifest\n"));
    }

    #[test]
    fn quoted_block_and_anchored_values_are_read() {
        let text = "class: cloud
name: \"a: b\"
series: 'it''s'
common: &c http://example.com/
rootfs:
  mirror: *c
customization:
  cloud-init:
    user-data: |
      #cloud-config
      chpasswd:
";
        let out = records(&doc(text)).unwrap();
        assert!(out.contains("h\tname\ta: b\n"));
        assert!(out.contains("h\tseries\tit's\n"));
        assert!(out.contains("h\trootfs.mirror\thttp://example.com/\n"));
        assert!(out
            .contains("x\tcustomization.cloud-init.user-data\t\"#cloud-config\\nchpasswd:\\n\"\n"));
    }

    #[test]
    fn a_tab_in_a_value_stays_on_one_line() {
        let out = records(&doc("class: cloud\nname: \"a\\tb\"\n")).unwrap();
        assert!(out.contains("x\tname\t\"a\\tb\"\n"));
        assert_eq!(out.lines().count(), 3);
    }

    #[test]
    fn an_escape_character_is_data_in_a_record_and_text_in_a_problem() {
        let text = "class: \"x\\e[2J\"\nname: \"n\\e[2J\"\n";
        let out = records(&doc(text)).unwrap();
        assert!(out.contains("h\tname\tn\u{1b}[2J\n"));
        let lines = problem_lines(&problems(&doc(text)));
        assert!(!lines.contains('\u{1b}'));
        assert!(lines.contains("\\x1b"));
    }

    #[test]
    fn other_files_are_not_definitions() {
        for text in [
            "- a\n- b\n",
            "just words\n",
            "name: desk\nseries: noble\n",
            "class: cloud\n---\nclass: cloud\n",
            "class: [unclosed\n",
            "",
        ] {
            assert_eq!(parse(text.as_bytes()).unwrap_err().0, 1, "{text:?}");
        }
        assert_eq!(parse(&[0xff, 0xfe]).unwrap_err().0, 1);
    }

    #[test]
    fn a_key_that_would_break_a_path_is_refused() {
        assert!(records(&doc("class: cloud\n\"a.b\": 1\n")).is_err());
        assert!(records(&doc("class: cloud\n\"a\\tb\": 1\n")).is_err());
    }

    #[test]
    fn required_keys() {
        for key in ["name", "display-name", "architecture", "series", "class"] {
            let text: String = GOOD
                .lines()
                .filter(|l| !l.starts_with(&format!("{key}:")))
                .map(|l| format!("{l}\n"))
                .collect();
            assert_eq!(errors(&text), [key], "{key}");
        }
        assert_eq!(
            errors(&GOOD.replace("name: desk\n", "name: ' '\n")),
            ["name"]
        );
        assert_eq!(
            errors("class: cloud\nname: n\ndisplay-name: n\narchitecture: amd64\nseries: noble\n"),
            ["rootfs"]
        );
    }

    #[test]
    fn enums() {
        assert_eq!(errors(&GOOD.replace("amd64", "x86")), ["architecture"]);
        assert_eq!(errors(&GOOD.replace("preinstalled", "desktop")), ["class"]);
        assert_eq!(
            errors(&GOOD.replace("type: prebuilt", "type: tarball")),
            ["gadget.type"]
        );
        for arch in ARCHES {
            assert!(errors(&GOOD.replace("amd64", arch)).is_empty(), "{arch}");
        }
    }

    #[test]
    fn a_gadget_needs_a_url_and_a_type() {
        // ubuntu-image takes a prebuilt gadget without a url
        assert!(errors(&GOOD.replace("  url: file://gadget\n", "")).is_empty());
        assert_eq!(
            errors(
                &GOOD
                    .replace("  url: file://gadget\n", "")
                    .replace("type: prebuilt", "type: git")
            ),
            ["gadget.url"]
        );
        assert_eq!(
            errors(&GOOD.replace("  type: prebuilt\n", "")),
            ["gadget.type"]
        );
    }

    #[test]
    fn rootfs_takes_one_source() {
        let none = "class: cloud\nname: n\ndisplay-name: n\narchitecture: amd64\nseries: noble\nrootfs:\n  mirror: http://m/\nartifacts:\n  manifest:\n    name: m\n";
        assert_eq!(errors(none), ["rootfs"]);
        let two = GOOD.replace("rootfs:\n", "rootfs:\n  tarball:\n    url: file://r.tar\n");
        assert_eq!(errors(&two), ["rootfs"]);
        let p = problems(&doc(&two));
        assert!(p[0].msg.contains("seed and tarball") || p[0].msg.contains("tarball and seed"));
    }

    #[test]
    fn a_disk_artifact_needs_a_gadget() {
        let text = GOOD.replace("gadget:\n  url: file://gadget\n  type: prebuilt\n", "");
        assert_eq!(errors(&text), ["artifacts.img.0"]);
        let text = text.replace("  img:\n    - name: desk.img\n", "");
        assert!(errors(&text).is_empty());
    }

    #[test]
    fn artifact_names_are_distinct_file_names() {
        let dup = GOOD.replace("desk.manifest", "desk.img");
        assert_eq!(errors(&dup), ["artifacts.manifest"]);
        let slash = GOOD.replace("desk.manifest", "out/desk.manifest");
        assert_eq!(errors(&slash), ["artifacts.manifest"]);
        let unnamed = GOOD.replace("    name: desk.manifest\n", "    volume: pc\n");
        assert_eq!(errors(&unnamed), ["artifacts.manifest"]);
    }

    #[test]
    fn unknown_keys_and_no_artifacts_only_warn() {
        let text = format!("{GOOD}flavour: x\n")
            .replace("  type: prebuilt\n", "  type: prebuilt\n  depth: 1\n");
        assert!(errors(&text).is_empty());
        assert_eq!(warnings(&text), ["gadget.depth", "flavour"]);

        let none: String = GOOD.split("artifacts:").next().unwrap().to_string();
        assert!(errors(&none).is_empty());
        assert_eq!(warnings(&none), ["artifacts"]);
    }

    #[test]
    fn whole_definitions() {
        for (file, want) in [
            ("test_raspi.yaml", &[][..]),
            ("test_amd64.yaml", &[][..]),
            ("test_rootfs_tarball.yaml", &[][..]),
            ("test_git_gadget_without_url.yaml", &["gadget.url"][..]),
            ("test_both_seed_and_tasks.yaml", &["rootfs"][..]),
            (
                "test_image_without_gadget_artifact.yaml",
                &["artifacts.img.0"][..],
            ),
        ] {
            let path = format!(
                "{}/src/testdata/definitions/{file}",
                env!("CARGO_MANIFEST_DIR")
            );
            let text = std::fs::read_to_string(&path).unwrap();
            assert_eq!(errors(&text), want, "{file}");
        }
    }

    fn written(records: &str, base: Option<&str>) -> String {
        let doc = match base {
            Some(b) => parse(b.as_bytes()).unwrap(),
            None => Yaml::Hash(Hash::new()),
        };
        emit(&apply(doc, records).unwrap()).unwrap()
    }

    #[test]
    fn write_then_read_gives_the_records_back() {
        for file in [
            "test_amd64.yaml",
            "test_raspi.yaml",
            "test_rootfs_tarball.yaml",
        ] {
            let path = format!(
                "{}/src/testdata/definitions/{file}",
                env!("CARGO_MANIFEST_DIR")
            );
            let doc = parse(&std::fs::read(&path).unwrap()).unwrap();
            let recs = records(&doc).unwrap();
            let yaml = written(&recs, None);
            let again = records(&parse(yaml.as_bytes()).unwrap()).unwrap();
            let sorted = |s: &str| {
                let mut l: Vec<String> = s.lines().map(String::from).collect();
                l.sort();
                l
            };
            // the same records; only the top-level order may differ
            assert_eq!(sorted(&again), sorted(&recs), "{file}:\n{yaml}");
        }
    }

    #[test]
    fn write_orders_the_top_level_and_leaves_out_what_is_empty() {
        let y = written(
            "h\tartifacts.manifest.name\tdesk.manifest\nh\trootfs.mirror\t\nh\trootfs.seed.branch\tnoble\n\
             h\tclass\tpreinstalled\nh\tname\tdesk\nh\trevision\t1\nh\tkernel\t\n",
            None,
        );
        assert_eq!(
            y,
            "name: desk\nrevision: 1\nclass: preinstalled\nrootfs:\n  seed:\n    branch: noble\nartifacts:\n  manifest:\n    name: desk.manifest\n"
        );
    }

    #[test]
    fn write_quotes_what_would_read_as_something_else() {
        let y = written(
            "h\tclass\tcloud\nh\tdisplay-name\ta: b\nh\tcustomization.extra-snaps.0.name\tyes\n\
             h\tcustomization.extra-snaps.0.channel\t1.0\nh\tcustomization.extra-snaps.0.revision\t12\n\
             h\trootfs.sources-list-deb822\ttrue\n",
            None,
        );
        for want in [
            "display-name: \"a: b\"",
            "name: \"yes\"",
            "channel: \"1.0\"",
            "revision: 12\n",
            "sources-list-deb822: true",
        ] {
            assert!(y.contains(want), "{want} in:\n{y}");
        }
        let doc = parse(y.as_bytes()).unwrap();
        let r = records(&doc).unwrap();
        assert!(
            r.contains("h\tcustomization.extra-snaps.0.channel\t1.0\n"),
            "{r}"
        );
    }

    #[test]
    fn write_keeps_text_over_several_lines_and_lists_of_mappings() {
        let y = written(
            "h\tclass\tcloud\nx\tcustomization.cloud-init.user-data\t\"#cloud-config\\nusers: []\\n\"\n\
             h\tcustomization.extra-ppas.0.name\tacme/tools\nh\tcustomization.extra-ppas.1.name\tacme/more\n",
            None,
        );
        assert!(
            y.contains("user-data: |\n      #cloud-config\n      users: []\n"),
            "{y}"
        );
        assert!(
            y.contains("    - name: acme/tools\n    - name: acme/more\n"),
            "{y}"
        );
    }

    #[test]
    fn write_over_a_base_keeps_what_the_records_do_not_name() {
        let y = written(
            "h\tname\tkiosk\nh\tartifacts.img.0.name\tkiosk.img\nh\tkernel\t\n",
            Some(GOOD),
        );
        assert!(y.starts_with("name: kiosk\n"), "{y}");
        assert!(!y.contains("kernel:"), "an empty value removes: {y}");
        assert!(y.contains("kiosk.img"), "{y}");
        let base = records(&parse(GOOD.as_bytes()).unwrap()).unwrap();
        let now = records(&parse(y.as_bytes()).unwrap()).unwrap();
        for line in base.lines().filter(|l| l.contains("customization.manual")) {
            assert!(now.contains(line), "{line} kept in:\n{y}");
        }
    }

    #[test]
    fn write_refuses_a_value_where_a_mapping_is() {
        let doc = parse(GOOD.as_bytes()).unwrap();
        let e = apply(doc.clone(), "h\trootfs\tx\n").unwrap_err();
        assert!(e.1.contains("'rootfs'"), "{}", e.1);
        let e = apply(doc.clone(), "h\tname.first\tx\n").unwrap_err();
        assert!(e.1.contains("below a plain value"), "{}", e.1);
        let e = apply(doc, "h\tartifacts.img.5.name\tx\n").unwrap_err();
        assert!(e.1.contains("entry 5"), "{}", e.1);
    }

    #[test]
    fn rebase_names_the_same_files_from_the_new_directory() {
        let (old, new) = (Path::new("/w/old"), Path::new("/w"));
        assert_eq!(rebase_one("files/motd", old, new), "old/files/motd");
        assert_eq!(rebase_one("file://gadget", old, new), "file://old/gadget");
        assert_eq!(rebase_one("../shared/x", old, new), "shared/x");
        assert_eq!(rebase_one("../../etc/x", old, new), "/etc/x");
        assert_eq!(rebase_one("/abs/x", old, new), "/abs/x");
        assert_eq!(
            rebase_one("https://example.com/x", old, new),
            "https://example.com/x"
        );
        let src = "class: cloud\nmodel-assertion: file://desk.model\ngadget:\n  url: gadget\n  type: directory\n\
                   rootfs:\n  tarball:\n    url: file://root.tar\ncustomization:\n  manual:\n    copy-file:\n\
                   \x20     - source: files/motd\n        destination: /etc/motd\n    execute:\n      - path: bin/setup\n";
        let y = emit(&rebased(parse(src.as_bytes()).unwrap(), old, new)).unwrap();
        for want in [
            "model-assertion: \"file://old/desk.model\"",
            "url: old/gadget",
            "url: \"file://old/root.tar\"",
            "source: old/files/motd",
            "path: bin/setup",
            "destination: /etc/motd",
        ] {
            assert!(y.contains(want), "{want} in:\n{y}");
        }
        // a git gadget's URL is not a path
        let git = "class: cloud\ngadget:\n  url: pc-gadget\n  type: git\n";
        let y = emit(&rebased(parse(git.as_bytes()).unwrap(), old, new)).unwrap();
        assert!(y.contains("url: pc-gadget"), "{y}");
    }

    // ---- the schema: types, values kept as read, upstream's rules ---------

    fn rewritten(yaml: &str, records: &str) -> String {
        emit(&apply(parse(yaml.as_bytes()).unwrap(), records).unwrap()).unwrap()
    }

    const MANUAL: &str = "class: preinstalled
rootfs:
  archive-tasks: [minimal]
customization:
  extra-ppas:
    - name: canonical/private
      keep-enabled: no
  fstab:
    - label: writable
      mountpoint: /
      filesystem-type: ext4
      dump: yes
      fsck-order: 1
  manual:
    make-dirs:
      - path: /a
        permissions: 0755
    add-group:
      - name: staff
        id: 0100
    add-user:
      - name: ada
        id: \"0200\"
";

    #[test]
    fn values_are_kept_as_ubuntu_image_reads_them() {
        let out = rewritten(MANUAL, "h\tname\tdesk\n");
        for want in [
            "permissions: 0755\n",
            "dump: yes\n",
            "keep-enabled: no\n",
            "id: 0100\n",
            "id: \"0200\"\n",
            "fsck-order: 1\n",
        ] {
            assert!(out.contains(want), "no {want:?} in:\n{out}");
        }
        // and it reads back the same
        assert_eq!(rewritten(&out, ""), out);
        // every value still has its key's type
        assert!(problems(&parse(out.as_bytes()).unwrap())
            .iter()
            .all(|p| !p.msg.starts_with("takes")));
    }

    #[test]
    fn records_are_written_with_their_keys_type() {
        let out = rewritten(
            MANUAL,
            "h\trootfs.seed.vcs\tfalse\n\
             h\tcustomization.fstab.0.dump\tno\n\
             h\tcustomization.fstab.0.fsck-order\t2\n\
             h\tcustomization.manual.make-dirs.0.permissions\t750\n\
             h\tcustomization.extra-ppas.0.keep-enabled\ttrue\n\
             h\trevision\t3\n\
             h\tcustomization.manual.add-group.0.id\t0007\n\
             h\tseries\t24.04\n",
        );
        for want in [
            "vcs: false\n",
            "dump: false\n",
            "fsck-order: 2\n",
            "permissions: 0750\n",
            "keep-enabled: true\n",
            "revision: 3\n",
            "id: \"0007\"\n",
            "series: \"24.04\"\n",
        ] {
            assert!(out.contains(want), "no {want:?} in:\n{out}");
        }
    }

    #[test]
    fn a_value_that_does_not_fit_is_refused() {
        let doc = || parse(MANUAL.as_bytes()).unwrap();
        for (rec, takes) in [
            (
                "h\tcustomization.fstab.0.fsck-order\tfirst\n",
                "a whole number",
            ),
            ("h\tcustomization.fstab.0.dump\tmaybe\n", "true or false"),
            ("h\trevision\tone\n", "a whole number"),
            (
                "h\tcustomization.manual.make-dirs.0.permissions\t0999\n",
                "a mode in octal",
            ),
        ] {
            let e = apply(doc(), rec).unwrap_err().1;
            assert!(e.contains(takes), "{e}");
        }
    }

    #[test]
    fn modes_and_truth_words() {
        assert_eq!(mode("755"), Some(0o755));
        assert_eq!(mode("0755"), Some(0o755));
        assert_eq!(mode("0o755"), Some(0o755));
        assert_eq!(mode("1777"), Some(0o1777));
        assert_eq!(mode("8"), None);
        assert_eq!(mode(""), None);
        assert_eq!(truth("Yes"), Some(true));
        assert_eq!(truth("off"), Some(false));
        assert_eq!(truth("maybe"), None);
    }

    #[test]
    fn checked_as_ubuntu_image_checks() {
        let with = |extra: &str| format!("{GOOD}{extra}");
        // GOOD ends inside artifacts: put customization before it
        let custom = |body: &str| {
            let (head, tail) = GOOD.split_once("customization:\n").unwrap();
            format!("{head}customization:\n{body}{tail}")
        };
        assert_eq!(
            errors(&custom(
                "  extra-ppas:\n    - name: canonical/private\n      auth: \"user:pw\"\n"
            )),
            ["customization.extra-ppas.0.fingerprint"]
        );
        assert_eq!(
            errors(&custom("  extra-ppas:\n    - name: notappa\n")),
            ["customization.extra-ppas.0.name"]
        );
        assert_eq!(
            errors(&custom("  pocket: backports\n")),
            ["customization.pocket"]
        );
        assert!(errors(&custom("  pocket: Proposed\n")).is_empty());
        assert_eq!(
            errors(&custom("  fstab:\n    - label: w\n      mountpoint: /\n")),
            [
                "customization.fstab.0.filesystem-type",
                "customization.fstab.0.fsck-order"
            ]
        );
        assert_eq!(
            errors(&custom(
                "  fstab:\n    - label: w\n      mountpoint: /\n      filesystem-type: ext4\n      fsck-order: soon\n      colour: red\n"
            )),
            ["customization.fstab.0.fsck-order"]
        );
        assert_eq!(
            warnings(&custom(
                "  fstab:\n    - label: w\n      mountpoint: /\n      filesystem-type: ext4\n      fsck-order: 1\n      colour: red\n"
            )),
            ["customization.fstab.0.colour"]
        );
        assert_eq!(
            errors(&GOOD.replace("    names: [server, minimal]\n", "")),
            ["rootfs.seed.names"]
        );
        assert_eq!(
            errors(&with("")).len() + errors(&GOOD.replace("revision: 1", "revision: one")).len(),
            1
        );
        // the message never holds a secret's value
        let doc = parse(
            custom("  extra-ppas:\n    - name: a/b\n      auth: \"no colon s3cr3t\"\n      fingerprint: F\n")
                .as_bytes(),
        )
        .unwrap();
        let ps = problems(&doc);
        assert!(ps.iter().any(|p| p.at == "customization.extra-ppas.0.auth"));
        assert!(ps.iter().all(|p| !p.msg.contains("s3cr3t")));
    }
}
