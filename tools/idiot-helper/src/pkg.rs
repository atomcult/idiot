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
        let pkgs: BTreeMap<String, Pkg> =
            all.iter().map(|(n, v)| (n.clone(), v[0].clone())).collect();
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

    /// The version of `name` to install for relation r: the newest that
    /// satisfies r and that the base doesn't rule out, else the newest that
    /// satisfies r (whose base-too-old error then follows).
    fn pick(&self, r: &Rel) -> Option<&Pkg> {
        let fits: Vec<&Pkg> = self
            .all
            .get(&r.name)?
            .iter()
            .filter(|p| r.op.is_empty() || satisfies(&p.version, &r.op, &r.version))
            .collect();
        fits.iter()
            .find(|p| !self.base_rules_out(p))
            .or(fits.first())
            .copied()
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
}

/// What the installed set becomes. Install: the named packages at their
/// newest, their dependencies newest unless an installed version already
/// satisfies them, everything else as it is. Upgrade: everything newest.
/// Remove: the rest as it is. Dependencies the base satisfies are skipped.
pub fn resolve(
    u: &Universe,
    installed: &[Installed],
    mode: Mode,
    names: &[String],
) -> Result<Plan, Vec<String>> {
    let mut errors = Vec::new();
    let inst: HashMap<&str, &Installed> =
        installed.iter().map(|i| (i.pkg.name.as_str(), i)).collect();
    let named: BTreeSet<&str> = names.iter().map(String::as_str).collect();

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
    // the newest record
    let keep_ok = |name: &str| -> bool {
        match mode {
            Mode::Upgrade => false,
            Mode::Install => !named.contains(name),
            Mode::Remove => true,
        }
    };
    let mut chosen: BTreeMap<String, (Pkg, bool)> = BTreeMap::new(); // name -> (record, fetch)
    let version_of = |chosen: &BTreeMap<String, (Pkg, bool)>, name: &str| -> Option<String> {
        chosen.get(name).map(|(p, _)| p.version.clone())
    };

    let mut todo: Vec<Vec<Rel>> = roots
        .iter()
        .map(|r| {
            vec![Rel {
                name: r.clone(),
                op: String::new(),
                version: String::new(),
            }]
        })
        .collect();
    todo.reverse();
    while let Some(alts) = todo.pop() {
        // already satisfied by the base or by something chosen?
        let sat = alts.iter().any(|r| {
            let have = u
                .base
                .get(&r.name)
                .cloned()
                .or_else(|| version_of(&chosen, &r.name));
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
        // the newest that does, else a provider
        let mut pick: Option<(Pkg, bool)> = None;
        let mut base_too_old: Option<String> = None;
        for r in &alts {
            if let Some(bv) = u.base.get(&r.name) {
                base_too_old.get_or_insert(format!(
                    "{r} is needed, {} has {} {bv}",
                    u.base_name, r.name
                ));
                continue;
            }
            if keep_ok(&r.name) {
                if let Some(i) = inst.get(r.name.as_str()) {
                    if r.op.is_empty() || satisfies(&i.pkg.version, &r.op, &r.version) {
                        pick = Some((i.pkg.clone(), false));
                        break;
                    }
                }
            }
            if let Some(p) = u.pick(r) {
                let fetch = inst
                    .get(p.name.as_str())
                    .is_none_or(|i| i.pkg.version != p.version);
                pick = Some((p.clone(), fetch));
                break;
            }
            let prov = u
                .providers(r)
                .filter(|p| !u.base.contains_key(*p))
                .find_map(|p| {
                    u.pick(&Rel {
                        name: p.to_string(),
                        op: String::new(),
                        version: String::new(),
                    })
                });
            if let Some(p) = prov {
                let fetch = inst
                    .get(p.name.as_str())
                    .is_none_or(|i| i.pkg.version != p.version);
                pick = Some((p.clone(), fetch));
                break;
            }
        }
        let Some((p, fetch)) = pick else {
            let what: Vec<String> = alts.iter().map(Rel::to_string).collect();
            errors.push(match base_too_old {
                Some(b) => b,
                None => format!("nothing provides {}", what.join(" | ")),
            });
            continue;
        };
        if chosen.contains_key(&p.name) {
            // chosen at another version that doesn't satisfy this relation
            let what: Vec<String> = alts.iter().map(Rel::to_string).collect();
            errors.push(format!(
                "conflicting versions of {} ({})",
                p.name,
                what.join(" | ")
            ));
            continue;
        }
        for rels in [parse_rels(&p.depends), parse_rels(&p.pre_depends)] {
            todo.extend(rels.into_iter().rev());
        }
        chosen.insert(p.name.clone(), (p, fetch));
    }
    if !errors.is_empty() {
        errors.dedup();
        return Err(errors);
    }

    let asked: BTreeSet<String> = match mode {
        Mode::Install => installed
            .iter()
            .filter(|i| i.asked)
            .map(|i| i.pkg.name.clone())
            .chain(names.iter().cloned())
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
        .map(|(p, fetch)| {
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
    Ok(Plan { want, drop })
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
    let mut all = distinct(all);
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

/// pkg-resolve --index F --base F --installed F (--install P... | --upgrade | --remove P...)
/// stdout: "want\t<index fields...>\t<asked|dep>\t<fetch|keep>" per package
/// in the new set, then "drop\t<name>" per installed package that goes.
pub fn resolve_cmd(args: &[String]) -> u8 {
    let u = "pkg-resolve --index <f> --base <dpkg.list|dpkg.yaml> [--base-name <name>] --installed <f> (--install <pkg>... | --upgrade | --remove <pkg>...)";
    let (mut index, mut base, mut inst) = (None, None, None);
    let mut base_name = "the base".to_string();
    let mut mode = None;
    let mut names = Vec::new();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--index" => index = it.next(),
            "--base" => base = it.next(),
            "--installed" => inst = it.next(),
            "--base-name" => match it.next() {
                Some(n) => base_name = n.clone(),
                None => return usage(u),
            },
            "--install" => mode = Some(Mode::Install),
            "--upgrade" => mode = Some(Mode::Upgrade),
            "--remove" => mode = Some(Mode::Remove),
            n if mode.is_some() && !n.starts_with('-') => names.push(n.to_string()),
            _ => return usage(u),
        }
    }
    let (Some(index), Some(base), Some(inst), Some(mode)) = (index, base, inst, mode) else {
        return usage(u);
    };
    if mode != Mode::Upgrade && names.is_empty() {
        return usage(u);
    }
    let loaded = read_index(index).and_then(|p| Ok((p, read_base(base)?, read_installed(inst)?)));
    let (pkgs, base, installed) = match loaded {
        Ok(x) => x,
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let uni = Universe::new(pkgs, base, &base_name);
    match resolve(&uni, &installed, mode, &names) {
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

/// pkg-search <index> <term>: "name\tversion\tdescription", best first.
pub fn search(args: &[String]) -> u8 {
    let [index, term] = args else {
        return usage("pkg-search <index> <term>");
    };
    let pkgs = match read_index(index) {
        Ok(p) => newest(p),
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    let t = term.to_lowercase();
    let mut hits: Vec<(u8, &Pkg)> = pkgs
        .values()
        .filter_map(|p| {
            let n = p.name.to_lowercase();
            if n == t {
                Some((0, p))
            } else if n.starts_with(&t) {
                Some((1, p))
            } else if n.contains(&t) {
                Some((2, p))
            } else if p.description.to_lowercase().contains(&t) {
                Some((3, p))
            } else {
                None
            }
        })
        .collect();
    hits.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.name.cmp(&b.1.name)));
    let mut out = std::io::stdout().lock();
    for (_, p) in hits {
        if writeln!(out, "{}\t{}\t{}", p.name, p.version, p.description).is_err() {
            return 2;
        }
    }
    0
}

/// pkg-show <index> <package>: its index line (TSV), or exit 1 with close names.
pub fn show(args: &[String]) -> u8 {
    let [index, name] = args else {
        return usage("pkg-show <index> <package>");
    };
    let pkgs = match read_index(index) {
        Ok(p) => newest(p),
        Err(e) => {
            eprintln!("{e}");
            return 2;
        }
    };
    match pkgs.get(name.as_str()) {
        Some(p) => {
            println!("{}", p.tsv());
            0
        }
        None => {
            let u = Universe::new(pkgs.into_values().collect(), HashMap::new(), "");
            let s = u.suggest(name);
            if s.is_empty() {
                eprintln!("there is no package '{name}'");
            } else {
                eprintln!(
                    "there is no package '{name}' (did you mean: {}?)",
                    s.join(", ")
                );
            }
            1
        }
    }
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
        let plan = resolve(&u, &[], Mode::Install, &["bat".into()]).unwrap();
        assert_eq!(
            names(&plan),
            ["bat", "libgit2-1.7", "libhttp-parser2.9", "libssh2-1t64"]
        );
        assert!(plan
            .want
            .iter()
            .all(|(p, asked, fetch)| *fetch && (*asked == (p.name == "bat"))));
        let plan = resolve(&u, &[], Mode::Install, &["ripgrep".into()]).unwrap();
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
        let err = resolve(&u, &[], Mode::Install, &["emacs".into()]).unwrap_err();
        assert_eq!(
            err,
            ["libc6 (= 2.39-0ubuntu8.12) is needed, core26 has libc6 2.39-0ubuntu8.9"]
        );
    }

    #[test]
    fn unknown_name() {
        let u = uni(vec![p("ripgrep", "14", "")], &[]);
        let err = resolve(&u, &[], Mode::Install, &["ripgrp".into()]).unwrap_err();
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
        let plan = resolve(&u, &inst, Mode::Remove, &["a".into()]).unwrap();
        assert_eq!(names(&plan), ["b", "libx"]);
        assert_eq!(plan.drop, ["a", "liba"]);
        assert!(plan.want.iter().all(|(_, _, fetch)| !fetch));
        assert_eq!(
            resolve(&u, &inst, Mode::Remove, &["zz".into()]).unwrap_err(),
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
        let plan = resolve(&u, &inst, Mode::Install, &["nnn".into()]).unwrap();
        let fetched: Vec<&str> = plan
            .want
            .iter()
            .filter(|w| w.2)
            .map(|w| w.0.name.as_str())
            .collect();
        assert_eq!(fetched, ["nnn"]);
        assert!(plan.drop.is_empty());
        let plan = resolve(&u, &inst, Mode::Upgrade, &[]).unwrap();
        let fetched: Vec<&str> = plan
            .want
            .iter()
            .filter(|w| w.2)
            .map(|w| w.0.name.as_str())
            .collect();
        assert_eq!(fetched, ["libevent", "tmux"]);
        let plan = resolve(&u, &inst, Mode::Install, &["tmux".into()]).unwrap();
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
        let plan = resolve(&u, &[], Mode::Install, &["mutt".into()]).unwrap();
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
        let err = resolve(&u, &[], Mode::Install, &["git".into()]).unwrap_err();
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
        let plan = resolve(&u, &[], Mode::Install, &["vim".into()]).unwrap();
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
        let plan = resolve(&u, &[], Mode::Install, &["emacs".into()]).unwrap();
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
        let err = resolve(&u, &[], Mode::Install, &["libc6-dev".into()]).unwrap_err();
        assert_eq!(
            err,
            ["libc6 (= 2.43-2ubuntu2.5) is needed, core26 has libc6 2.43-2ubuntu2.4"]
        );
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
