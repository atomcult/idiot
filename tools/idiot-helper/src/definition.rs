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
//!
//! Exit status: 0 ok (check: no errors), 1 not a definition (check: at
//! least one error), 2 usage or an unreadable file. sh owns the wording
//! around these lines, and the checks that need the filesystem or a model.

use std::io::Write;

use yaml_rust2::{Yaml, YamlLoader};

const USAGE: &str = "usage: idiot-helper definition read <file>
       idiot-helper definition check <file>";

type Res<T> = Result<T, (u8, String)>;

pub const ARCHES: &[&str] = &["amd64", "armhf", "arm64", "s390x", "ppc64el", "riscv64"];
const CLASSES: &[&str] = &["preinstalled", "cloud", "installer"];
const GADGET_TYPES: &[&str] = &["git", "directory", "prebuilt"];
const ROOTFS_SOURCES: &[&str] = &["seed", "tarball", "archive-tasks"];
/// Artifacts that are disks: they need a gadget.
const DISK_ARTIFACTS: &[&str] = &["img", "iso", "qcow2"];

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
const GADGET_KEYS: &[&str] = &["url", "type", "ref", "branch", "target"];
const ROOTFS_KEYS: &[&str] = &[
    "components",
    "archive",
    "flavor",
    "mirror",
    "pocket",
    "seed",
    "tarball",
    "archive-tasks",
    "sources-list-deb822",
];
const CUSTOMIZATION_KEYS: &[&str] = &[
    "components",
    "pocket",
    "installer",
    "cloud-init",
    "extra-ppas",
    "extra-packages",
    "extra-snaps",
    "fstab",
    "manual",
];
const ARTIFACT_KEYS: &[&str] = &[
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

/// The file's one YAML document, when it is an image definition: a mapping
/// with a `class` or a `rootfs` key (so another YAML file is told apart
/// from a definition with mistakes in it).
fn parse(bytes: &[u8]) -> Res<Yaml> {
    let text = std::str::from_utf8(bytes).map_err(|_| (1, "not UTF-8 text".to_string()))?;
    let mut docs =
        YamlLoader::load_from_str(text).map_err(|e| (1, format!("not valid YAML: {e}")))?;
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

/// A key's value as text, when it is a scalar that isn't blank.
fn text(v: &Yaml, key: &str) -> Option<String> {
    get(v, key)
        .and_then(scalar)
        .filter(|s| !s.trim().is_empty())
}

fn is_map(v: Option<&Yaml>) -> bool {
    matches!(v, Some(Yaml::Hash(_)))
}

/// Warn about each key of mapping `v` that isn't in `known`.
fn unknown_keys(v: &Yaml, at: &str, known: &[&str], r: &mut Report) {
    let Yaml::Hash(h) = v else { return };
    for k in h.keys() {
        let key = scalar(k).unwrap_or_default();
        if !known.contains(&key.as_str()) {
            r.warning(
                &join(at, &key),
                "idiot doesn't know this key (ubuntu-image may)",
            );
        }
    }
}

fn one_of(what: &str, value: &str, allowed: &[&str], r: &mut Report) {
    if !allowed.contains(&value) {
        r.error(what, format!("is '{value}', not {}", list(allowed)));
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
    unknown_keys(doc, "", TOP_KEYS, &mut r);

    for key in ["name", "display-name", "architecture", "series", "class"] {
        if text(doc, key).is_none() {
            r.error(key, "is missing or blank");
        }
    }
    if let Some(a) = text(doc, "architecture") {
        one_of("architecture", &a, ARCHES, &mut r);
    }
    if let Some(c) = text(doc, "class") {
        one_of("class", &c, CLASSES, &mut r);
    }

    let gadget = get(doc, "gadget");
    match gadget {
        None | Some(Yaml::Null) => {}
        Some(g @ Yaml::Hash(_)) => {
            unknown_keys(g, "gadget", GADGET_KEYS, &mut r);
            if text(g, "url").is_none() {
                r.error("gadget.url", "is missing or blank");
            }
            match text(g, "type") {
                Some(t) => one_of("gadget.type", &t, GADGET_TYPES, &mut r),
                None => r.error("gadget.type", "is missing or blank"),
            }
        }
        Some(_) => r.error("gadget", "isn't a mapping"),
    }
    let has_gadget = is_map(gadget);

    match get(doc, "rootfs") {
        Some(fs @ Yaml::Hash(_)) => {
            unknown_keys(fs, "rootfs", ROOTFS_KEYS, &mut r);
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

    if let Some(c @ Yaml::Hash(_)) = get(doc, "customization") {
        unknown_keys(c, "customization", CUSTOMIZATION_KEYS, &mut r);
    }

    match get(doc, "artifacts") {
        Some(a @ Yaml::Hash(h)) if !h.is_empty() => {
            unknown_keys(a, "artifacts", ARTIFACT_KEYS, &mut r);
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
        assert_eq!(
            errors(&GOOD.replace("  url: file://gadget\n", "")),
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
        assert_eq!(warnings(&text), ["flavour", "gadget.depth"]);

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
}
