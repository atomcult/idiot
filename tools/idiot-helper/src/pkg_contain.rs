//! pkg-contain: idiot pkg never moves or deletes outside its prefix's root.
//!
//! `pkg-contain install <root> <stage> <name>...` walks each named
//! package's staged tree (`<stage>/<name>/files`) and checks every file
//! against the tree as pkg_finish will leave it: `mkdir -p` of the file's
//! directory follows any link already there (pkg_finish's `mv -fT` never
//! follows the file's own name). So at each component of its directory, every entry a
//! layer has there (the root's, and each staged package's) is considered:
//! a link is followed (one branch per link), a directory or nothing goes
//! on. A branch that leaves the root (an absolute target outside it, or a
//! `..` above it) or loops refuses the file. A file name holding a newline
//! is refused too (pkg's lists are one path per line). Prints
//! `package<TAB>path<TAB>reason` for each refusal; exit 1 if any, else 0.
//!
//! `pkg-contain remove <root>` reads paths (relative to the root) on stdin
//! and prints those whose directory resolves inside the root, to delete;
//! the others go to stderr as `path<TAB>reason`. Exit 0.
//!
//! Exit 2: usage or an unreadable root or stage.

use std::collections::{HashMap, VecDeque};
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, BufRead, Write};
use std::os::unix::ffi::OsStrExt;
use std::path::{Component, Path, PathBuf};

const MAX_HOPS: usize = 40;

/// What a layer holds at a path.
#[derive(Clone, Debug, PartialEq)]
enum Entry {
    Link(PathBuf),
    Other,
}

/// A staged package: its name and its links, keyed by relative path.
struct Layer {
    name: String,
    links: HashMap<Vec<OsString>, PathBuf>,
}

struct Tree {
    /// The root, canonicalised.
    root: PathBuf,
    layers: Vec<Layer>,
    /// lstat answers for the root, by relative path (None: nothing there,
    /// or something under it isn't a directory).
    root_cache: std::cell::RefCell<HashMap<Vec<OsString>, Option<Entry>>>,
}

impl Tree {
    fn new(root: &Path, layers: Vec<Layer>) -> io::Result<Tree> {
        Ok(Tree {
            root: fs::canonicalize(root)?,
            layers,
            root_cache: Default::default(),
        })
    }

    /// The root's entry at `p`, read only through real directories: a
    /// prefix that is a link is its own branch, so nothing here follows one.
    fn root_entry(&self, p: &[OsString]) -> Option<Entry> {
        if let Some(e) = self.root_cache.borrow().get(p) {
            return e.clone();
        }
        let e = if p.is_empty() {
            Some(Entry::Other)
        } else if !matches!(self.root_entry(&p[..p.len() - 1]), Some(Entry::Other))
            || !self.root_is_dir(&p[..p.len() - 1])
        {
            None
        } else {
            let full: PathBuf = p.iter().fold(self.root.clone(), |a, c| a.join(c));
            match fs::symlink_metadata(&full) {
                Ok(m) if m.file_type().is_symlink() => fs::read_link(&full).ok().map(Entry::Link),
                Ok(_) => Some(Entry::Other),
                Err(_) => None,
            }
        };
        self.root_cache.borrow_mut().insert(p.to_vec(), e.clone());
        e
    }

    fn root_is_dir(&self, p: &[OsString]) -> bool {
        let full: PathBuf = p.iter().fold(self.root.clone(), |a, c| a.join(c));
        fs::symlink_metadata(full)
            .map(|m| m.is_dir())
            .unwrap_or(false)
    }

    /// The link targets any layer (the root, or a staged package) has at
    /// `p`, and whether some layer has a directory or nothing there (the
    /// plain branch).
    fn entries(&self, p: &[OsString]) -> (Vec<PathBuf>, bool) {
        let mut links = Vec::new();
        let mut plain = false;
        match self.root_entry(p) {
            Some(Entry::Link(t)) => links.push(t),
            _ => plain = true,
        }
        for l in &self.layers {
            if let Some(t) = l.links.get(p) {
                if !links.contains(t) {
                    links.push(t.clone());
                }
            }
        }
        (links, plain)
    }

    /// Check that walking directory `path` (relative components), following
    /// every layer's links, stays in the root.
    fn check(&self, path: &[OsString]) -> Result<(), String> {
        self.walk(Vec::new(), path.iter().cloned().collect(), 0)
    }

    fn walk(
        &self,
        mut done: Vec<OsString>,
        mut rest: VecDeque<OsString>,
        hops: usize,
    ) -> Result<(), String> {
        while let Some(c) = rest.pop_front() {
            if c.is_empty() || c == "." {
                continue;
            }
            if c == ".." {
                if done.pop().is_none() {
                    return Err("a link climbs out of the prefix".into());
                }
                continue;
            }
            done.push(c);
            let (links, plain) = self.entries(&done);
            let at = display(&done);
            for t in links {
                if hops + 1 > MAX_HOPS {
                    return Err(format!("{at}: a link loop"));
                }
                let mut next: VecDeque<OsString> = VecDeque::new();
                let base = if t.is_absolute() {
                    match t.strip_prefix(&self.root) {
                        Ok(r) => {
                            push_components(&mut next, r);
                            Vec::new()
                        }
                        Err(_) => {
                            return Err(format!(
                                "{at} is a link out of the prefix (-> {})",
                                t.display()
                            ))
                        }
                    }
                } else {
                    push_components(&mut next, &t);
                    done[..done.len() - 1].to_vec()
                };
                next.extend(rest.iter().cloned());
                self.walk(base, next, hops + 1).map_err(|e| {
                    if e.contains(" -> ") || e.contains("loop") {
                        e
                    } else {
                        format!("{at} -> {}: {e}", t.display())
                    }
                })?;
            }
            if !plain {
                return Ok(());
            }
        }
        Ok(())
    }
}

fn push_components(q: &mut VecDeque<OsString>, p: &Path) {
    for c in p.components() {
        match c {
            Component::Normal(s) => q.push_back(s.to_os_string()),
            Component::ParentDir => q.push_back("..".into()),
            _ => {}
        }
    }
}

/// A path for output: one line, one field (a newline or tab in a name is
/// written \n or \t).
fn display(p: &[OsString]) -> String {
    p.iter()
        .map(|c| {
            c.to_string_lossy()
                .replace('\\', "\\\\")
                .replace('\n', "\\n")
                .replace('\t', "\\t")
        })
        .collect::<Vec<_>>()
        .join("/")
}

#[cfg(test)]
fn split(p: &str) -> Vec<OsString> {
    p.split('/')
        .filter(|c| !c.is_empty() && *c != ".")
        .map(OsString::from)
        .collect()
}

/// Walk a staged tree: its non-directory entries (relative components),
/// its links, and the names holding a newline.
fn walk_stage(
    dir: &Path,
    rel: &mut Vec<OsString>,
    files: &mut Vec<Vec<OsString>>,
    links: &mut HashMap<Vec<OsString>, PathBuf>,
    bad: &mut Vec<Vec<OsString>>,
) -> io::Result<()> {
    let mut names: Vec<_> = fs::read_dir(dir)?.collect::<Result<_, _>>()?;
    names.sort_by_key(|e| e.file_name());
    for e in names {
        let name = e.file_name();
        rel.push(name.clone());
        if name.as_bytes().contains(&b'\n') {
            bad.push(rel.clone());
            rel.pop();
            continue;
        }
        let ft = e.file_type()?;
        if ft.is_dir() {
            walk_stage(&e.path(), rel, files, links, bad)?;
        } else {
            if ft.is_symlink() {
                links.insert(rel.clone(), fs::read_link(e.path())?);
            }
            files.push(rel.clone());
        }
        rel.pop();
    }
    Ok(())
}

fn install(args: &[String]) -> u8 {
    let [root, stage, names @ ..] = args else {
        eprintln!("usage: idiot-helper pkg-contain install <root> <stage> <name>...");
        return 2;
    };
    let mut layers = Vec::new();
    let mut files = Vec::new();
    let mut refused: Vec<(String, String, String)> = Vec::new();
    for n in names {
        let mut f = Vec::new();
        let mut links = HashMap::new();
        let mut bad = Vec::new();
        if let Err(e) = walk_stage(
            &Path::new(stage).join(n).join("files"),
            &mut Vec::new(),
            &mut f,
            &mut links,
            &mut bad,
        ) {
            eprintln!("idiot-helper: pkg-contain: {n}: {e}");
            return 2;
        }
        for b in bad {
            refused.push((n.clone(), display(&b), "a newline in a file name".into()));
        }
        files.push(f);
        layers.push(Layer {
            name: n.clone(),
            links,
        });
    }
    if fs::create_dir_all(root).is_err() {
        eprintln!("idiot-helper: pkg-contain: can't read {root}");
        return 2;
    }
    let tree = match Tree::new(Path::new(root), layers) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("idiot-helper: pkg-contain: {root}: {e}");
            return 2;
        }
    };
    // a directory checked once serves every file in it
    let mut dirs: HashMap<Vec<OsString>, Result<(), String>> = HashMap::new();
    for (i, f) in files.iter().enumerate() {
        for p in f {
            let parent = &p[..p.len() - 1];
            let r = dirs
                .entry(parent.to_vec())
                .or_insert_with(|| tree.check(parent))
                .clone();
            if let Err(why) = r {
                refused.push((tree.layers[i].name.clone(), display(p), why));
            }
        }
    }
    let out = io::stdout();
    let mut out = out.lock();
    for (n, p, why) in &refused {
        let _ = writeln!(out, "{n}\t{p}\t{why}");
    }
    u8::from(!refused.is_empty())
}

fn remove(args: &[String]) -> u8 {
    let [root] = args else {
        eprintln!("usage: idiot-helper pkg-contain remove <root>");
        return 2;
    };
    let tree = match Tree::new(Path::new(root), Vec::new()) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("idiot-helper: pkg-contain: {root}: {e}");
            return 2;
        }
    };
    let mut dirs: HashMap<Vec<OsString>, Result<(), String>> = HashMap::new();
    let (out, err) = (io::stdout(), io::stderr());
    let (mut out, mut err) = (out.lock(), err.lock());
    for line in io::stdin().lock().split(b'\n') {
        let Ok(line) = line else { break };
        if line.is_empty() {
            continue;
        }
        let p: Vec<OsString> = OsStr::from_bytes(&line)
            .to_string_lossy()
            .split('/')
            .filter(|c| !c.is_empty() && *c != ".")
            .map(OsString::from)
            .collect();
        let r = if p.iter().any(|c| c == "..") {
            Err("a path that climbs out of the prefix".to_string())
        } else {
            let parent = &p[..p.len().saturating_sub(1)];
            dirs.entry(parent.to_vec())
                .or_insert_with(|| tree.check(parent))
                .clone()
        };
        match r {
            Ok(()) => {
                let _ = out.write_all(&line);
                let _ = out.write_all(b"\n");
            }
            Err(why) => {
                let _ = writeln!(err, "{}\t{why}", String::from_utf8_lossy(&line));
            }
        }
    }
    0
}

pub fn run(args: &[String]) -> u8 {
    match args.split_first() {
        Some((m, rest)) if m == "install" => install(rest),
        Some((m, rest)) if m == "remove" => remove(rest),
        _ => {
            eprintln!(
                "usage: idiot-helper pkg-contain install <root> <stage> <name>...\n       idiot-helper pkg-contain remove <root>"
            );
            2
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::symlink;

    struct T(PathBuf);
    impl T {
        fn new(tag: &str) -> T {
            let d =
                std::env::temp_dir().join(format!("idiot-contain-{tag}-{}", std::process::id()));
            let _ = fs::remove_dir_all(&d);
            fs::create_dir_all(d.join("root")).unwrap();
            fs::create_dir_all(d.join("stage")).unwrap();
            fs::create_dir_all(d.join("victim")).unwrap();
            T(d)
        }
        fn p(&self, s: &str) -> PathBuf {
            self.0.join(s)
        }
        fn file(&self, s: &str) {
            let p = self.p(s);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            fs::write(p, "x").unwrap();
        }
        fn link(&self, s: &str, to: &str) {
            let p = self.p(s);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            symlink(to, p).unwrap();
        }
        fn install(&self, names: &[&str]) -> (u8, String) {
            let mut a = vec![
                self.p("root").display().to_string(),
                self.p("stage").display().to_string(),
            ];
            a.extend(names.iter().map(|s| s.to_string()));
            // capture by re-running the logic: stdout isn't capturable here,
            // so check through the tree directly
            let code = install_quiet(&a);
            (code.0, code.1)
        }
    }
    impl Drop for T {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// install's logic, returning the refusals instead of printing them.
    fn install_quiet(args: &[String]) -> (u8, String) {
        let [root, stage, names @ ..] = args else {
            panic!()
        };
        let mut layers = Vec::new();
        let mut files = Vec::new();
        let mut out = String::new();
        for n in names {
            let (mut f, mut l, mut b) = (Vec::new(), HashMap::new(), Vec::new());
            walk_stage(
                &Path::new(stage).join(n).join("files"),
                &mut Vec::new(),
                &mut f,
                &mut l,
                &mut b,
            )
            .unwrap();
            for x in b {
                out += &format!("{n}\t{}\tnewline\n", display(&x));
            }
            files.push(f);
            layers.push(Layer {
                name: n.clone(),
                links: l,
            });
        }
        let tree = Tree::new(Path::new(root), layers).unwrap();
        for (i, f) in files.iter().enumerate() {
            for p in f {
                let r = tree.check(&p[..p.len() - 1]);
                if let Err(w) = r {
                    out += &format!("{}\t{}\t{w}\n", tree.layers[i].name, display(p));
                }
            }
        }
        (u8::from(!out.is_empty()), out)
    }

    #[test]
    fn link_to_outside_in_the_same_change() {
        // a staged tree can't hold a link and a file under it (the file
        // would be under the target): two packages of one change can
        let t = T::new("own");
        let v = t.p("victim").display().to_string();
        t.link("stage/a/files/usr/lib/x", &v);
        t.file("stage/b/files/usr/lib/x/payload");
        let (c, o) = t.install(&["a", "b"]);
        assert_eq!(c, 1, "{o}");
        assert!(o.contains("b\tusr/lib/x/payload\t"), "{o}");
        assert!(o.contains("out of the prefix"), "{o}");
    }

    #[test]
    fn climbing_link_in_root() {
        let t = T::new("climb");
        t.link("root/usr/share/y", "../../../..");
        t.file("stage/b/files/usr/share/y/payload");
        let (c, o) = t.install(&["b"]);
        assert_eq!(c, 1, "{o}");
        assert!(o.contains("climbs out"), "{o}");
    }

    #[test]
    fn climbing_link_in_other_package() {
        let t = T::new("other");
        t.link("stage/a/files/usr/share/y", "../../..");
        t.file("stage/b/files/usr/share/y/payload");
        let (c, o) = t.install(&["a", "b"]);
        assert_eq!(c, 1, "{o}");
        assert!(o.contains("b\tusr/share/y/payload"), "{o}");
    }

    #[test]
    fn links_inside_are_fine() {
        let t = T::new("inside");
        t.link("stage/a/files/usr/bin/vi", "../lib/vim/vi");
        t.file("stage/a/files/usr/lib/vim/vi");
        t.file("stage/a/files/usr/lib/jvm/java-21/bin/java");
        t.link("stage/a/files/usr/lib/jvm/default", "java-21");
        t.file("stage/b/files/usr/lib/jvm/default/lib/x.jar");
        let root = fs::canonicalize(t.p("root")).unwrap();
        t.link("root/lib", &root.join("usr/lib").display().to_string());
        t.file("stage/a/files/lib/libx.so");
        let (c, o) = t.install(&["a", "b"]);
        assert_eq!(c, 0, "{o}");
    }

    #[test]
    fn file_link_to_host_is_fine() {
        let t = T::new("certs");
        t.link("stage/a/files/usr/lib/ssl/certs", "/etc/ssl/certs");
        t.file("stage/a/files/usr/lib/ssl/openssl.cnf");
        let (c, o) = t.install(&["a"]);
        assert_eq!(c, 0, "{o}");
    }

    #[test]
    fn replacing_a_link_to_the_host() {
        // mv -fT replaces the link itself: an upgrade of openssl is fine
        let t = T::new("onto");
        t.link("root/usr/lib/ssl/certs", "/etc/ssl/certs");
        t.link("stage/a/files/usr/lib/ssl/certs", "/etc/ssl/certs");
        assert_eq!(t.install(&["a"]).0, 0);
    }

    #[test]
    fn newline_name() {
        let t = T::new("nl");
        t.file("stage/a/files/usr/bin/a\n..");
        let (c, o) = t.install(&["a"]);
        assert_eq!(c, 1, "{o}");
        assert_eq!(o, "a\tusr/bin/a\\n..\tnewline\n");
    }

    #[test]
    fn two_packages_one_path() {
        let t = T::new("two");
        t.file("stage/a/files/usr/share/doc-x/f");
        t.file("stage/b/files/usr/share/doc-x/f");
        assert_eq!(t.install(&["a", "b"]).0, 0);
    }

    #[test]
    fn loop_is_refused() {
        let t = T::new("loop");
        t.link("root/usr/a", "b");
        t.link("root/usr/b", "a");
        t.file("stage/a/files/usr/a/f");
        let (c, o) = t.install(&["a"]);
        assert_eq!(c, 1, "{o}");
        assert!(o.contains("loop"), "{o}");
    }

    #[test]
    fn remove_skips_what_leaves() {
        let t = T::new("rm");
        let v = t.p("victim").display().to_string();
        t.link("root/usr/lib/x", &v);
        t.file("root/usr/bin/ok");
        let tree = Tree::new(&t.p("root"), Vec::new()).unwrap();
        assert!(tree.check(&split("usr/bin")).is_ok());
        assert!(tree.check(&split("usr/lib/x")).is_err());
        // a missing path is fine
        assert!(tree.check(&split("usr/nope/deeper")).is_ok());
    }
}
