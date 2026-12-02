//! Ubuntu package indexes for `idiot pkg`: strip the archive's `Packages`
//! files into idiot's index, merge the release index with the verified
//! update pockets, resolve installs, upgrades and removals against the
//! base snap (core26), and search.
//!
//! idiot's index is TSV, one package per line:
//! name, version, arch, Depends, Pre-Depends, Provides, Filename, SHA256,
//! Size, component, short description[, pocket]. The release index the
//! snap ships has no pocket column ("release"); the merged index has one.
//! Readers take either, plain or xz.
//!
//! Exit status: 0 ok, 1 a resolve error (each printed on stderr), 2 usage
//! or unreadable input.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs::File;
use std::io::{BufRead, BufReader, Read, Write};

#[derive(Clone, Debug, Default)]
pub struct Pkg {
    pub name: String,
    pub version: String,
    pub arch: String,
    pub depends: String,
    pub pre_depends: String,
    pub provides: String,
    pub filename: String,
    pub sha256: String,
    pub size: u64,
    pub component: String,
    pub description: String,
    pub pocket: String,
}

impl Pkg {
    fn tsv(&self) -> String {
        [
            self.name.as_str(),
            &self.version,
            &self.arch,
            &self.depends,
            &self.pre_depends,
            &self.provides,
            &self.filename,
            &self.sha256,
            &self.size.to_string(),
            &self.component,
            &self.description,
            &self.pocket,
        ]
        .join("\t")
    }

    fn from_tsv(line: &str) -> Option<Pkg> {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() < 11 {
            return None;
        }
        Some(Pkg {
            name: f[0].into(),
            version: f[1].into(),
            arch: f[2].into(),
            depends: f[3].into(),
            pre_depends: f[4].into(),
            provides: f[5].into(),
            filename: f[6].into(),
            sha256: f[7].into(),
            size: f[8].parse().unwrap_or(0),
            component: f[9].into(),
            description: f[10].into(),
            pocket: f
                .get(11)
                .filter(|p| !p.is_empty())
                .unwrap_or(&"release")
                .to_string(),
        })
    }
}

// ---------------------------------------------------------------- versions

fn order(c: Option<u8>) -> i32 {
    match c {
        None => 0,
        Some(c) if c.is_ascii_digit() => 0,
        Some(c) if c.is_ascii_alphabetic() => c as i32,
        Some(b'~') => -1,
        Some(c) => c as i32 + 256,
    }
}

/// dpkg's verrevcmp: compare an upstream version or a revision.
fn verrevcmp(a: &[u8], b: &[u8]) -> i32 {
    let (mut i, mut j) = (0, 0);
    while i < a.len() || j < b.len() {
        while (i < a.len() && !a[i].is_ascii_digit()) || (j < b.len() && !b[j].is_ascii_digit()) {
            let ac = order(a.get(i).copied());
            let bc = order(b.get(j).copied());
            if ac != bc {
                return ac - bc;
            }
            i += 1;
            j += 1;
        }
        while i < a.len() && a[i] == b'0' {
            i += 1;
        }
        while j < b.len() && b[j] == b'0' {
            j += 1;
        }
        let mut first_diff = 0;
        while i < a.len() && a[i].is_ascii_digit() && j < b.len() && b[j].is_ascii_digit() {
            if first_diff == 0 {
                first_diff = a[i] as i32 - b[j] as i32;
            }
            i += 1;
            j += 1;
        }
        if i < a.len() && a[i].is_ascii_digit() {
            return 1;
        }
        if j < b.len() && b[j].is_ascii_digit() {
            return -1;
        }
        if first_diff != 0 {
            return first_diff;
        }
    }
    0
}

fn split_version(v: &str) -> (u64, &str, &str) {
    let (epoch, rest) = match v.split_once(':') {
        Some((e, r)) if e.chars().all(|c| c.is_ascii_digit()) => (e.parse().unwrap_or(0), r),
        _ => (0, v),
    };
    match rest.rsplit_once('-') {
        Some((u, r)) => (epoch, u, r),
        None => (epoch, rest, ""),
    }
}

/// Compare two Debian versions as dpkg does.
pub fn vcmp(a: &str, b: &str) -> std::cmp::Ordering {
    let (ea, ua, ra) = split_version(a);
    let (eb, ub, rb) = split_version(b);
    ea.cmp(&eb)
        .then_with(|| verrevcmp(ua.as_bytes(), ub.as_bytes()).cmp(&0))
        .then_with(|| verrevcmp(ra.as_bytes(), rb.as_bytes()).cmp(&0))
}

fn satisfies(have: &str, op: &str, want: &str) -> bool {
    use std::cmp::Ordering::*;
    let c = vcmp(have, want);
    match op {
        "<<" => c == Less,
        "<=" => c != Greater,
        "=" => c == Equal,
        ">=" => c != Less,
        ">>" => c == Greater,
        _ => true,
    }
}

// ------------------------------------------------------------- relations

#[derive(Clone, Debug, PartialEq)]
pub struct Rel {
    pub name: String,
    pub op: String,
    pub version: String,
}

impl std::fmt::Display for Rel {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        if self.op.is_empty() {
            write!(f, "{}", self.name)
        } else {
            write!(f, "{} ({} {})", self.name, self.op, self.version)
        }
    }
}

/// A Depends-style field: groups (all needed) of alternatives (any one).
pub fn parse_rels(s: &str) -> Vec<Vec<Rel>> {
    let mut out = Vec::new();
    for group in s.split(',').map(str::trim).filter(|g| !g.is_empty()) {
        let mut alts = Vec::new();
        for alt in group.split('|').map(str::trim) {
            let (head, ver) = match alt.split_once('(') {
                Some((h, v)) => (h.trim(), v.trim_end_matches(')').trim()),
                None => (alt, ""),
            };
            // name[:any] [arch restrictions are source-only]
            let name = head.split_whitespace().next().unwrap_or("");
            let name = name.split(':').next().unwrap_or("").to_string();
            if name.is_empty() {
                continue;
            }
            let (op, version) = if ver.is_empty() {
                (String::new(), String::new())
            } else {
                let op_len = ver.chars().take_while(|c| "<>=".contains(*c)).count();
                let op = match &ver[..op_len] {
                    "<" => "<=",
                    ">" => ">=",
                    o => o,
                };
                (op.to_string(), ver[op_len..].trim().to_string())
            };
            alts.push(Rel { name, op, version });
        }
        if !alts.is_empty() {
            out.push(alts);
        }
    }
    out
}

// ---------------------------------------------------------------- reading

fn open(path: &str) -> Result<Box<dyn BufRead>, String> {
    let mut f = File::open(path).map_err(|e| format!("{path}: {}", crate::py::strerror(&e)))?;
    let mut magic = [0u8; 6];
    let n = f.read(&mut magic).map_err(|e| format!("{path}: {e}"))?;
    drop(f);
    let f = File::open(path).map_err(|e| format!("{path}: {}", crate::py::strerror(&e)))?;
    if n == 6 && magic == [0xfd, b'7', b'z', b'X', b'Z', 0] {
        Ok(Box::new(BufReader::new(
            xz2::read::XzDecoder::new_multi_decoder(BufReader::new(f)),
        )))
    } else {
        Ok(Box::new(BufReader::new(f)))
    }
}

/// Records of an archive `Packages` file (plain or xz).
pub fn read_packages(path: &str, component: &str) -> Result<Vec<Pkg>, String> {
    let mut out = Vec::new();
    let mut cur = Pkg::default();
    let mut any = false;
    for line in open(path)?.lines() {
        let line = line.map_err(|e| format!("{path}: {e}"))?;
        if line.is_empty() {
            if any {
                out.push(std::mem::take(&mut cur));
            }
            any = false;
            continue;
        }
        if line.starts_with([' ', '\t']) {
            continue;
        }
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let v = v.trim().replace('\t', " ");
        any = true;
        match k {
            "Package" => cur.name = v,
            "Version" => cur.version = v,
            "Architecture" => cur.arch = v,
            "Depends" => cur.depends = v,
            "Pre-Depends" => cur.pre_depends = v,
            "Provides" => cur.provides = v,
            "Filename" => cur.filename = v,
            "SHA256" => cur.sha256 = v,
            "Size" => cur.size = v.parse().unwrap_or(0),
            "Description" => cur.description = v,
            _ => {}
        }
        cur.component = component.to_string();
    }
    if any {
        out.push(cur);
    }
    Ok(out
        .into_iter()
        .filter(|p| !p.name.is_empty() && !p.filename.is_empty())
        .collect())
}

/// idiot's index (plain or xz).
pub fn read_index(path: &str) -> Result<Vec<Pkg>, String> {
    let mut out = Vec::new();
    for line in open(path)?.lines() {
        let line = line.map_err(|e| format!("{path}: {e}"))?;
        if let Some(p) = Pkg::from_tsv(&line) {
            out.push(p);
        }
    }
    Ok(out)
}

/// The newest version of each package.
fn newest(pkgs: Vec<Pkg>) -> BTreeMap<String, Pkg> {
    let mut by: BTreeMap<String, Pkg> = BTreeMap::new();
    for p in pkgs {
        match by.get(&p.name) {
            Some(cur) if vcmp(&cur.version, &p.version) != std::cmp::Ordering::Less => {}
            _ => {
                by.insert(p.name.clone(), p);
            }
        }
    }
    by
}

/// Every distinct (name, version) in merged order, keeping a `security`
/// record over another pocket's: Ubuntu copies a security fix into
/// `-updates` too, and it should still say where it came from.
fn distinct_merged(pkgs: Vec<Pkg>) -> Vec<Pkg> {
    let mut at: HashMap<(String, String), usize> = HashMap::new();
    let mut out: Vec<Pkg> = Vec::new();
    for p in pkgs {
        match at.get(&(p.name.clone(), p.version.clone())) {
            Some(&i) => {
                if p.pocket == "security" {
                    out[i] = p;
                }
            }
            None => {
                at.insert((p.name.clone(), p.version.clone()), out.len());
                out.push(p);
            }
        }
    }
    out
}

/// Every distinct (name, version), in no particular order.
fn distinct(pkgs: Vec<Pkg>) -> Vec<Pkg> {
    let mut seen = BTreeSet::new();
    pkgs.into_iter()
        .filter(|p| seen.insert((p.name.clone(), p.version.clone())))
        .collect()
}

/// A base snap's package list, name -> version: dpkg.list ("ii
/// name[:arch] version arch desc", core24) or dpkg.yaml ("packages:" then
/// "- name=version", core26).
pub fn read_base(path: &str) -> Result<HashMap<String, String>, String> {
    let mut out = HashMap::new();
    for line in open(path)?.lines() {
        let line = line.map_err(|e| format!("{path}: {e}"))?;
        if let Some(entry) = line.trim_start().strip_prefix("- ") {
            if let Some((n, v)) = entry.trim().split_once('=') {
                let n = n.split(':').next().unwrap_or(n);
                out.insert(n.to_string(), v.trim_matches(['"', '\'']).to_string());
            }
            continue;
        }
        let mut f = line.split_whitespace();
        if f.next() != Some("ii") {
            continue;
        }
        if let (Some(n), Some(v)) = (f.next(), f.next()) {
            out.insert(n.split(':').next().unwrap_or(n).to_string(), v.to_string());
        }
    }
    Ok(out)
}

#[derive(Clone, Debug)]
pub struct Installed {
    pub pkg: Pkg,
    pub asked: bool,
}

/// state/installed: the package's index line (with pocket), then asked|dep.
/// A missing file is empty.
pub fn read_installed(path: &str) -> Result<Vec<Installed>, String> {
    if !std::path::Path::new(path).exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for line in open(path)?.lines() {
        let line = line.map_err(|e| format!("{path}: {e}"))?;
        let Some((rec, flag)) = line.rsplit_once('\t') else {
            continue;
        };
        if let Some(pkg) = Pkg::from_tsv(rec) {
            out.push(Installed {
                pkg,
                asked: flag == "asked",
            });
        }
    }
    Ok(out)
}

// -------------------------------------------------------------- resolving

pub struct Universe {
    /// the newest version of each package
    pub pkgs: BTreeMap<String, Pkg>,
    /// every version of each package, newest first
    all: BTreeMap<String, Vec<Pkg>>,
    /// what the base is called in messages (core26)
    pub base_name: String,
    /// virtual name -> (provider, provided version or "")
    provides: HashMap<String, Vec<(String, String)>>,
    pub base: HashMap<String, String>,
}

impl Universe {
    /// From every known version of every package.
    pub fn new(pkgs: Vec<Pkg>, base: HashMap<String, String>, base_name: &str) -> Universe {
        let mut all: BTreeMap<String, Vec<Pkg>> = BTreeMap::new();
        for p in distinct(pkgs) {
            all.entry(p.name.clone()).or_default().push(p);
        }
        for v in all.values_mut() {
            v.sort_by(|a, b| vcmp(&b.version, &a.version));
        }
        // the newest of Ubuntu's own: plain names, providers and
        // suggestions never look at a source's packages
        let pkgs: BTreeMap<String, Pkg> = all
            .iter()
            .filter_map(|(n, v)| {
                v.iter()
                    .find(|p| src_of(p).is_none())
                    .map(|p| (n.clone(), p.clone()))
            })
            .collect();
        let mut provides: HashMap<String, Vec<(String, String)>> = HashMap::new();
        for p in pkgs.values() {
            for alts in parse_rels(&p.provides) {
                for r in alts {
                    provides
                        .entry(r.name)
                        .or_default()
                        .push((p.name.clone(), r.version));
                }
            }
        }
        Universe {
            pkgs,
            all,
            base_name: base_name.to_string(),
            provides,
            base,
        }
    }

    /// Whether the base rules p out: one of its dependency groups names
    /// only base packages and the base satisfies none of them.
    fn base_rules_out(&self, p: &Pkg) -> bool {
        parse_rels(&p.depends)
            .into_iter()
            .chain(parse_rels(&p.pre_depends))
            .any(|alts| {
                alts.iter().all(|r| self.base.contains_key(&r.name))
                    && !alts.iter().any(|r| {
                        r.op.is_empty() || satisfies(&self.base[&r.name], &r.op, &r.version)
                    })
            })
    }

    /// The version of `name` to install for relation r, from where ctx
    /// allows: only ctx.only's records when set; else Ubuntu's, and
    /// ctx.fallback's only when no Ubuntu version fits. Within those, the
    /// newest that satisfies r and that the base doesn't rule out, else the
    /// newest that satisfies r (whose base-too-old error then follows).
    fn pick(&self, r: &Rel, ctx: &Ctx) -> Option<&Pkg> {
        let fits: Vec<&Pkg> = self
            .all
            .get(&r.name)?
            .iter()
            .filter(|p| r.op.is_empty() || satisfies(&p.version, &r.op, &r.version))
            .collect();
        let from = |src: Option<&str>| -> Vec<&Pkg> {
            fits.iter().copied().filter(|p| src_of(p) == src).collect()
        };
        if let Some(only) = ctx.only.as_deref() {
            let v = from(Some(only));
            return self.good(&v).or(v.first().copied());
        }
        let ubuntu = from(None);
        let theirs = ctx
            .fallback
            .as_deref()
            .map(|s| from(Some(s)))
            .unwrap_or_default();
        self.good(&ubuntu)
            .or_else(|| self.good(&theirs))
            .or(ubuntu.first().copied())
            .or(theirs.first().copied())
    }

    /// The first of v the base doesn't rule out.
    fn good<'a>(&self, v: &[&'a Pkg]) -> Option<&'a Pkg> {
        v.iter().copied().find(|p| !self.base_rules_out(p))
    }

    /// Whether the source has a package of this name.
    fn source_has(&self, src: &str, name: &str) -> bool {
        self.all
            .get(name)
            .is_some_and(|v| v.iter().any(|p| src_of(p) == Some(src)))
    }

    /// Close names: same prefix or within two edits, up to five.
    /// Providers of r.name whose provided version satisfies r (an
    /// unversioned Provides only satisfies an unversioned relation).
    fn providers<'a>(&'a self, r: &'a Rel) -> impl Iterator<Item = &'a str> + 'a {
        self.provides
            .get(&r.name)
            .into_iter()
            .flatten()
            .filter(|(_, v)| r.op.is_empty() || (!v.is_empty() && satisfies(v, &r.op, &r.version)))
            .map(|(p, _)| p.as_str())
    }

    pub fn suggest(&self, name: &str) -> Vec<String> {
        let mut scored: Vec<(usize, &String)> = self
            .pkgs
            .keys()
            .filter_map(|k| {
                let d = edit_distance(name, k);
                if d <= 2 || (name.len() >= 3 && k.starts_with(name)) {
                    Some((d, k))
                } else {
                    None
                }
            })
            .collect();
        scored.sort();
        scored.into_iter().take(5).map(|(_, k)| k.clone()).collect()
    }
}

fn edit_distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut cur = vec![i + 1];
        for (j, cb) in b.iter().enumerate() {
            let sub = prev[j] + usize::from(ca != *cb);
            cur.push(sub.min(prev[j + 1] + 1).min(cur[j] + 1));
        }
        prev = cur;
    }
    prev[b.len()]
}

/// The source a record comes from: its pocket `src:<name>`, else Ubuntu.
pub fn src_of(p: &Pkg) -> Option<&str> {
    p.pocket.strip_prefix("src:")
}

/// Where a relation may be satisfied from (see Universe::pick).
#[derive(Clone, Debug, Default)]
struct Ctx {
    only: Option<String>,
    fallback: Option<String>,
}

impl Ctx {
    /// Whether an installed record may stand in for this relation.
    fn allows(&self, p: &Pkg) -> bool {
        match (&self.only, src_of(p)) {
            (Some(o), s) => s == Some(o.as_str()),
            (None, None) => true,
            (None, Some(s)) => self.fallback.as_deref() == Some(s),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Mode {
    Install,
    Upgrade,
    Remove,
}

#[derive(Debug)]
pub struct Plan {
    /// (package record, asked, needs fetching)
    pub want: Vec<(Pkg, bool, bool)>,
    pub drop: Vec<String>,
    /// things worth saying that aren't errors
    pub notes: Vec<String>,
}

/// What the installed set becomes. Install: the named packages at their
/// newest, their dependencies newest unless an installed version already
/// satisfies them, everything else as it is. Upgrade: everything newest.
/// Remove: the rest as it is. Dependencies the base satisfies are skipped.
/// `from` lists (source, package) pairs to install from a source; their
/// names also count as named. Installed packages keep the source they came
/// from.
pub fn resolve(
    u: &Universe,
    installed: &[Installed],
    mode: Mode,
    names: &[String],
    from: &[(String, String)],
) -> Result<Plan, Vec<String>> {
    let mut errors = Vec::new();
    let mut notes = Vec::new();
    let inst: HashMap<&str, &Installed> =
        installed.iter().map(|i| (i.pkg.name.as_str(), i)).collect();
    let mut named: BTreeSet<&str> = names.iter().map(String::as_str).collect();
    named.extend(from.iter().map(|(_, n)| n.as_str()));
    // the source each root comes from (named, or as installed)
    let mut root_src: HashMap<String, Option<String>> = installed
        .iter()
        .map(|i| (i.pkg.name.clone(), src_of(&i.pkg).map(str::to_string)))
        .collect();
    for n in names {
        root_src.insert(n.clone(), None);
    }
    for (s, n) in from {
        if !u.source_has(s, n) {
            errors.push(format!("{s} has no package '{n}'"));
        }
        root_src.insert(n.clone(), Some(s.clone()));
    }

    let mut roots: Vec<String> = Vec::new();
    match mode {
        Mode::Install => {
            for n in names {
                if !u.pkgs.contains_key(n) {
                    let s = u.suggest(n);
                    errors.push(if s.is_empty() {
                        format!("there is no package '{n}'")
                    } else {
                        format!(
                            "there is no package '{n}' (did you mean: {}?)",
                            s.join(", ")
                        )
                    });
                }
            }
            roots.extend(
                installed
                    .iter()
                    .filter(|i| i.asked)
                    .map(|i| i.pkg.name.clone()),
            );
            roots.extend(names.iter().cloned());
            roots.extend(from.iter().map(|(_, n)| n.clone()));
        }
        Mode::Upgrade => roots.extend(
            installed
                .iter()
                .filter(|i| i.asked)
                .map(|i| i.pkg.name.clone()),
        ),
        Mode::Remove => {
            for n in names {
                if !inst.contains_key(n.as_str()) {
                    errors.push(format!("{n} is not installed"));
                }
            }
            roots.extend(
                installed
                    .iter()
                    .filter(|i| i.asked && !named.contains(i.pkg.name.as_str()))
                    .map(|i| i.pkg.name.clone()),
            );
        }
    }
    if !errors.is_empty() {
        return Err(errors);
    }

    // the version each package ends up at: "keep" (the installed one) or
    // the newest record. A kept dependency that a later relation needs
    // newer is lifted (no longer kept) and the walk starts again.
    let mut lift: BTreeSet<String> = BTreeSet::new();
    let keep_ok = |name: &str, lift: &BTreeSet<String>| -> bool {
        !lift.contains(name)
            && match mode {
                Mode::Upgrade => false,
                Mode::Install => !named.contains(name),
                Mode::Remove => true,
            }
    };
    // a record differs from what is installed: another version, or (a
    // rebuilt local .deb) the same version with other contents
    let differs = |p: &Pkg| -> bool {
        inst.get(p.name.as_str()).is_none_or(|i| {
            i.pkg.version != p.version
                || (!i.pkg.sha256.is_empty() && !p.sha256.is_empty() && i.pkg.sha256 != p.sha256)
        })
    };
    // name -> (record, fetch, kept as installed, what chose it)
    let mut chosen: BTreeMap<String, (Pkg, bool, bool, String)>;
    loop {
        chosen = BTreeMap::new();
        errors.clear();
        let notes_at = notes.len();
        let mut restart = false;
        let mut todo: Vec<(Vec<Rel>, Ctx, String)> = roots
            .iter()
            .map(|r| {
                let only = root_src.get(r).cloned().flatten();
                (
                    vec![Rel {
                        name: r.clone(),
                        op: String::new(),
                        version: String::new(),
                    }],
                    Ctx {
                        only,
                        fallback: None,
                    },
                    format!("{r} was asked for"),
                )
            })
            .collect();
        todo.reverse();
        while let Some((alts, ctx, why)) = todo.pop() {
            // already satisfied by the base or by something chosen?
            let sat = alts.iter().any(|r| {
                let have = u
                    .base
                    .get(&r.name)
                    .cloned()
                    .or_else(|| chosen.get(&r.name).map(|c| c.0.version.clone()));
                if let Some(h) = have {
                    if r.op.is_empty() || satisfies(&h, &r.op, &r.version) {
                        return true;
                    }
                }
                u.providers(r)
                    .any(|p| u.base.contains_key(p) || chosen.contains_key(p))
            });
            if sat {
                continue;
            }
            // pick: an installed version that satisfies (when keeping), else
            // the newest that does, else a provider; first only among picks
            // the base doesn't rule out, across every alternative, then any
            let mut pick: Option<(Pkg, bool, bool)> = None;
            let mut base_too_old: Option<String> = None;
            'passes: for strict in [true, false] {
                for r in &alts {
                    if let Some(bv) = u.base.get(&r.name) {
                        base_too_old.get_or_insert(format!(
                            "{r} is needed, {} has {} {bv}",
                            u.base_name, r.name
                        ));
                        continue;
                    }
                    // a source that no longer has an installed package: keep it
                    if let (Some(src), Some(i)) = (ctx.only.as_deref(), inst.get(r.name.as_str())) {
                        if !u.source_has(src, &r.name) && src_of(&i.pkg) == Some(src) {
                            // a local .deb has nowhere newer to come from: no note
                            if src != "local" {
                                notes.push(format!(
                                    "{src} no longer has {}; keeping {} {}",
                                    r.name, r.name, i.pkg.version
                                ));
                            }
                            pick = Some((i.pkg.clone(), false, true));
                            break 'passes;
                        }
                    }
                    if keep_ok(&r.name, &lift) {
                        if let Some(i) = inst.get(r.name.as_str()).filter(|i| ctx.allows(&i.pkg)) {
                            if r.op.is_empty() || satisfies(&i.pkg.version, &r.op, &r.version) {
                                pick = Some((i.pkg.clone(), false, true));
                                break 'passes;
                            }
                        }
                    }
                    if let Some(p) = u.pick(r, &ctx) {
                        if !strict || !u.base_rules_out(p) {
                            pick = Some((p.clone(), differs(p), false));
                            break 'passes;
                        }
                    }
                    let prov = u
                        .providers(r)
                        .filter(|p| !u.base.contains_key(*p))
                        .find_map(|p| {
                            u.pick(
                                &Rel {
                                    name: p.to_string(),
                                    op: String::new(),
                                    version: String::new(),
                                },
                                &ctx,
                            )
                            .filter(|p| !strict || !u.base_rules_out(p))
                        });
                    if let Some(p) = prov {
                        pick = Some((p.clone(), differs(p), false));
                        break 'passes;
                    }
                }
            }
            let Some((p, fetch, kept)) = pick else {
                let what: Vec<String> = alts.iter().map(Rel::to_string).collect();
                errors.push(match base_too_old {
                    Some(b) => b,
                    None => format!("nothing provides {}", what.join(" | ")),
                });
                continue;
            };
            if let Some((had, _, had_kept, had_why)) = chosen.get(&p.name) {
                // chosen at another version that doesn't satisfy this one:
                // a kept one moves up (once), else the two can't both hold
                if *had_kept && !lift.contains(&p.name) {
                    lift.insert(p.name.clone());
                    restart = true;
                    break;
                }
                let what: Vec<String> = alts.iter().map(Rel::to_string).collect();
                errors.push(format!(
                    "conflicting versions of {}: {why} ({}), but {} {} is chosen ({had_why})",
                    p.name,
                    what.join(" | "),
                    had.name,
                    had.version
                ));
                continue;
            }
            // a source's package may fall back on its own source
            let dep_ctx = Ctx {
                only: None,
                fallback: src_of(&p).map(str::to_string),
            };
            for rels in [parse_rels(&p.depends), parse_rels(&p.pre_depends)] {
                todo.extend(rels.into_iter().rev().map(|a| {
                    let w: Vec<String> = a.iter().map(Rel::to_string).collect();
                    let why = format!("{} needs {}", p.name, w.join(" | "));
                    (a, dep_ctx.clone(), why)
                }));
            }
            let why_this = why.clone();
            chosen.insert(p.name.clone(), (p, fetch, kept, why_this));
        }
        if restart {
            notes.truncate(notes_at);
            continue;
        }
        break;
    }
    if !errors.is_empty() {
        errors.dedup();
        return Err(errors);
    }
    // a package named for removal that something kept still needs: one
    // asked for stays as a dependency, one that only was a dependency
    // can't go
    if mode == Mode::Remove {
        for n in names {
            let Some((_, _, _, why)) = chosen.get(n) else {
                continue;
            };
            let parent = why.split(" needs ").next().unwrap_or(why);
            if inst.get(n.as_str()).is_some_and(|i| i.asked) {
                notes.push(format!("{n} is needed by {parent}; kept as a dependency"));
            } else {
                errors.push(format!("{n} is needed by {parent}"));
            }
        }
        if !errors.is_empty() {
            return Err(errors);
        }
    }

    let asked: BTreeSet<String> = match mode {
        Mode::Install => installed
            .iter()
            .filter(|i| i.asked)
            .map(|i| i.pkg.name.clone())
            .chain(names.iter().cloned())
            .chain(from.iter().map(|(_, n)| n.clone()))
            .collect(),
        Mode::Upgrade => installed
            .iter()
            .filter(|i| i.asked)
            .map(|i| i.pkg.name.clone())
            .collect(),
        Mode::Remove => installed
            .iter()
            .filter(|i| i.asked && !named.contains(i.pkg.name.as_str()))
            .map(|i| i.pkg.name.clone())
            .collect(),
    };
    let want = chosen
        .into_values()
        .map(|(p, fetch, _, _)| {
            let a = asked.contains(&p.name);
            (p, a, fetch)
        })
        .collect::<Vec<_>>();
    let keep: BTreeSet<&str> = want.iter().map(|(p, _, _)| p.name.as_str()).collect();
    let drop = installed
        .iter()
        .filter(|i| !keep.contains(i.pkg.name.as_str()))
        .map(|i| i.pkg.name.clone())
        .collect();
    Ok(Plan { want, drop, notes })
}

// ------------------------------------------------------------ subcommands

fn usage(msg: &str) -> u8 {
    eprintln!("usage: idiot-helper {msg}");
    2
}

/// pkg-strip <component>=<Packages[.xz]>...: idiot's index on stdout.
pub fn strip(args: &[String]) -> u8 {
    if args.is_empty() {
        return usage("pkg-strip <component>=<Packages[.xz]>...");
    }
    let mut all = Vec::new();
    for a in args {
        let Some((comp, path)) = a.split_once('=') else {
            return usage("pkg-strip <component>=<Packages[.xz]>...");
        };
        match read_packages(path, comp) {
            Ok(p) => all.extend(p),
            Err(e) => {
                eprintln!("{e}");
                return 2;
            }
        }
    }
    let mut out = std::io::stdout().lock();
    for p in newest(all).values() {
        let mut p = p.clone();
        p.pocket.clear();
        if writeln!(out, "{}", p.tsv().trim_end_matches('\t')).is_err() {
            return 2;
        }
    }
    0
}

/// pkg-merge <release index> <pocket>=<component>=<Packages[.xz]>...
/// Every version of every package, newest first; a version in several
/// pockets is recorded once, as `security` when that is one of them.
pub fn merge(args: &[String]) -> u8 {
    let u = "pkg-merge <release index> <pocket>=<component>=<Packages[.xz]>...";
    let Some((release, rest)) = args.split_first() else {
        return usage(u);
    };
    let mut all = match read_index(release) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    for a in rest {
        let mut it = a.splitn(3, '=');
        let (Some(pocket), Some(comp), Some(path)) = (it.next(), it.next(), it.next()) else {
            return usage(u);
        };
        match read_packages(path, comp) {
            Ok(ps) => all.extend(ps.into_iter().map(|mut p| {
                p.pocket = pocket.to_string();
                p
            })),
            Err(e) => {
                eprintln!("{e}");
                return 2;
            }
        }
    }
    // every version: the resolver picks among them (a base package's
    // exact pin may need an older one)
    let mut all = distinct_merged(all);
    all.sort_by(|a, b| {
        a.name
            .cmp(&b.name)
            .then_with(|| vcmp(&b.version, &a.version))
    });
    let mut out = std::io::stdout().lock();
    for p in &all {
        if writeln!(out, "{}", p.tsv()).is_err() {
            return 2;
        }
    }
    0
}

/// One stage package of a snap against the archive's update pockets.
#[derive(Debug, PartialEq)]
pub struct Fresh {
    pub name: String,
    pub snap: String,
    /// The newest version in the pockets, and the pocket (security wins a
    /// tie); None when neither has the package.
    pub archive: Option<(String, String)>,
    /// current, outdated, newer or release.
    pub status: &'static str,
}

/// The snap's `name=version` packages (a `:arch` suffix dropped) against
/// `archive` (each with its pocket), sorted by name.
pub fn fresh(snap: &[(String, String)], archive: &[Pkg]) -> Vec<Fresh> {
    let mut best: HashMap<&str, (&str, &str)> = HashMap::new();
    for p in archive {
        let e = best
            .entry(p.name.as_str())
            .or_insert((&p.version, &p.pocket));
        match vcmp(&p.version, e.0) {
            std::cmp::Ordering::Greater => *e = (&p.version, &p.pocket),
            std::cmp::Ordering::Equal if p.pocket == "security" => e.1 = &p.pocket,
            _ => {}
        }
    }
    let mut out: Vec<Fresh> = snap
        .iter()
        .map(|(n, v)| {
            let name = n.split(':').next().unwrap_or(n).to_string();
            let archive = best
                .get(name.as_str())
                .map(|(av, pk)| (av.to_string(), pk.to_string()));
            let status = match &archive {
                None => "release",
                Some((av, _)) => match vcmp(v, av) {
                    std::cmp::Ordering::Less => "outdated",
                    std::cmp::Ordering::Equal => "current",
                    std::cmp::Ordering::Greater => "newer",
                },
            };
            Fresh {
                name,
                snap: v.clone(),
                archive,
                status,
            }
        })
        .collect();
    out.sort_by(|a, b| a.name.cmp(&b.name).then_with(|| vcmp(&a.snap, &b.snap)));
    out
}

/// The `name=version` lines of a packages file (blank lines and lines
/// without `=` skipped).
pub fn read_name_versions(text: &str) -> Vec<(String, String)> {
    text.lines()
        .filter_map(|l| {
            let l = l.trim();
            let (n, v) = l.split_once('=')?;
            (!n.is_empty() && !v.is_empty()).then(|| (n.to_string(), v.to_string()))
        })
        .collect()
}

/// The JSON report of `rows` for the snap described by `meta`
/// (name, version, base, series, arch).
pub fn fresh_json(meta: &[(&str, String)], rows: &[Fresh]) -> serde_json::Value {
    let mut o = serde_json::Map::new();
    for (k, v) in meta {
        o.insert((*k).to_string(), serde_json::Value::String(v.clone()));
    }
    let pkgs: Vec<serde_json::Value> = rows
        .iter()
        .map(|r| {
            serde_json::json!({
                "package": r.name,
                "snap-version": r.snap,
                "archive-version": r.archive.as_ref().map(|a| a.0.clone()),
                "pocket": r.archive.as_ref().map(|a| a.1.clone()),
                "status": r.status,
            })
        })
        .collect();
    o.insert("packages".into(), serde_json::Value::Array(pkgs));
    serde_json::Value::Object(o)
}

/// pkg-fresh [--json --snap N --version V --base B --series S --arch A]
/// <packages file> <pocket>=<component>=<Packages[.xz]>...
/// stdout: package, snap version, archive version, pocket, status (TSV,
/// empty archive fields for release), or the JSON report.
pub fn fresh_cmd(args: &[String]) -> u8 {
    let u = "pkg-fresh [--json --snap <name> --version <v> --base <b> --series <s> --arch <a>] <packages file> <pocket>=<component>=<Packages[.xz]>...";
    let mut json = false;
    let mut meta: Vec<(&str, String)> = Vec::new();
    let mut pos: Vec<&String> = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let key = match a.as_str() {
            "--json" => {
                json = true;
                continue;
            }
            "--snap" => "snap",
            "--version" => "version",
            "--base" => "base",
            "--series" => "series",
            "--arch" => "arch",
            _ => {
                pos.push(a);
                continue;
            }
        };
        let Some(v) = it.next() else {
            return usage(u);
        };
        meta.push((key, v.clone()));
    }
    let Some((file, lists)) = pos.split_first() else {
        return usage(u);
    };
    let text = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{file}: {e}");
            return 2;
        }
    };
    let mut archive = Vec::new();
    for a in lists {
        let mut parts = a.splitn(3, '=');
        let (Some(pocket), Some(comp), Some(path)) = (parts.next(), parts.next(), parts.next())
        else {
            return usage(u);
        };
        match read_packages(path, comp) {
            Ok(ps) => archive.extend(ps.into_iter().map(|mut p| {
                p.pocket = pocket.to_string();
                p
            })),
            Err(e) => {
                eprintln!("{e}");
                return 2;
            }
        }
    }
    let rows = fresh(&read_name_versions(&text), &archive);
    let mut out = std::io::stdout().lock();
    let ok = if json {
        writeln!(out, "{}", fresh_json(&meta, &rows)).is_ok()
    } else {
        rows.iter().all(|r| {
            let (av, pk) = r
                .archive
                .as_ref()
                .map_or(("", ""), |(v, p)| (v.as_str(), p.as_str()));
            writeln!(out, "{}\t{}\t{av}\t{pk}\t{}", r.name, r.snap, r.status).is_ok()
        })
    };
    if ok {
        0
    } else {
        2
    }
}

/// pkg-resolve --index F --base F --installed F (--install P... | --upgrade | --remove P...)
/// stdout: "want\t<index fields...>\t<asked|dep>\t<fetch|keep>" per package
/// in the new set, then "drop\t<name>" per installed package that goes.
pub fn resolve_cmd(args: &[String]) -> u8 {
    let u = "pkg-resolve --index <f> --base <dpkg.list|dpkg.yaml> [--base-name <name>] --installed <f> (--install <pkg>... [--from <source>=<pkg>]... | --upgrade | --remove <pkg>...)";
    let (mut indexes, mut base, mut inst) = (Vec::new(), None, None);
    let mut base_name = "the base".to_string();
    let mut from: Vec<(String, String)> = Vec::new();
    let mut commands: Option<String> = None;
    let mut mode = None;
    let mut names = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            // more than once: their records together (a local .deb's line)
            "--index" => match it.next() {
                Some(i) => indexes.push(i.clone()),
                None => return usage(u),
            },
            "--base" => base = it.next(),
            "--installed" => inst = it.next(),
            "--base-name" => match it.next() {
                Some(n) => base_name = n.clone(),
                None => return usage(u),
            },
            "--commands" => match it.next() {
                Some(c) => commands = Some(c.clone()),
                None => return usage(u),
            },
            // a package from a source: <source>=<package>
            "--from" => match it.next().and_then(|v| v.rsplit_once('=')) {
                Some((src, n)) if !src.is_empty() && !n.is_empty() => {
                    from.push((src.to_string(), n.to_string()));
                    mode.get_or_insert(Mode::Install);
                }
                _ => return usage(u),
            },
            "--install" => mode = Some(Mode::Install),
            "--upgrade" => mode = Some(Mode::Upgrade),
            "--remove" => mode = Some(Mode::Remove),
            n if mode.is_some() && !n.starts_with('-') => names.push(n.to_string()),
            _ => return usage(u),
        }
    }
    let (false, Some(base), Some(inst), Some(mode)) = (indexes.is_empty(), base, inst, mode) else {
        return usage(u);
    };
    if mode != Mode::Upgrade && names.is_empty() && from.is_empty() {
        return usage(u);
    }
    let loaded = indexes
        .iter()
        .try_fold(Vec::new(), |mut all, i| {
            all.extend(read_index(i)?);
            Ok::<_, String>(all)
        })
        .and_then(|p| Ok((p, read_base(base)?, read_installed(inst)?)));
    let (pkgs, base, installed) = match loaded {
        Ok(x) => x,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let uni = Universe::new(pkgs, base, &base_name);
    match resolve(&uni, &installed, mode, &names, &from) {
        Err(errs) if commands.is_some() => {
            // an unknown name that is a command: name its package first
            let idx = commands.unwrap_or_default();
            for e in errs {
                let name = e
                    .strip_prefix("there is no package '")
                    .and_then(|r| r.split_once('\'').map(|(n, _)| n.to_string()));
                match name.map(|n| (packages_with_command(&idx, &n).unwrap_or_default(), n)) {
                    Some((pkgs, n)) if !pkgs.is_empty() => {
                        let first = &pkgs[0];
                        eprintln!(
                            "'{n}' is a command in {} (idiot pkg install {first}); {e}",
                            pkgs.join(", ")
                        );
                    }
                    _ => eprintln!("{e}"),
                }
            }
            1
        }
        Ok(plan) => {
            let mut out = std::io::stdout().lock();
            for (p, asked, fetch) in &plan.want {
                let line = format!(
                    "want\t{}\t{}\t{}",
                    p.tsv(),
                    if *asked { "asked" } else { "dep" },
                    if *fetch { "fetch" } else { "keep" }
                );
                if writeln!(out, "{line}").is_err() {
                    return 2;
                }
            }
            for n in &plan.notes {
                eprintln!("{n}");
            }
            for d in &plan.drop {
                if writeln!(out, "drop\t{d}").is_err() {
                    return 2;
                }
            }
            0
        }
        Err(errs) => {
            for e in errs {
                eprintln!("{e}");
            }
            1
        }
    }
}

/// The newest record per (source, name): Ubuntu's under no source.
fn newest_by_source(pkgs: Vec<Pkg>) -> BTreeMap<(Option<String>, String), Pkg> {
    let mut by: BTreeMap<(Option<String>, String), Pkg> = BTreeMap::new();
    for p in pkgs {
        let key = (src_of(&p).map(str::to_string), p.name.clone());
        match by.get(&key) {
            Some(cur) if vcmp(&cur.version, &p.version) != std::cmp::Ordering::Less => {}
            _ => {
                by.insert(key, p);
            }
        }
    }
    by
}

/// How a record is named to the user: `<source>/<name>` for a source's.
fn shown_name(p: &Pkg) -> String {
    match src_of(p) {
        Some(s) => format!("{s}/{}", p.name),
        None => p.name.clone(),
    }
}

/// pkg-search <index> <term>: "name\tversion\tcomponent\tdescription",
/// best first, Ubuntu's before a source's; a source's named
/// `<source>/<name>`.
pub fn search(args: &[String]) -> u8 {
    let [index, term] = args else {
        return usage("pkg-search <index> <term>");
    };
    let pkgs = match read_index(index) {
        Ok(p) => newest_by_source(p),
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let t = term.to_lowercase();
    let mut hits: Vec<(u8, bool, &Pkg)> = pkgs
        .values()
        .filter_map(|p| {
            let n = p.name.to_lowercase();
            let rank = if n == t {
                0
            } else if n.starts_with(&t) {
                1
            } else if n.contains(&t) {
                2
            } else if p.description.to_lowercase().contains(&t) {
                3
            } else {
                return None;
            };
            Some((rank, src_of(p).is_some(), p))
        })
        .collect();
    hits.sort_by(|a, b| {
        (a.0, a.1)
            .cmp(&(b.0, b.1))
            .then_with(|| shown_name(a.2).cmp(&shown_name(b.2)))
    });
    let mut out = std::io::stdout().lock();
    for (_, _, p) in hits {
        let line = format!(
            "{}\t{}\t{}\t{}",
            shown_name(p),
            p.version,
            p.component,
            p.description
        );
        if writeln!(out, "{line}").is_err() {
            return 2;
        }
    }
    0
}

/// pkg-show <index> <package | source/package>: its newest index line
/// (TSV), or exit 1 (with close names for an Ubuntu name).
pub fn show(args: &[String]) -> u8 {
    let [index, name] = args else {
        return usage("pkg-show <index> <package | source/package>");
    };
    let pkgs = match read_index(index) {
        Ok(p) => newest_by_source(p),
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let (src, pkg) = match name.rsplit_once('/') {
        Some((s, n)) => (Some(s.to_string()), n.to_string()),
        None => (None, name.clone()),
    };
    if let Some(p) = pkgs.get(&(src.clone(), pkg.clone())) {
        println!("{}", p.tsv());
        return 0;
    }
    if let Some(s) = src {
        eprintln!("{s} has no package '{pkg}'");
        return 1;
    }
    let ubuntu: Vec<Pkg> = pkgs
        .into_iter()
        .filter(|((s, _), _)| s.is_none())
        .map(|(_, p)| p)
        .collect();
    let s = Universe::new(ubuntu, HashMap::new(), "").suggest(&pkg);
    if s.is_empty() {
        eprintln!("there is no package '{pkg}'");
    } else {
        eprintln!(
            "there is no package '{pkg}' (did you mean: {}?)",
            s.join(", ")
        );
    }
    1
}

/// The commands in a Contents file's lines ("<path> <section/pkg>,…"):
/// "<command>\t<package>" for each file directly in usr/bin, usr/sbin, bin,
/// sbin or usr/games, sorted and without repeats.
pub fn commands_from_contents(text: &str) -> Vec<String> {
    let mut out = BTreeSet::new();
    for line in text.lines() {
        let Some((path, locs)) = line.trim_end().rsplit_once(char::is_whitespace) else {
            continue;
        };
        let path = path.trim_end();
        let Some((dir, name)) = path.rsplit_once('/') else {
            continue;
        };
        if name.is_empty() || !matches!(dir, "usr/bin" | "usr/sbin" | "bin" | "sbin" | "usr/games")
        {
            continue;
        }
        for loc in locs.split(',') {
            let pkg = loc.rsplit('/').next().unwrap_or(loc);
            if !pkg.is_empty() {
                out.insert(format!("{name}\t{pkg}"));
            }
        }
    }
    out.into_iter().collect()
}

/// pkg-commands <Contents>: the commands index on stdout (plain or xz in;
/// - for stdin).
pub fn commands(args: &[String]) -> u8 {
    let [path] = args else {
        return usage("pkg-commands <Contents | ->");
    };
    let mut text = String::new();
    let read = if path == "-" {
        std::io::stdin()
            .read_to_string(&mut text)
            .map_err(|e| e.to_string())
    } else {
        open(path).and_then(|mut r| {
            r.read_to_string(&mut text)
                .map_err(|e| format!("{path}: {e}"))
        })
    };
    if let Err(e) = read {
        eprintln!("{e}");
        return 2;
    }
    let mut out = std::io::stdout().lock();
    for l in commands_from_contents(&text) {
        if writeln!(out, "{l}").is_err() {
            return 2;
        }
    }
    0
}

/// The packages that ship command `cmd`, from a commands index.
pub fn packages_with_command(index: &str, cmd: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for line in open(index)?.lines() {
        let line = line.map_err(|e| format!("{index}: {e}"))?;
        if let Some((c, p)) = line.split_once('\t') {
            if c == cmd {
                out.push(p.to_string());
            }
        }
    }
    Ok(out)
}

/// pkg-provides <commands index> <command>: the packages, one per line;
/// exit 1 when none.
pub fn provides(args: &[String]) -> u8 {
    let [index, cmd] = args else {
        return usage("pkg-provides <commands index> <command>");
    };
    match packages_with_command(index, cmd) {
        Ok(v) if v.is_empty() => 1,
        Ok(v) => {
            for p in v {
                println!("{p}");
            }
            0
        }
        Err(e) => {
            eprintln!("{e}");
            2
        }
    }
}

/// pkg-dearmor <in> <out>: an OpenPGP key, ASCII-armoured or binary, as
/// the binary packets gpgv reads; the armour's CRC24 must match.
pub fn dearmor(args: &[String]) -> u8 {
    let [inp, out] = args else {
        return usage("pkg-dearmor <key> <keyring.gpg>");
    };
    let data = match std::fs::read(inp) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("{inp}: {}", crate::py::strerror(&e));
            return 2;
        }
    };
    let bin = match dearmor_bytes(&data) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("{inp}: {e}");
            return 1;
        }
    };
    if let Err(e) = std::fs::write(out, bin) {
        eprintln!("{out}: {}", crate::py::strerror(&e));
        return 2;
    }
    0
}

fn crc24(data: &[u8]) -> u32 {
    let mut crc: u32 = 0xB704CE;
    for &b in data {
        crc ^= (b as u32) << 16;
        for _ in 0..8 {
            crc <<= 1;
            if crc & 0x1000000 != 0 {
                crc ^= 0x1864CFB;
            }
        }
    }
    crc & 0xFFFFFF
}

pub fn dearmor_bytes(data: &[u8]) -> Result<Vec<u8>, String> {
    use base64::Engine;
    let b64 = base64::engine::general_purpose::STANDARD;
    let Ok(text) = std::str::from_utf8(data) else {
        return Ok(data.to_vec()); // binary already
    };
    let Some(start) = text.find("-----BEGIN PGP PUBLIC KEY BLOCK-----") else {
        if data.first().is_some_and(|b| b & 0x80 != 0) {
            return Ok(data.to_vec());
        }
        return Err("not an OpenPGP public key".into());
    };
    let body = &text[start..];
    let end = body
        .find("-----END PGP PUBLIC KEY BLOCK-----")
        .ok_or("armour has no END line")?;
    let mut lines = body[..end].lines().skip(1);
    // armour headers, up to the blank line
    for l in lines.by_ref() {
        if l.trim().is_empty() {
            break;
        }
    }
    let (mut payload, mut sum) = (String::new(), None);
    for l in lines {
        let l = l.trim();
        if let Some(c) = l.strip_prefix('=') {
            sum = Some(c.to_string());
        } else {
            payload.push_str(l);
        }
    }
    let bin = b64
        .decode(payload)
        .map_err(|e| format!("bad base64: {e}"))?;
    if let Some(c) = sum {
        let want = b64.decode(c).map_err(|e| format!("bad checksum: {e}"))?;
        let got = crc24(&bin);
        if want.len() != 3 || want != [(got >> 16) as u8, (got >> 8) as u8, got as u8] {
            return Err("armour checksum doesn't match".into());
        }
    }
    if bin.is_empty() {
        return Err("empty key".into());
    }
    Ok(bin)
}

/// pkg-ppa <launchpad json>: "fingerprint\tprivate\tstatus" of a PPA from
/// Launchpad's archive resource; exit 1 when a field is missing.
pub fn ppa(args: &[String]) -> u8 {
    let [path] = args else {
        return usage("pkg-ppa <archive.json>");
    };
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{path}: {}", crate::py::strerror(&e));
            return 2;
        }
    };
    match ppa_fields(&text) {
        Ok((f, p, s)) => {
            println!("{f}\t{p}\t{s}");
            0
        }
        Err(e) => {
            eprintln!("{path}: {e}");
            1
        }
    }
}

pub fn ppa_fields(text: &str) -> Result<(String, bool, String), String> {
    let v: serde_json::Value = serde_json::from_str(text).map_err(|e| format!("not JSON: {e}"))?;
    let fp = v["signing_key_fingerprint"]
        .as_str()
        .filter(|f| !f.is_empty())
        .ok_or("no signing key fingerprint")?;
    let private = v["private"].as_bool().ok_or("no 'private' field")?;
    let status = v["status"].as_str().ok_or("no 'status' field")?;
    Ok((fp.to_uppercase(), private, status.to_string()))
}

/// pkg-alternatives <postinst>: "link\tpath\tpriority" for each literal
/// `update-alternatives --install <link> <name> <path> <priority>`.
pub fn alternatives(args: &[String]) -> u8 {
    let [path] = args else {
        return usage("pkg-alternatives <postinst>");
    };
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{path}: {}", crate::py::strerror(&e));
            return 2;
        }
    };
    for (link, target, prio) in parse_alternatives(&text) {
        println!("{link}\t{target}\t{prio}");
    }
    0
}

pub fn parse_alternatives(text: &str) -> Vec<(String, String, i64)> {
    let joined = text.replace("\\\n", " ");
    let mut out = Vec::new();
    for line in joined.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        let mut i = 0;
        while i < words.len() {
            if words[i].ends_with("update-alternatives") {
                if let Some(k) = words[i..].iter().position(|w| *w == "--install") {
                    let w = &words[i + k + 1..];
                    if w.len() >= 4 && w[..4].iter().all(|x| !x.contains('$') && !x.contains('`')) {
                        if let Ok(prio) = w[3].trim_end_matches(';').parse() {
                            out.push((w[0].to_string(), w[2].to_string(), prio));
                        }
                    }
                }
            }
            i += 1;
        }
    }
    out
}

/// pkg-vcmp <a> <b>: print -1, 0 or 1.
pub fn vcmp_cmd(args: &[String]) -> u8 {
    let [a, b] = args else {
        return usage("pkg-vcmp <a> <b>");
    };
    println!("{}", vcmp(a, b) as i8);
    0
}

#[cfg(test)]
mod tests {
    fn arch_pkg(name: &str, version: &str, pocket: &str) -> super::Pkg {
        super::Pkg {
            name: name.into(),
            version: version.into(),
            pocket: pocket.into(),
            ..Default::default()
        }
    }

    #[test]
    fn fresh_statuses() {
        use super::*;
        let archive = vec![
            arch_pkg("libssl3", "3.0.2-0ubuntu1.19", "security"),
            arch_pkg("libssl3", "3.0.2-0ubuntu1.18", "updates"),
            arch_pkg("zlib1g", "1:1.2.11.dfsg-2ubuntu9.2", "updates"),
            arch_pkg("zlib1g", "1:1.2.11.dfsg-2ubuntu9.2", "security"),
            arch_pkg("curl", "7.81.0-1ubuntu1.20", "updates"),
            arch_pkg("tzdata", "2025b-0ubuntu0.22.04", "updates"),
        ];
        let snap = read_name_versions(
            "libssl3=3.0.2-0ubuntu1.10\nzlib1g:amd64=1:1.2.11.dfsg-2ubuntu9.2\ncurl=99:1.0\nlibfoo=1.0\n\ntzdata=2025b-0ubuntu0.22.04~1\n",
        );
        let r = fresh(&snap, &archive);
        let by = |n: &str| r.iter().find(|x| x.name == n).unwrap();
        assert_eq!(by("libssl3").status, "outdated");
        assert_eq!(
            by("libssl3").archive,
            Some(("3.0.2-0ubuntu1.19".into(), "security".into()))
        );
        // a tie between pockets is security's; the :arch suffix dropped
        assert_eq!(by("zlib1g").status, "current");
        assert_eq!(by("zlib1g").archive.as_ref().unwrap().1, "security");
        // an epoch beats any version without one
        assert_eq!(by("curl").status, "newer");
        assert_eq!(by("libfoo").status, "release");
        assert_eq!(by("libfoo").archive, None);
        // ~ sorts before the end
        assert_eq!(by("tzdata").status, "outdated");
        let names: Vec<&str> = r.iter().map(|x| x.name.as_str()).collect();
        assert_eq!(names, ["curl", "libfoo", "libssl3", "tzdata", "zlib1g"]);
    }

    #[test]
    fn fresh_json_shape() {
        use super::*;
        let r = fresh(&[("libfoo".into(), "1.0".into())], &[]);
        let j = fresh_json(&[("snap", "app".into()), ("series", "jammy".into())], &r);
        assert_eq!(j["series"], "jammy");
        assert_eq!(j["packages"][0]["package"], "libfoo");
        assert_eq!(j["packages"][0]["status"], "release");
        assert!(j["packages"][0]["pocket"].is_null());
    }

    use super::*;
    use std::cmp::Ordering::*;

    #[test]
    fn versions() {
        for (a, b, want) in [
            ("1.0", "1.0", Equal),
            ("1.0", "1.1", Less),
            ("1.0~rc1", "1.0", Less),
            ("1.0", "1.0+b1", Less),
            ("1:0.1", "2.0", Greater),
            ("2.39-0ubuntu8.9", "2.39-0ubuntu8.12", Less),
            ("1.0a", "1.0", Greater),
            ("1.0-1", "1.0", Greater),
            ("0010", "10", Equal),
            ("1.0~", "1.0~~", Greater),
            ("3.4-1ubuntu0.2", "3.4-1ubuntu0.3", Less),
            ("1.2.3", "1.2.3.0", Less),
        ] {
            assert_eq!(vcmp(a, b), want, "{a} vs {b}");
            assert_eq!(vcmp(b, a), want.reverse(), "{b} vs {a}");
        }
    }

    #[test]
    fn relations() {
        let r = parse_rels("libc6 (>= 2.34), libgcc-s1 (>= 4.2) | foo:any, bar (<< 2)");
        assert_eq!(r.len(), 3);
        assert_eq!(
            r[0][0],
            Rel {
                name: "libc6".into(),
                op: ">=".into(),
                version: "2.34".into()
            }
        );
        assert_eq!(r[1][1].name, "foo");
        assert_eq!(r[2][0].op, "<<");
    }

    fn p(name: &str, version: &str, depends: &str) -> Pkg {
        Pkg {
            name: name.into(),
            version: version.into(),
            depends: depends.into(),
            filename: format!("pool/{name}_{version}.deb"),
            pocket: "release".into(),
            ..Pkg::default()
        }
    }

    #[test]
    fn security_wins_a_tie() {
        let at = |pocket: &str| Pkg {
            pocket: pocket.into(),
            ..p("libevent", "2.1.12-10ubuntu0.2", "")
        };
        for order in [["updates", "security"], ["security", "updates"]] {
            let got = distinct_merged(vec![
                p("libevent", "2.1.12-10", ""),
                at(order[0]),
                at(order[1]),
            ]);
            assert_eq!(got.len(), 2);
            assert_eq!(got[1].pocket, "security");
        }
        let got = distinct_merged(vec![at("updates"), at("release")]);
        assert_eq!(got[0].pocket, "updates");
    }

    fn uni(pkgs: Vec<Pkg>, base: &[(&str, &str)]) -> Universe {
        Universe::new(
            pkgs,
            base.iter()
                .map(|(a, b)| (a.to_string(), b.to_string()))
                .collect(),
            "core26",
        )
    }

    fn names(plan: &Plan) -> Vec<&str> {
        plan.want.iter().map(|(p, _, _)| p.name.as_str()).collect()
    }

    #[test]
    fn bat_and_ripgrep() {
        let u = uni(
            vec![
                p("bat", "0.24.0", "libc6 (>= 2.34), libgit2-1.7 (>= 1.7.2)"),
                p(
                    "libgit2-1.7",
                    "1.7.2",
                    "libc6, libssh2-1t64 (>= 1.2.8), libhttp-parser2.9",
                ),
                p("libssh2-1t64", "1.11.0", "libc6, libssl3t64"),
                p("libhttp-parser2.9", "2.9.4", "libc6"),
                p(
                    "ripgrep",
                    "14.1.0",
                    "libc6 (>= 2.34), libgcc-s1 (>= 4.2), libpcre2-8-0 (>= 10.34)",
                ),
                p("libc6", "2.39-0ubuntu8.12", ""),
            ],
            &[
                ("libc6", "2.39-0ubuntu8.9"),
                ("libgcc-s1", "14.2.0"),
                ("libssl3t64", "3.0.13"),
                ("libpcre2-8-0", "10.42"),
            ],
        );
        let plan = resolve(&u, &[], Mode::Install, &["bat".into()], &[]).unwrap();
        assert_eq!(
            names(&plan),
            ["bat", "libgit2-1.7", "libhttp-parser2.9", "libssh2-1t64"]
        );
        assert!(plan
            .want
            .iter()
            .all(|(p, asked, fetch)| *fetch && (*asked == (p.name == "bat"))));
        let plan = resolve(&u, &[], Mode::Install, &["ripgrep".into()], &[]).unwrap();
        assert_eq!(names(&plan), ["ripgrep"]);
    }

    #[test]
    fn base_too_old() {
        let u = uni(
            vec![
                p("emacs", "29", "libc6-dev"),
                p(
                    "libc6-dev",
                    "2.39-0ubuntu8.12",
                    "libc6 (= 2.39-0ubuntu8.12)",
                ),
            ],
            &[("libc6", "2.39-0ubuntu8.9")],
        );
        let err = resolve(&u, &[], Mode::Install, &["emacs".into()], &[]).unwrap_err();
        assert_eq!(
            err,
            ["libc6 (= 2.39-0ubuntu8.12) is needed, core26 has libc6 2.39-0ubuntu8.9"]
        );
    }

    #[test]
    fn unknown_name() {
        let u = uni(vec![p("ripgrep", "14", "")], &[]);
        let err = resolve(&u, &[], Mode::Install, &["ripgrp".into()], &[]).unwrap_err();
        assert_eq!(
            err,
            ["there is no package 'ripgrp' (did you mean: ripgrep?)"]
        );
    }

    fn installed(list: &[(&str, &str, &str, bool)]) -> Vec<Installed> {
        list.iter()
            .map(|(n, v, d, a)| Installed {
                pkg: p(n, v, d),
                asked: *a,
            })
            .collect()
    }

    #[test]
    fn remove_keeps_shared() {
        let u = uni(
            vec![
                p("a", "1", "libx, liba"),
                p("b", "1", "libx"),
                p("libx", "1", ""),
                p("liba", "1", ""),
            ],
            &[],
        );
        let inst = installed(&[
            ("a", "1", "libx, liba", true),
            ("b", "1", "libx", true),
            ("libx", "1", "", false),
            ("liba", "1", "", false),
        ]);
        let plan = resolve(&u, &inst, Mode::Remove, &["a".into()], &[]).unwrap();
        assert_eq!(names(&plan), ["b", "libx"]);
        assert_eq!(plan.drop, ["a", "liba"]);
        assert!(plan.want.iter().all(|(_, _, fetch)| !fetch));
        assert_eq!(
            resolve(&u, &inst, Mode::Remove, &["zz".into()], &[]).unwrap_err(),
            ["zz is not installed"]
        );
    }

    #[test]
    fn install_keeps_others_upgrade_moves_all() {
        let u = uni(
            vec![
                p("tmux", "3.4-1ubuntu0.3", "libevent"),
                p("libevent", "2.1.12-2", ""),
                p("nnn", "4.9", ""),
            ],
            &[],
        );
        let inst = installed(&[
            ("tmux", "3.4-1ubuntu0.2", "libevent", true),
            ("libevent", "2.1.12-1", "", false),
        ]);
        let plan = resolve(&u, &inst, Mode::Install, &["nnn".into()], &[]).unwrap();
        let fetched: Vec<&str> = plan
            .want
            .iter()
            .filter(|w| w.2)
            .map(|w| w.0.name.as_str())
            .collect();
        assert_eq!(fetched, ["nnn"]);
        assert!(plan.drop.is_empty());
        let plan = resolve(&u, &inst, Mode::Upgrade, &[], &[]).unwrap();
        let fetched: Vec<&str> = plan
            .want
            .iter()
            .filter(|w| w.2)
            .map(|w| w.0.name.as_str())
            .collect();
        assert_eq!(fetched, ["libevent", "tmux"]);
        let plan = resolve(&u, &inst, Mode::Install, &["tmux".into()], &[]).unwrap();
        let fetched: Vec<&str> = plan
            .want
            .iter()
            .filter(|w| w.2)
            .map(|w| w.0.name.as_str())
            .collect();
        assert_eq!(fetched, ["tmux"]);
    }

    #[test]
    fn provides_and_alternatives() {
        let mut mail = p("postfix", "3", "");
        mail.provides = "mail-transport-agent".into();
        let u = uni(
            vec![p("mutt", "2", "default-mta | mail-transport-agent"), mail],
            &[],
        );
        let plan = resolve(&u, &[], Mode::Install, &["mutt".into()], &[]).unwrap();
        assert_eq!(names(&plan), ["mutt", "postfix"]);
    }

    #[test]
    fn versioned_provides() {
        let mut t64 = p("libgnutls30t64", "3.8.3-1.1ubuntu3", "");
        t64.provides = "libgnutls30 (= 3.8.3-1.1ubuntu3)".into();
        let u = uni(
            vec![
                p("git", "2.43", "libgnutls30 (>= 3.8.1), libfoo (>= 2)"),
                t64,
                {
                    let mut f = p("libfoo-new", "1", "");
                    f.provides = "libfoo".into(); // unversioned: no use for (>= 2)
                    f
                },
            ],
            &[("libgnutls30t64", "3.8.3-1.1ubuntu3")],
        );
        let err = resolve(&u, &[], Mode::Install, &["git".into()], &[]).unwrap_err();
        assert_eq!(err, ["nothing provides libfoo (>= 2)"]);
    }

    #[test]
    fn base_yaml() {
        let dir = std::env::temp_dir().join(format!("idiot-pkg-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let f = dir.join("dpkg.yaml");
        std::fs::write(
            &f,
            "packages:\n- apparmor=5.0.2-0ubuntu1~26.04.1\n- libc6:amd64=2.43-2ubuntu2.4\n",
        )
        .unwrap();
        let b = read_base(f.to_str().unwrap()).unwrap();
        assert_eq!(b["libc6"], "2.43-2ubuntu2.4");
        assert_eq!(b["apparmor"], "5.0.2-0ubuntu1~26.04.1");
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn older_version_fits_the_base() {
        // the newest vim pins a vim-common the base doesn't have; security
        // still publishes the one built with the base's
        let u = uni(
            vec![
                p("vim", "2:9.1-4.10", "vim-common (= 2:9.1-4.10), libc6"),
                p("vim", "2:9.1-4.9", "vim-common (= 2:9.1-4.9), libc6"),
                p("vim", "2:9.1-4", "vim-common (= 2:9.1-4), libc6"),
            ],
            &[("vim-common", "2:9.1-4.9"), ("libc6", "2.43")],
        );
        let plan = resolve(&u, &[], Mode::Install, &["vim".into()], &[]).unwrap();
        assert_eq!(plan.want[0].0.version, "2:9.1-4.9");
        // a dependency's chain: libgccjit0 -> libc6-dev pinned to libc6
        let u = uni(
            vec![
                p("emacs", "30", "libgccjit0"),
                p("libgccjit0", "15", "libc6-dev"),
                p("libc6-dev", "2.43-2ubuntu2.5", "libc6 (= 2.43-2ubuntu2.5)"),
                p("libc6-dev", "2.43-2ubuntu2.4", "libc6 (= 2.43-2ubuntu2.4)"),
            ],
            &[("libc6", "2.43-2ubuntu2.4")],
        );
        let plan = resolve(&u, &[], Mode::Install, &["emacs".into()], &[]).unwrap();
        let dev = plan.want.iter().find(|w| w.0.name == "libc6-dev").unwrap();
        assert_eq!(dev.0.version, "2.43-2ubuntu2.4");
        // none fits: the error names the base
        let u = uni(
            vec![p(
                "libc6-dev",
                "2.43-2ubuntu2.5",
                "libc6 (= 2.43-2ubuntu2.5)",
            )],
            &[("libc6", "2.43-2ubuntu2.4")],
        );
        let err = resolve(&u, &[], Mode::Install, &["libc6-dev".into()], &[]).unwrap_err();
        assert_eq!(
            err,
            ["libc6 (= 2.43-2ubuntu2.5) is needed, core26 has libc6 2.43-2ubuntu2.4"]
        );
    }

    fn sp(src: &str, name: &str, version: &str, depends: &str) -> Pkg {
        let mut x = p(name, version, depends);
        x.pocket = format!("src:{src}");
        x
    }

    #[test]
    fn source_only_what_is_named() {
        let ppa = "ppa:x/y";
        let u = uni(
            vec![
                p("tmux", "3.6", ""),
                sp(ppa, "tmux", "9.9", ""),
                sp(
                    ppa,
                    "python3.13",
                    "3.13.1",
                    "libffi8, libpython3.13 (= 3.13.1), libssl3t64",
                ),
                sp(ppa, "libpython3.13", "3.13.1", "libffi8"),
                p("libffi8", "3.5", ""),
                sp(ppa, "libffi8", "9.0", ""),
            ],
            &[("libssl3t64", "3.5")],
        );
        // a plain name is Ubuntu's, even with a newer one in the source
        let plan = resolve(&u, &[], Mode::Install, &["tmux".into()], &[]).unwrap();
        assert_eq!(plan.want[0].0.version, "3.6");
        // named from the source: it from there; Ubuntu's libffi8 though
        // the source has a newer one; libpython3.13 only the source has
        let from = [(ppa.to_string(), "python3.13".to_string())];
        let plan = resolve(&u, &[], Mode::Install, &[], &from).unwrap();
        let got: Vec<(String, String)> = plan
            .want
            .iter()
            .map(|w| (w.0.name.clone(), w.0.pocket.clone()))
            .collect();
        assert_eq!(
            got,
            [
                ("libffi8".to_string(), "release".to_string()),
                ("libpython3.13".to_string(), format!("src:{ppa}")),
                ("python3.13".to_string(), format!("src:{ppa}")),
            ]
        );
        assert!(
            plan.want
                .iter()
                .find(|w| w.0.name == "python3.13")
                .unwrap()
                .1
        );
        // not in that source
        let from = [(ppa.to_string(), "ripgrep".to_string())];
        let err = resolve(&u, &[], Mode::Install, &[], &from).unwrap_err();
        assert_eq!(err, ["ppa:x/y has no package 'ripgrep'"]);
    }

    #[test]
    fn upgrade_keeps_the_source() {
        let ppa = "ppa:x/y";
        let u = uni(
            vec![
                sp(ppa, "python3.13", "3.13.2", ""),
                p("python3.13", "3.13.9", ""),
                p("tmux", "3.6b", ""),
            ],
            &[],
        );
        let inst = vec![
            Installed {
                pkg: sp(ppa, "python3.13", "3.13.1", ""),
                asked: true,
            },
            Installed {
                pkg: p("tmux", "3.6a", ""),
                asked: true,
            },
        ];
        let plan = resolve(&u, &inst, Mode::Upgrade, &[], &[]).unwrap();
        let py = plan.want.iter().find(|w| w.0.name == "python3.13").unwrap();
        assert_eq!(
            (py.0.version.as_str(), py.0.pocket.as_str()),
            ("3.13.2", "src:ppa:x/y")
        );
        let tm = plan.want.iter().find(|w| w.0.name == "tmux").unwrap();
        assert_eq!(tm.0.version, "3.6b");
    }

    #[test]
    fn source_dropped_a_package() {
        let u = uni(vec![p("tmux", "3.6", "")], &[]);
        let inst = vec![Installed {
            pkg: sp("ppa:x/y", "python3.13", "3.13.1", ""),
            asked: true,
        }];
        let plan = resolve(&u, &inst, Mode::Upgrade, &[], &[]).unwrap();
        assert_eq!(plan.want[0].0.version, "3.13.1");
        assert!(!plan.want[0].2);
        assert_eq!(
            plan.notes,
            ["ppa:x/y no longer has python3.13; keeping python3.13 3.13.1"]
        );
    }

    #[test]
    fn commands_index() {
        let c = "usr/bin/rg\t\t\t\t    universe/utils/ripgrep\n\
                 usr/bin/bat   universe/admin/bacula-console-qt\n\
                 usr/bin/batcat universe/utils/bat\n\
                 usr/share/doc/rg/README  universe/utils/ripgrep\n\
                 usr/sbin/tool  a/x,b/y\n\
                 bin/sh\t\tshells/dash\n\
                 usr/bin/sub/thing  utils/nope\n";
        assert_eq!(
            commands_from_contents(c),
            [
                "bat\tbacula-console-qt",
                "batcat\tbat",
                "rg\tripgrep",
                "sh\tdash",
                "tool\tx",
                "tool\ty"
            ]
        );
    }

    #[test]
    fn a_kept_dependency_moves_up() {
        let u = uni(
            vec![
                p("tool-a", "1", "libfoo"),
                p("tool-b", "1", "libfoo (>= 2.0)"),
                p("libfoo", "2.0", ""),
            ],
            &[],
        );
        let inst = installed(&[
            ("tool-a", "1", "libfoo", true),
            ("libfoo", "1.0", "", false),
        ]);
        let plan = resolve(&u, &inst, Mode::Install, &["tool-b".into()], &[]).unwrap();
        let libfoo = plan.want.iter().find(|w| w.0.name == "libfoo").unwrap();
        assert_eq!((libfoo.0.version.as_str(), libfoo.2), ("2.0", true));
        let a = plan.want.iter().find(|w| w.0.name == "tool-a").unwrap();
        assert!(!a.2, "tool-a is kept");
        assert!(plan.drop.is_empty());
    }

    #[test]
    fn a_pinned_dependency_conflicts() {
        let u = uni(
            vec![
                p("tool-a", "1", "libfoo (= 1.0)"),
                p("tool-b", "1", "libfoo (>= 2.0)"),
                p("libfoo", "2.0", ""),
                p("libfoo", "1.0", ""),
            ],
            &[],
        );
        let inst = installed(&[
            ("tool-a", "1", "libfoo (= 1.0)", true),
            ("libfoo", "1.0", "", false),
        ]);
        let e = resolve(&u, &inst, Mode::Install, &["tool-b".into()], &[]).unwrap_err();
        assert_eq!(e.len(), 1, "{e:?}");
        assert!(e[0].contains("conflicting versions of libfoo"), "{e:?}");
        assert!(e[0].contains("tool-b needs libfoo (>= 2.0)"), "{e:?}");
        assert!(e[0].contains("tool-a needs libfoo (= 1.0)"), "{e:?}");
    }

    #[test]
    fn an_alternative_that_fits_the_base() {
        let u = uni(
            vec![
                p("app", "1", "liba | libb"),
                p("liba", "1", "libc6 (>= 9.0)"),
                p("libb", "1", "libc6 (>= 2.0)"),
            ],
            &[("libc6", "2.42")],
        );
        let plan = resolve(&u, &[], Mode::Install, &["app".into()], &[]).unwrap();
        let n = names(&plan);
        assert!(n.contains(&"libb") && !n.contains(&"liba"), "{n:?}");
        // with only liba, the base's error still comes
        let u = uni(
            vec![p("app", "1", "liba"), p("liba", "1", "libc6 (>= 9.0)")],
            &[("libc6", "2.42")],
        );
        let e = resolve(&u, &[], Mode::Install, &["app".into()], &[]).unwrap_err();
        assert!(
            e.iter().any(|m| m.contains("is needed, core26 has libc6")),
            "{e:?}"
        );
    }

    #[test]
    fn a_rebuilt_local_package_is_fetched() {
        let mut new = sp("local", "tool", "1.0", "");
        new.sha256 = "bbbb".into();
        let u = uni(vec![new.clone()], &[]);
        let mut old = sp("local", "tool", "1.0", "");
        old.sha256 = "aaaa".into();
        let inst = vec![Installed {
            pkg: old.clone(),
            asked: true,
        }];
        let from = [("local".to_string(), "tool".to_string())];
        let plan = resolve(&u, &inst, Mode::Install, &[], &from).unwrap();
        let t = plan.want.iter().find(|w| w.0.name == "tool").unwrap();
        assert!(t.2, "same version, other contents: fetched");
        // the same file again: kept
        let mut same = old.clone();
        same.sha256 = "bbbb".into();
        let inst = vec![Installed {
            pkg: same,
            asked: true,
        }];
        let plan = resolve(&u, &inst, Mode::Install, &[], &from).unwrap();
        let t = plan.want.iter().find(|w| w.0.name == "tool").unwrap();
        assert!(!t.2, "the same file: kept");
    }

    #[test]
    fn removing_a_needed_package() {
        let u = uni(
            vec![
                p("bat", "1", "libonig5"),
                p("libonig5", "6", ""),
                p("tmux", "3", ""),
            ],
            &[],
        );
        // asked for, and bat needs it: kept as a dependency
        let inst = installed(&[
            ("bat", "1", "libonig5", true),
            ("libonig5", "6", "", true),
            ("tmux", "3", "", true),
        ]);
        let plan = resolve(&u, &inst, Mode::Remove, &["libonig5".into()], &[]).unwrap();
        assert!(plan.drop.is_empty(), "{:?}", plan.drop);
        let l = plan.want.iter().find(|w| w.0.name == "libonig5").unwrap();
        assert!(!l.1, "now a dependency");
        assert!(
            plan.notes
                .iter()
                .any(|n| n == "libonig5 is needed by bat; kept as a dependency"),
            "{:?}",
            plan.notes
        );
        // only a dependency: refused, with no plan, even beside another name
        let inst = installed(&[
            ("bat", "1", "libonig5", true),
            ("libonig5", "6", "", false),
            ("tmux", "3", "", true),
        ]);
        let e = resolve(
            &u,
            &inst,
            Mode::Remove,
            &["libonig5".into(), "tmux".into()],
            &[],
        )
        .unwrap_err();
        assert_eq!(e, ["libonig5 is needed by bat"]);
    }

    #[test]
    fn local_kept_quietly() {
        let u = uni(vec![p("libx", "2", "")], &[]);
        let inst = vec![
            Installed {
                pkg: sp("local", "tool", "1.0", "libx"),
                asked: true,
            },
            Installed {
                pkg: p("libx", "1", ""),
                asked: false,
            },
        ];
        let plan = resolve(&u, &inst, Mode::Upgrade, &[], &[]).unwrap();
        assert!(plan.notes.is_empty());
        let tool = plan.want.iter().find(|w| w.0.name == "tool").unwrap();
        assert!(!tool.2);
        let libx = plan.want.iter().find(|w| w.0.name == "libx").unwrap();
        assert_eq!((libx.0.version.as_str(), libx.2), ("2", true));
    }

    #[test]
    fn dearmor_and_crc() {
        assert_eq!(crc24(b""), 0xB704CE);
        let key = b"-----BEGIN PGP PUBLIC KEY BLOCK-----\nComment: x\n\nmQENBGUq\n=fFTy\n-----END PGP PUBLIC KEY BLOCK-----\n";
        let bin = dearmor_bytes(key);
        // the checksum above isn't the real one: refused
        assert!(bin.is_err());
        let payload = [0x99u8, 0x01, 0x0d, 0x04, 0x65, 0x2a];
        let c = crc24(&payload);
        use base64::Engine;
        let b = base64::engine::general_purpose::STANDARD;
        let good = format!(
            "-----BEGIN PGP PUBLIC KEY BLOCK-----\n\n{}\n={}\n-----END PGP PUBLIC KEY BLOCK-----\n",
            b.encode(payload),
            b.encode([(c >> 16) as u8, (c >> 8) as u8, c as u8])
        );
        assert_eq!(dearmor_bytes(good.as_bytes()).unwrap(), payload);
        assert_eq!(dearmor_bytes(&payload).unwrap(), payload);
        assert!(dearmor_bytes(b"hello").is_err());
    }

    #[test]
    fn ppa_json() {
        let j = r#"{"signing_key_fingerprint": "f23c5a6cf475977595c89f51ba6932366a755776", "private": false, "status": "Active"}"#;
        assert_eq!(
            ppa_fields(j).unwrap(),
            (
                "F23C5A6CF475977595C89F51BA6932366A755776".into(),
                false,
                "Active".into()
            )
        );
        assert!(ppa_fields(r#"{"private": true}"#).is_err());
    }

    #[test]
    fn alternatives_from_postinst() {
        let text = "#!/bin/sh\nset -e\nupdate-alternatives --install /usr/bin/vim vim /usr/bin/vim.basic 30 \\\n  --slave /usr/share/man/man1/vim.1.gz vim.1.gz /usr/share/man/man1/vim.basic.1.gz\n\
            update-alternatives --install /usr/bin/$x foo /usr/bin/y 10\n";
        assert_eq!(
            parse_alternatives(text),
            [("/usr/bin/vim".into(), "/usr/bin/vim.basic".into(), 30)]
        );
    }
}
