//! `ui definition <file.yaml> --result <file> [options]`: the definition
//! sheet of `idiot image define`.
//!
//! One screen shows a classic image definition in sections: a row for
//! every key of [`crate::schema`] (the image, the gadget, the model, the
//! root filesystem, the customization), then its lists (snaps, packages,
//! PPAs, fstab, manual's six, artifacts), whose entries unfold into a row
//! for each of their keys, and one row for each key the schema doesn't
//! have. The model is the YAML tree itself, edited by path, so what the
//! sheet doesn't show is carried untouched. The structural rules of `idiot image check`
//! ([`crate::definition::problems`]) run when it opens and after every
//! change.
//!
//! Some values follow another until the user sets them: the display
//! name and the artifact names follow the name, the seed branch the
//! series, the mirror the architecture, the gadget and kernel the board.
//! `--given` names the paths set on the command line; a value that
//! differs from what it would follow when the sheet opens is set too.
//!
//! A PPA's `auth` and a user's `password` are never drawn: not when set,
//! not while typed. A document (cloud-init's files) is edited in
//! `$VISUAL`/`$EDITOR`, on its own.
//!
//! Options: `--given p,…`, `--problems <file>` (`error|warning\tat\tmsg`
//! lines from sh's check of the files and the model, shown until the value
//! they are at changes), `--boards <file>` (share/imagedefs/boards),
//! `--series "a b c"`, `--snaps-cmd <cmd>` (prints the snaps the
//! credential sees, one per line, the name first), `--channels-cmd <cmd>`
//! (run with `--arch <arch> <snap>`; prints `channel\tarch\trev\tversion`).
//!
//! `w` prints the YAML on stdout and writes the result file (`set=<path>`
//! for each value the user set, to give back with `--given`). Exit status
//! as the other screens: 0 written, 1 cancelled, 2 usage, 3 no terminal.

use super::sheet::{Fold, Load, Menu as SheetMenu};
use super::theme::Theme;
use super::widgets::{self, Chrome, Input};
use super::{Flow, Screen};
use crate::definition::{self as def, Problem};
use crate::schema::{self, Ty};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Clear, List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use yaml_rust2::Yaml;

const PORTS: &str = "http://ports.ubuntu.com/";
const SEEDS: &str = "git://git.launchpad.net/~ubuntu-core-dev/ubuntu-seeds/+git/";
const SEED_NAMES: &[&str] = &["server", "minimal", "standard", "cloud-image"];
const SNAPS: &str = "customization.extra-snaps";
const PACKAGES: &str = "customization.extra-packages";
const PPAS: &str = "customization.extra-ppas";
/// The lists of entries with rows of their own kind (snaps, packages,
/// PPAs and artifacts have theirs): each entry unfolds into its keys.
const LISTS: &[&str] = &[
    "customization.fstab",
    "customization.manual.make-dirs",
    "customization.manual.copy-file",
    "customization.manual.execute",
    "customization.manual.touch-file",
    "customization.manual.add-group",
    "customization.manual.add-user",
];
/// The message of the check's warning for a key the schema lacks.
const UNKNOWN: &str = "idiot doesn't know this key";
/// The gadget's keys a board gives.
const BOARD_KEYS: &[&str] = &["gadget.url", "gadget.type", "gadget.branch"];

/// A board: the gadget and kernel proposed for its architectures.
#[derive(Clone, Debug, PartialEq)]
struct Board {
    name: String,
    arches: Vec<String>,
    url: String,
    ty: String,
    branch: String,
    kernel: String,
}

/// share/imagedefs/boards: tab-separated, `#` comments.
fn read_boards(text: &str) -> Vec<Board> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            (f.len() >= 6).then(|| Board {
                name: f[0].into(),
                arches: f[1].split(',').map(str::to_string).collect(),
                url: f[2].into(),
                ty: f[3].into(),
                branch: f[4].into(),
                kernel: f[5].into(),
            })
        })
        .collect()
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    Text,
    /// A list of words, edited as one line.
    Words,
    Choice,
    /// Text of several lines: edited in the editor, on its own.
    Doc,
}

#[derive(Clone, Debug, PartialEq)]
enum Row {
    Head(&'static str),
    /// A scalar (or a list of words) at a fixed path.
    Key(&'static str),
    Board,
    /// The root filesystem's source: seed, tarball or archive-tasks.
    Source,
    /// Snaps, Packages, PPAs or Artifacts.
    ListHead(&'static str),
    Snap(usize),
    Package(usize),
    Ppa(usize),
    /// `artifacts.img.0` or `artifacts.manifest`.
    Artifact(String),
    /// A list of entries (a path in `LISTS`).
    List(&'static str),
    /// An entry of such a list: `customization.fstab.0`.
    Entry(String),
    /// A key of an unfolded entry: `customization.fstab.0.dump`.
    Field(String),
    /// A key the schema doesn't have: carried, edited with `e`.
    Part(String),
}

/// A key row's label and how it is edited.
fn key_info(path: &str) -> (&'static str, Kind) {
    match path {
        "name" => ("name", Kind::Text),
        "display-name" => ("display-name", Kind::Text),
        "revision" => ("revision", Kind::Text),
        "architecture" => ("architecture", Kind::Choice),
        "series" => ("series", Kind::Choice),
        "class" => ("class", Kind::Choice),
        "kernel" => ("kernel", Kind::Text),
        "gadget.type" => ("type", Kind::Choice),
        "gadget.url" => ("url", Kind::Text),
        "gadget.branch" => ("branch", Kind::Text),
        "gadget.ref" => ("ref", Kind::Text),
        "gadget.target" => ("target", Kind::Text),
        "model-assertion" => ("model-assertion", Kind::Text),
        "rootfs.seed.urls" => ("seed urls", Kind::Words),
        "rootfs.seed.names" => ("seed names", Kind::Words),
        "rootfs.seed.branch" => ("seed branch", Kind::Text),
        "rootfs.tarball.url" => ("tarball url", Kind::Text),
        "rootfs.tarball.sha256sum" => ("sha256sum", Kind::Text),
        "rootfs.tarball.gpg" => ("gpg", Kind::Text),
        "rootfs.archive-tasks" => ("tasks", Kind::Words),
        "rootfs.mirror" => ("mirror", Kind::Text),
        "rootfs.pocket" => ("pocket", Kind::Choice),
        "rootfs.components" => ("components", Kind::Words),
        "rootfs.archive" => ("archive", Kind::Text),
        "rootfs.flavor" => ("flavor", Kind::Text),
        "rootfs.sources-list-deb822" => ("deb822 sources", Kind::Choice),
        "rootfs.seed.vcs" => ("seed vcs", Kind::Choice),
        "customization.components" => ("components", Kind::Words),
        "customization.pocket" => ("pocket", Kind::Choice),
        "customization.installer.preseeds" => ("preseeds", Kind::Words),
        "customization.installer.layers" => ("layers", Kind::Words),
        "customization.cloud-init.meta-data" => ("meta-data", Kind::Doc),
        "customization.cloud-init.user-data" => ("user-data", Kind::Doc),
        "customization.cloud-init.network-config" => ("network-config", Kind::Doc),
        _ => ("", Kind::Text),
    }
}

/// What a key is for, in a line or two: the pane beside the rows says it.
fn describe(path: &str) -> &'static str {
    schema::key(path).map_or("", |(k, _)| k.about)
}

/// The schema's key at `path` (not one word of a list of words).
fn schema_key(path: &str) -> Option<&'static schema::Key> {
    schema::key(path).filter(|(_, word)| !word).map(|(k, _)| k)
}

/// Whether what is at `path` is never drawn.
fn secret(path: &str) -> bool {
    schema_key(path).is_some_and(|k| k.secret)
}

/// How the value at `path` is edited, by its key's type.
fn kind(path: &str) -> Kind {
    match schema_key(path) {
        Some(k) if k.ty == Ty::Words => Kind::Words,
        Some(k) if k.ty == Ty::Doc => Kind::Doc,
        Some(k) if k.ty == Ty::Bool || !k.values.is_empty() => Kind::Choice,
        _ => Kind::Text,
    }
}

/// A path's last key.
fn leaf(path: &str) -> &str {
    path.rsplit('.').next().unwrap_or(path)
}

/// The path above `path`: a key's entry, an entry's list.
fn above(path: &str) -> &str {
    path.rsplit_once('.').map_or("", |(a, _)| a)
}

/// A row's label: the sheet's own for a key with a row of its own, else
/// the key.
fn label(path: &str) -> &str {
    match key_info(path).0 {
        "" => leaf(path),
        l => l,
    }
}

/// The paths of the keys of the entry at `at` (a list's entry, or an
/// artifact that is one mapping), in the schema's order.
fn entry_fields(at: &str) -> Vec<String> {
    let prefix = format!("{}.", schema::pattern(at));
    schema::KEYS
        .iter()
        .filter_map(|k| k.path.strip_prefix(prefix.as_str()))
        .filter(|rest| !rest.contains('.'))
        .map(|rest| format!("{at}.{rest}"))
        .collect()
}

/// An entry with several keys unfolds; one with a single key is that key.
fn foldable(at: &str) -> bool {
    entry_fields(at).len() > 1
}

/// The list of `LISTS` the entry at `at` is in.
fn listed(at: &str) -> Option<&'static str> {
    LISTS.iter().copied().find(|l| above(at) == *l)
}

/// A list's title: `fstab`, `manual make-dirs`.
fn list_title(list: &str) -> String {
    list.strip_prefix("customization.")
        .unwrap_or(list)
        .replace('.', " ")
}

/// A value being typed that is never drawn: a dot for each character.
fn masked(input: &Input, t: Theme) -> Vec<Span<'static>> {
    vec![
        Span::styled("•".repeat(input.text().chars().count()), t.bold()),
        Span::styled(" ", t.selected()),
    ]
}

#[derive(Clone, Debug, PartialEq)]
enum Purpose {
    /// One of a key's fixed values (the key's path).
    Pick(String),
    Board,
    Source,
    AddArtifact,
    AddSnap,
    /// The channel of the snap at this index.
    Channel(usize),
}

type Menu = SheetMenu<Purpose>;

enum Mode {
    Browse,
    /// A row's value edited in place (the path it is written to).
    Edit(String, Input),
    /// A new list entry's name, asked in a small pane.
    Ask(String, String, Input),
    Menu(Box<Menu>),
    Confirm,
}

const KEYS: [(&str, &str); 6] = [
    ("↑↓", "move"),
    ("Enter", "edit"),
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
const LIST_KEYS: [(&str, &str); 7] = [
    ("↑↓", "move"),
    ("Enter", "edit"),
    ("a", "add"),
    ("d", "remove"),
    ("w", "write"),
    ("Esc", "cancel"),
    ("?", "keys"),
];
const HELP: [(&str, &str); 12] = [
    ("↑↓ / k j", "move (Ctrl-N/P or Alt-J/K: also in a menu)"),
    ("PgUp PgDn g G", "move further"),
    (
        "Enter",
        "edit the value or pick from its choices; on an entry, show its keys",
    ),
    ("← → / h l", "fold an entry's keys away, or show them"),
    ("a", "add an entry (in its list)"),
    (
        "d",
        "remove the entry or value; a value that followed follows again",
    ),
    (
        "e",
        "open the definition as YAML in $VISUAL/$EDITOR, then back",
    ),
    ("w", "write (not while there are errors)"),
    ("Esc / q", "cancel: nothing is written"),
    ("* after a label", "the key may be left out"),
    (
        "✗  !",
        "an error, a warning: the pane beside the rows says what",
    ),
    ("?", "these keys"),
];

struct Sheet {
    doc: Yaml,
    /// The YAML as the sheet opened, to tell whether anything changed.
    orig: String,
    t: Theme,
    rows: Vec<Row>,
    state: ListState,
    mode: Mode,
    problems: Vec<Problem>,
    /// sh's problems (files, the model), each with what its place held:
    /// shown until that changes.
    store: Vec<(Problem, String)>,
    /// The paths the user (or an option) set: they follow nothing.
    set: BTreeSet<String>,
    /// What an artifact's name adds to the definition's name, while it
    /// follows it (by the artifact's name path).
    suffix: BTreeMap<String, String>,
    /// The board the gadget and kernel are taken from.
    board: Option<String>,
    /// The board follows the architecture.
    auto_board: bool,
    boards: Vec<Board>,
    series: Vec<String>,
    snaps_cmd: Option<String>,
    channels_cmd: Option<String>,
    cache: HashMap<String, Vec<String>>,
    message: Option<(String, bool)>,
    help: bool,
    out: Option<String>,
    editor: String,
    work: PathBuf,
    /// Text from the editor that wasn't a definition: `e` opens it again.
    bad_edit: Option<String>,
    /// The entries unfolded into their keys.
    fold: Fold,
    /// The document Enter was pressed on: the editor opens on it alone.
    doc_edit: Option<String>,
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

fn plural(n: usize, what: &str) -> String {
    format!("{n} {what}{}", if n == 1 { "" } else { "s" })
}

/// The label column: the longest label and its ` *` (model-assertion).
const LABEL: usize = 18;

/// What the pane says of a value that follows another ("follows name",
/// "from board pc").
fn follow_hint(follows: &str) -> String {
    if follows.starts_with("from ") {
        format!("It comes {follows} until you set it.")
    } else {
        format!("It {follows} until you set it.")
    }
}

impl Sheet {
    fn new(doc: Yaml, t: Theme, boards: Vec<Board>, series: Vec<String>) -> Sheet {
        let orig = def::emit(&doc).unwrap_or_default();
        let mut s = Sheet {
            doc,
            orig,
            t,
            rows: Vec::new(),
            state: ListState::default(),
            mode: Mode::Browse,
            problems: Vec::new(),
            store: Vec::new(),
            set: BTreeSet::new(),
            suffix: BTreeMap::new(),
            board: None,
            auto_board: false,
            boards,
            series,
            snaps_cmd: None,
            channels_cmd: None,
            cache: HashMap::new(),
            message: None,
            help: false,
            out: None,
            editor: editor(),
            work: std::env::temp_dir(),
            bad_edit: None,
            fold: Fold::default(),
            doc_edit: None,
        };
        s.state.select(Some(1));
        s
    }

    /// A sheet on `doc`, with `given` set on the command line: what
    /// follows is settled, and that is where the sheet starts from.
    fn open(
        doc: Yaml,
        t: Theme,
        boards: Vec<Board>,
        series: Vec<String>,
        given: &[String],
    ) -> Sheet {
        let mut s = Sheet::new(doc, t, boards, series);
        s.set = given.iter().cloned().collect();
        s.settle();
        s.refresh();
        s.orig = def::emit(&s.doc).unwrap_or_default();
        s
    }

    /// sh's problems, each kept until what it is at changes.
    fn keep(&mut self, problems: Vec<Problem>) {
        self.store = problems
            .into_iter()
            .map(|p| {
                let was = self.snapshot(&p.at);
                (p, was)
            })
            .collect();
    }

    // ---- the tree ---------------------------------------------------------

    fn get(&self, path: &str) -> Option<String> {
        def::text_at(&self.doc, path)
    }

    fn has(&self, path: &str) -> bool {
        !matches!(def::at(&self.doc, path), None | Some(Yaml::Null))
    }

    /// The words of the list at `path`.
    fn words(&self, path: &str) -> Vec<String> {
        match def::at(&self.doc, path) {
            Some(Yaml::Array(a)) => (0..a.len())
                .filter_map(|i| self.get(&format!("{path}.{i}")))
                .collect(),
            _ => Vec::new(),
        }
    }

    fn len(&self, path: &str) -> usize {
        match def::at(&self.doc, path) {
            Some(Yaml::Array(a)) => a.len(),
            _ => 0,
        }
    }

    fn apply(&mut self, records: &str) -> bool {
        match def::apply(self.doc.clone(), records) {
            Ok(d) => {
                self.doc = d;
                true
            }
            Err((_, m)) => {
                self.say(m, true);
                false
            }
        }
    }

    /// Set the scalar at `path`; an empty value removes it.
    fn put(&mut self, path: &str, v: &str) -> bool {
        let json = serde_json::Value::String(v.to_string()).to_string();
        self.apply(&format!("x\t{path}\t{json}\n"))
    }

    /// Remove what is at `path`, whatever it is.
    fn remove(&mut self, path: &str) -> bool {
        self.apply(&format!("d\t{path}\n"))
    }

    fn put_words(&mut self, path: &str, words: &[&str]) -> bool {
        let mut rec = format!("d\t{path}\n");
        for (i, w) in words.iter().enumerate() {
            let json = serde_json::Value::String((*w).to_string()).to_string();
            rec.push_str(&format!("x\t{path}.{i}\t{json}\n"));
        }
        self.apply(&rec)
    }

    // ---- what follows what --------------------------------------------------

    fn boards_for(&self, arch: &str) -> Vec<&Board> {
        self.boards
            .iter()
            .filter(|b| b.arches.iter().any(|a| a == arch))
            .collect()
    }

    fn board(&self) -> Option<Board> {
        let name = self.board.as_ref()?;
        self.boards.iter().find(|b| &b.name == name).cloned()
    }

    /// Each artifact's name path.
    fn artifact_paths(&self) -> Vec<String> {
        match def::at(&self.doc, "artifacts") {
            Some(a) => def::artifact_names(a)
                .into_iter()
                .map(|(at, _)| at)
                .collect(),
            None => Vec::new(),
        }
    }

    /// Settle what follows, from the definition as it is: when the sheet
    /// opens and after the editor. A value that isn't what it would
    /// follow is the user's; what was set stays set.
    fn settle(&mut self) {
        let name = self.get("name").unwrap_or_default();
        if self.get("display-name").is_some_and(|d| d != name) {
            self.set.insert("display-name".into());
        }
        self.suffix.clear();
        for at in self.artifact_paths() {
            let path = format!("{at}.name");
            if self.set.contains(&path) {
                continue;
            }
            match self.get(&path) {
                Some(v) if v.starts_with(&name) => {
                    self.suffix.insert(path, v[name.len()..].to_string());
                }
                _ => {
                    self.set.insert(path);
                }
            }
        }
        if self.has("rootfs.seed") && self.get("rootfs.seed.branch") != self.get("series") {
            self.set.insert("rootfs.seed.branch".into());
        }
        if self.get("rootfs.mirror") != self.mirror_for() {
            self.set.insert("rootfs.mirror".into());
        }
        // the board: the one whose gadget this is
        let arch = self.get("architecture").unwrap_or_default();
        let gadget = |k: &str| self.get(k).unwrap_or_default();
        let (url, ty, branch) = (
            gadget("gadget.url"),
            gadget("gadget.type"),
            gadget("gadget.branch"),
        );
        let matched = self
            .boards
            .iter()
            .filter(|b| b.url == url && b.ty == ty && b.branch == branch)
            .max_by_key(|b| b.arches.contains(&arch))
            .map(|b| b.name.clone());
        let none_here = !self.has("gadget") && self.boards_for(&arch).is_empty();
        self.auto_board = matched.is_some() || none_here;
        if matched.is_none() {
            for k in BOARD_KEYS {
                if self.get(k).is_some() {
                    self.set.insert((*k).into());
                }
            }
        }
        self.board = matched;
        // a kernel that isn't the board's is the user's; so is none at
        // all beside a board's gadget: none is added on the board's behalf
        if self.get("kernel") != self.board().map(|b| b.kernel) {
            self.set.insert("kernel".into());
        }
    }

    fn mirror_for(&self) -> Option<String> {
        match self.get("architecture").as_deref() {
            None | Some("amd64") => None,
            Some(_) => Some(PORTS.into()),
        }
    }

    /// What `path` follows, when it still does.
    fn follows(&self, path: &str) -> Option<String> {
        if self.set.contains(path) {
            return None;
        }
        match path {
            "display-name" => Some("follows name".into()),
            "rootfs.seed.branch" => Some("follows series".into()),
            "rootfs.mirror" => Some("follows architecture".into()),
            "kernel" | "gadget.url" | "gadget.type" | "gadget.branch" => {
                self.board.as_ref().map(|b| format!("from board {b}"))
            }
            p if self.suffix.contains_key(p) => Some("follows name".into()),
            _ => None,
        }
    }

    /// Recompute every value that still follows another.
    fn follow(&mut self) {
        let name = self.get("name").unwrap_or_default();
        if !self.set.contains("display-name") {
            self.put("display-name", &name);
        }
        for (path, suffix) in self.suffix.clone() {
            if !self.set.contains(&path) && self.has(&path) {
                self.put(&path, &format!("{name}{suffix}"));
            }
        }
        if self.has("rootfs.seed") && !self.set.contains("rootfs.seed.branch") {
            let series = self.get("series").unwrap_or_default();
            self.put("rootfs.seed.branch", &series);
        }
        if !self.set.contains("rootfs.mirror") {
            let m = self.mirror_for().unwrap_or_default();
            self.put("rootfs.mirror", &m);
        }
        if self.auto_board {
            let arch = self.get("architecture").unwrap_or_default();
            let fits = self.board().is_some_and(|b| b.arches.contains(&arch));
            if !fits {
                self.board = self.boards_for(&arch).first().map(|b| b.name.clone());
            }
            self.apply_board();
        }
    }

    /// Give the gadget and kernel that still follow the board its values
    /// (none, without a board).
    fn apply_board(&mut self) {
        let b = self.board();
        let value = |k: &str| -> String {
            match (&b, k) {
                (Some(b), "gadget.url") => b.url.clone(),
                (Some(b), "gadget.type") => b.ty.clone(),
                (Some(b), "gadget.branch") => b.branch.clone(),
                (Some(b), _) => b.kernel.clone(),
                (None, _) => String::new(),
            }
        };
        for k in ["gadget.url", "gadget.type", "gadget.branch", "kernel"] {
            if !self.set.contains(k) {
                self.put(k, &value(k));
            }
        }
    }

    // ---- rows -----------------------------------------------------------------

    fn source(&self) -> Option<&'static str> {
        def::ROOTFS_SOURCES
            .iter()
            .copied()
            .find(|k| self.has(&format!("rootfs.{k}")))
    }

    fn build_rows(&self) -> Vec<Row> {
        let mut r = vec![
            Row::Head("Image"),
            Row::Key("name"),
            Row::Key("display-name"),
            Row::Key("revision"),
            Row::Key("architecture"),
            Row::Key("series"),
            Row::Key("class"),
            Row::Key("kernel"),
            Row::Head("Gadget"),
            Row::Board,
            Row::Key("gadget.type"),
            Row::Key("gadget.url"),
        ];
        if !matches!(
            self.get("gadget.type").as_deref(),
            Some("directory" | "prebuilt")
        ) {
            r.push(Row::Key("gadget.branch"));
            r.push(Row::Key("gadget.ref"));
        }
        r.push(Row::Key("gadget.target"));
        r.push(Row::Head("Model"));
        r.push(Row::Key("model-assertion"));
        r.push(Row::Head("Root filesystem"));
        r.push(Row::Source);
        match self.source() {
            Some("seed") => {
                r.push(Row::Key("rootfs.seed.urls"));
                r.push(Row::Key("rootfs.seed.names"));
                r.push(Row::Key("rootfs.seed.branch"));
                r.push(Row::Key("rootfs.seed.vcs"));
            }
            Some("tarball") => {
                r.push(Row::Key("rootfs.tarball.url"));
                r.push(Row::Key("rootfs.tarball.sha256sum"));
                r.push(Row::Key("rootfs.tarball.gpg"));
            }
            Some(_) => r.push(Row::Key("rootfs.archive-tasks")),
            None => {}
        }
        r.push(Row::Key("rootfs.mirror"));
        r.push(Row::Key("rootfs.pocket"));
        r.push(Row::Key("rootfs.components"));
        r.push(Row::Key("rootfs.archive"));
        r.push(Row::Key("rootfs.flavor"));
        r.push(Row::Key("rootfs.sources-list-deb822"));
        r.push(Row::Head("Customization"));
        r.push(Row::Key("customization.components"));
        r.push(Row::Key("customization.pocket"));
        r.push(Row::Key("customization.installer.preseeds"));
        r.push(Row::Key("customization.installer.layers"));
        r.push(Row::Key("customization.cloud-init.meta-data"));
        r.push(Row::Key("customization.cloud-init.user-data"));
        r.push(Row::Key("customization.cloud-init.network-config"));
        // an entry, and under it its keys while it is unfolded
        let entry = |r: &mut Vec<Row>, row: Row| {
            let at = Self::entry_at(&row).unwrap_or_default();
            r.push(row);
            if self.fold.is_open(&at) {
                r.extend(entry_fields(&at).into_iter().map(Row::Field));
            }
        };
        r.push(Row::ListHead("Snaps"));
        (0..self.len(SNAPS)).for_each(|i| entry(&mut r, Row::Snap(i)));
        r.push(Row::ListHead("Packages"));
        r.extend((0..self.len(PACKAGES)).map(Row::Package));
        r.push(Row::ListHead("PPAs"));
        (0..self.len(PPAS)).for_each(|i| entry(&mut r, Row::Ppa(i)));
        for list in LISTS {
            r.push(Row::List(list));
            (0..self.len(list)).for_each(|i| entry(&mut r, Row::Entry(format!("{list}.{i}"))));
        }
        r.push(Row::ListHead("Artifacts"));
        for at in self.artifact_paths() {
            entry(&mut r, Row::Artifact(at));
        }
        // what the schema doesn't have: the check says where
        let parts: Vec<Row> = self
            .problems
            .iter()
            .filter(|p| p.msg.contains(UNKNOWN))
            .map(|p| Row::Part(p.at.clone()))
            .collect();
        if !parts.is_empty() {
            r.push(Row::Head("Edited with e"));
            r.extend(parts);
        }
        r
    }

    /// The entry a row stands for.
    fn entry_at(row: &Row) -> Option<String> {
        Some(match row {
            Row::Snap(i) => format!("{SNAPS}.{i}"),
            Row::Package(i) => format!("{PACKAGES}.{i}"),
            Row::Ppa(i) => format!("{PPAS}.{i}"),
            Row::Artifact(at) | Row::Entry(at) => at.clone(),
            _ => return None,
        })
    }

    /// The path a row's problems are reported at.
    fn row_path(row: &Row) -> Option<String> {
        Some(match row {
            Row::Key(p) | Row::List(p) => (*p).to_string(),
            Row::Entry(p) | Row::Field(p) | Row::Part(p) => p.clone(),
            Row::Board => "gadget".into(),
            Row::Source => "rootfs".into(),
            Row::ListHead("Artifacts") => "artifacts".into(),
            Row::Snap(i) => format!("{SNAPS}.{i}"),
            Row::Package(i) => format!("{PACKAGES}.{i}"),
            Row::Ppa(i) => format!("{PPAS}.{i}"),
            Row::Artifact(at) => at.clone(),
            Row::Head(_) | Row::ListHead(_) => return None,
        })
    }

    /// The row a problem at `at` is shown on: its own, else the nearest
    /// row above it in the tree, else the first row below it, else the
    /// sheet's first.
    fn row_of(&self, at: &str) -> usize {
        let paths: Vec<Option<String>> = self.rows.iter().map(Self::row_path).collect();
        if let Some(i) = paths.iter().position(|p| p.as_deref() == Some(at)) {
            return i;
        }
        let above = paths
            .iter()
            .enumerate()
            .filter_map(|(i, p)| p.as_ref().map(|p| (i, p)))
            .filter(|(_, p)| at.starts_with(&format!("{p}.")))
            .max_by_key(|(_, p)| p.len())
            .map(|(i, _)| i);
        above
            .or_else(|| {
                paths
                    .iter()
                    .position(|p| p.as_ref().is_some_and(|p| p.starts_with(&format!("{at}."))))
            })
            .unwrap_or(0)
    }

    fn all(&self) -> impl Iterator<Item = &Problem> {
        self.problems.iter().chain(
            self.store
                .iter()
                .map(|(p, _)| p)
                .filter(|p| !self.problems.contains(p)),
        )
    }

    fn row_problems(&self, i: usize) -> Vec<&Problem> {
        self.all().filter(|p| self.row_of(&p.at) == i).collect()
    }

    fn errors(&self) -> usize {
        self.problems.iter().filter(|p| p.error).count()
    }

    fn snapshot(&self, at: &str) -> String {
        format!("{:?}", def::at(&self.doc, at))
    }

    /// After any change: what follows, the rows, the check.
    fn refresh(&mut self) {
        self.follow();
        self.problems = def::problems(&self.doc);
        self.rows = self.build_rows();
        let doc = &self.doc;
        self.store
            .retain(|(p, was)| format!("{:?}", def::at(doc, &p.at)) == *was);
        let n = self.rows.len();
        let cur = self.state.selected().unwrap_or(0);
        self.state.select(Some(cur.min(n.saturating_sub(1))));
    }

    fn changed(&self) -> bool {
        def::emit(&self.doc).unwrap_or_default() != self.orig
    }

    fn selected_row(&self) -> Option<&Row> {
        self.state.selected().and_then(|i| self.rows.get(i))
    }

    fn select(&mut self, row: &Row) {
        if let Some(i) = self.rows.iter().position(|r| r == row) {
            self.state.select(Some(i));
        }
    }

    fn move_by(&mut self, delta: isize) {
        let n = self.rows.len() as isize;
        if n == 0 {
            return;
        }
        let cur = self.state.selected().unwrap_or(0) as isize;
        self.state
            .select(Some(cur.saturating_add(delta).clamp(0, n - 1) as usize));
    }

    fn say(&mut self, m: impl Into<String>, warning: bool) {
        self.message = Some((m.into(), warning));
    }

    fn disk_artifact(&self) -> bool {
        def::DISK_ARTIFACTS
            .iter()
            .any(|k| self.has(&format!("artifacts.{k}")))
    }

    fn required(&self, path: &str) -> bool {
        match path {
            "name" | "display-name" | "architecture" | "series" | "class" => true,
            "gadget.url" | "gadget.type" => self.has("gadget") || self.disk_artifact(),
            "rootfs.tarball.url"
            | "rootfs.seed.urls"
            | "rootfs.seed.names"
            | "rootfs.archive-tasks" => true,
            // an entry's keys, as the schema has them
            p => {
                (schema::pattern(p).contains("[]") || p.starts_with("artifacts."))
                    && schema_key(p).is_some_and(|k| k.required)
            }
        }
    }

    /// A row's value as the row shows it: never a secret, and of a
    /// document only how long it is.
    fn shown(&self, path: &str) -> Option<String> {
        if secret(path) {
            return self.has(path).then(|| "(set)".to_string());
        }
        match kind(path) {
            Kind::Words => Some(self.words(path).join(" ")).filter(|s| !s.is_empty()),
            Kind::Doc => self.get(path).map(|t| plural(t.lines().count(), "line")),
            _ => self.get(path),
        }
    }

    /// The mark before an entry: whether its keys are shown.
    fn fold_mark(&self, at: &str) -> Span<'static> {
        Span::styled(
            if !foldable(at) {
                "  "
            } else if self.fold.is_open(at) {
                "▾ "
            } else {
                "▸ "
            },
            self.t.dim(),
        )
    }

    /// The row of the entry at `at`.
    fn entry_row(&self, at: &str) -> Option<Row> {
        self.rows
            .iter()
            .find(|r| Self::entry_at(r).as_deref() == Some(at))
            .cloned()
    }

    /// Show or hide the keys of the entry at `at`, and stay on its row.
    fn unfold(&mut self, at: &str, open: bool) {
        if !foldable(at) {
            return;
        }
        if open {
            self.fold.open(at);
        } else {
            self.fold.close(at);
        }
        self.rows = self.build_rows();
        if let Some(r) = self.entry_row(at) {
            self.select(&r);
        }
    }

    /// `→` and `←`: the highlighted entry's keys, or the entry a key is of.
    fn fold_here(&mut self, open: bool) {
        let at = match self.selected_row() {
            Some(Row::Field(p)) if !open => above(p).to_string(),
            Some(r) => match Self::entry_at(r) {
                Some(at) => at,
                None => return,
            },
            None => return,
        };
        self.unfold(&at, open);
    }

    // ---- drawing ----------------------------------------------------------------

    fn mark(&self, i: usize) -> Span<'static> {
        let ps = self.row_problems(i);
        if ps.iter().any(|p| p.error) {
            Span::styled("✗ ", self.t.error())
        } else if !ps.is_empty() {
            Span::styled("! ", self.t.warning())
        } else {
            Span::raw("  ")
        }
    }

    fn labelled(&self, label: &str, star: bool, ro: bool) -> Vec<Span<'static>> {
        let t = self.t;
        let mut s = vec![Span::styled(
            label.to_string(),
            if ro { t.dim() } else { t.accent() },
        )];
        if star {
            s.push(Span::styled(" *", t.dim()));
        }
        let used = label.chars().count() + if star { 2 } else { 0 };
        s.push(Span::raw(" ".repeat(LABEL.saturating_sub(used) + 1)));
        s
    }

    fn value_spans(
        &self,
        v: Option<String>,
        note: Option<String>,
        room: usize,
        req: bool,
    ) -> Vec<Span<'static>> {
        let t = self.t;
        let mut s = Vec::new();
        match v {
            Some(v) => {
                let room = room
                    .saturating_sub(note.as_ref().map_or(0, |n| n.chars().count() + 2))
                    .max(8);
                let mut cut: String = v.chars().take(room).collect();
                if v.chars().count() > room {
                    cut.pop();
                    cut.push('…');
                }
                let follows = note.is_some();
                s.push(Span::styled(
                    cut,
                    if follows { t.dim() } else { Style::new() },
                ));
                if let Some(n) = note {
                    s.push(Span::styled(format!("  {n}"), t.dim()));
                }
            }
            None => s.push(Span::styled(
                if req { "(required)" } else { widgets::UNSET },
                t.dim(),
            )),
        }
        s
    }

    fn row_line(&self, i: usize, width: usize) -> Line<'static> {
        let t = self.t;
        let room = width.saturating_sub(LABEL + 5);
        let mut spans = vec![self.mark(i)];
        let editing = |path: &str| -> Option<Vec<Span<'static>>> {
            match &self.mode {
                Mode::Edit(p, input) if p == path && secret(path) => Some(masked(input, t)),
                Mode::Edit(p, input) if p == path => Some(input.spans(t)),
                _ => None,
            }
        };
        match &self.rows[i] {
            Row::Head(title) => {
                spans.extend(widgets::section(title, "", width.saturating_sub(3), t))
            }
            Row::ListHead(title) => {
                let (n, cols) = match *title {
                    "Snaps" => (self.len(SNAPS), "name / channel"),
                    "Packages" => (self.len(PACKAGES), "name"),
                    "PPAs" => (self.len(PPAS), "name"),
                    _ => (self.artifact_paths().len(), "kind / file name"),
                };
                spans.extend(widgets::section(
                    &format!("{title} ({n})"),
                    cols,
                    width.saturating_sub(3),
                    t,
                ));
            }
            Row::List(path) => {
                let cols: Vec<&str> = schema::entry_keys(path)
                    .iter()
                    .take(2)
                    .map(|k| leaf(k.path))
                    .collect();
                spans.extend(widgets::section(
                    &format!("{} ({})", list_title(path), self.len(path)),
                    &cols.join(" / "),
                    width.saturating_sub(3),
                    t,
                ));
            }
            Row::Entry(at) => {
                let fields = entry_fields(at);
                spans.push(self.fold_mark(at));
                let first = fields.first().cloned().unwrap_or_default();
                match (editing(&first), fields.get(1)) {
                    (Some(e), None) => spans.extend(e),
                    (_, None) => {
                        spans.extend(self.value_spans(self.shown(&first), None, room, true))
                    }
                    (_, Some(second)) => {
                        match self.shown(&first) {
                            Some(v) => spans.push(Span::styled(format!("{v:<20} "), t.accent())),
                            None => {
                                spans.push(Span::styled(format!("{:<20} ", "(required)"), t.dim()))
                            }
                        }
                        // the second key too, unless it is never drawn
                        if let Some(v) = self.shown(second).filter(|_| !secret(second)) {
                            spans.push(Span::raw(v));
                        }
                    }
                }
            }
            Row::Field(path) => {
                let req = self.required(path);
                spans.push(Span::raw("    "));
                spans.extend(self.labelled(leaf(path), !req, false));
                match editing(path) {
                    Some(e) => spans.extend(e),
                    None => spans.extend(self.value_spans(
                        self.shown(path),
                        self.follows(path),
                        room.saturating_sub(4),
                        req,
                    )),
                }
            }
            Row::Key(path) => {
                let req = self.required(path);
                spans.extend(self.labelled(key_info(path).0, !req, false));
                match editing(path) {
                    Some(e) => spans.extend(e),
                    None => spans.extend(self.value_spans(
                        self.shown(path),
                        self.follows(path),
                        room,
                        req,
                    )),
                }
            }
            Row::Board => {
                spans.extend(self.labelled("board", true, false));
                match &self.board {
                    Some(b) => spans.extend(self.value_spans(
                        Some(b.clone()),
                        Some("a proposal".into()),
                        room,
                        false,
                    )),
                    None if self.has("gadget") => {
                        spans.push(Span::styled("(none: the gadget is your own)", t.dim()));
                    }
                    None => spans.push(Span::styled("(none)", t.dim())),
                }
            }
            Row::Source => {
                spans.extend(self.labelled("source", false, false));
                spans.extend(self.value_spans(self.source().map(str::to_string), None, room, true));
            }
            Row::Snap(n) => {
                let name = self.get(&format!("{SNAPS}.{n}.name")).unwrap_or_default();
                spans.push(self.fold_mark(&format!("{SNAPS}.{n}")));
                spans.push(Span::styled(format!("{name:<20} "), t.accent()));
                match self.get(&format!("{SNAPS}.{n}.channel")) {
                    Some(c) => spans.push(Span::raw(c)),
                    None => spans.push(Span::styled("(the default channel)", t.dim())),
                }
            }
            Row::Package(n) => {
                let path = format!("{PACKAGES}.{n}.name");
                spans.push(Span::raw("  "));
                match editing(&path) {
                    Some(e) => spans.extend(e),
                    None => spans.push(Span::styled(
                        self.get(&path).unwrap_or_default(),
                        t.accent(),
                    )),
                }
            }
            Row::Ppa(n) => {
                let name = self.get(&format!("{PPAS}.{n}.name")).unwrap_or_default();
                spans.push(self.fold_mark(&format!("{PPAS}.{n}")));
                spans.push(Span::styled(format!("{name:<30} "), t.accent()));
                // never the value: only that there is one
                if self.has(&format!("{PPAS}.{n}.auth")) {
                    spans.push(Span::styled("auth (set)", t.dim()));
                }
            }
            Row::Artifact(at) => {
                let path = format!("{at}.name");
                let kind = at.split('.').nth(1).unwrap_or_default();
                spans.push(self.fold_mark(at));
                spans.push(Span::styled(format!("{kind:<14} "), t.accent()));
                // an artifact with other keys is edited in its own rows
                match editing(&path).filter(|_| !foldable(at)) {
                    Some(e) => spans.extend(e),
                    None => spans.extend(self.value_spans(
                        self.get(&path),
                        self.follows(&path),
                        room,
                        true,
                    )),
                }
            }
            Row::Part(path) => {
                spans.push(Span::styled(format!("{path:<30} "), t.dim()));
                spans.push(Span::styled(
                    match self.part_entries(path) {
                        1 => "1 entry".to_string(),
                        n => format!("{n} entries"),
                    },
                    t.dim(),
                ));
            }
        }
        Line::from(spans)
    }

    /// How many entries a part holds: a list's, or a mapping's lists' and
    /// plain values'.
    fn part_entries(&self, path: &str) -> usize {
        match def::at(&self.doc, path) {
            Some(Yaml::Array(a)) => a.len(),
            Some(Yaml::Hash(h)) => h
                .values()
                .map(|v| match v {
                    Yaml::Array(a) => a.len(),
                    _ => 1,
                })
                .sum(),
            Some(_) => 1,
            None => 0,
        }
    }

    fn detail(&self, width: usize) -> (String, Text<'static>) {
        let t = self.t;
        let Some(i) = self.state.selected() else {
            return (String::new(), Text::default());
        };
        let Some(row) = self.rows.get(i) else {
            return (String::new(), Text::default());
        };
        let room = width.saturating_sub(LABEL + 5);
        let dim = |s: &str| Line::styled(s.to_string(), t.dim());
        // the value in full, then the problems, then what else to know
        let mut lines: Vec<Line> = Vec::new();
        let mut hints: Vec<Line> = Vec::new();
        let title = match row {
            Row::Head(h) | Row::ListHead(h) => {
                if matches!(row, Row::ListHead(_)) {
                    hints.push(dim("a adds an entry, d removes the highlighted one."));
                }
                h.to_lowercase()
            }
            Row::Key(path) => {
                if let Some(v) = self.shown(path) {
                    if kind(path) == Kind::Words {
                        for w in self.words(path) {
                            lines.push(Line::from(format!("• {w}")));
                        }
                        hints.push(dim("Words separated by spaces."));
                    } else if v.chars().count() + 2 > room {
                        lines.push(Line::from(v));
                    }
                }
                if kind(path) == Kind::Doc {
                    hints.push(dim("Enter opens it in your editor, on its own."));
                }
                if let Some(f) = self.follows(path) {
                    hints.push(dim(&follow_hint(&f)));
                } else if self.set.contains(*path) && Self::follower(path) {
                    hints.push(dim("Set here: d makes it follow again."));
                }
                (*path).to_string()
            }
            Row::List(path) => {
                hints.push(dim("a adds an entry, d removes the highlighted one."));
                list_title(path)
            }
            Row::Entry(at) => {
                if foldable(at) {
                    hints.push(dim("Enter shows its keys, or folds them away."));
                }
                at.clone()
            }
            Row::Field(path) => {
                if secret(path) {
                    hints.push(dim(
                        "Enter types a new one (it isn't shown as you type); d removes it. The file is written for you only.",
                    ));
                } else if let Some(v) = self.shown(path) {
                    if v.chars().count() + 6 > room {
                        lines.push(Line::from(v));
                    }
                }
                if let Some(f) = self.follows(path) {
                    hints.push(dim(&follow_hint(&f)));
                }
                path.clone()
            }
            Row::Board => {
                hints.push(dim(
                    "A board gives a gadget and a kernel. They are a proposal: check them against the board's own documentation.",
                ));
                "board".into()
            }
            Row::Source => {
                hints.push(dim(
                    "Where the root filesystem comes from: Ubuntu's seeds, a tarball, or archive tasks. It takes one.",
                ));
                "rootfs".into()
            }
            Row::Snap(n) => {
                let base = format!("{SNAPS}.{n}");
                for k in ["store", "revision"] {
                    if let Some(v) = self.get(&format!("{base}.{k}")) {
                        lines.push(Line::from(format!("{k}: {v}")));
                    }
                }
                hints.push(dim(
                    "Enter shows its keys (channel, store, revision), or folds them away.",
                ));
                format!(
                    "snap {}",
                    self.get(&format!("{base}.name")).unwrap_or_default()
                )
            }
            Row::Package(n) => format!(
                "package {}",
                self.get(&format!("{PACKAGES}.{n}.name"))
                    .unwrap_or_default()
            ),
            Row::Ppa(n) => {
                let base = format!("{PPAS}.{n}");
                if let Some(v) = self.get(&format!("{base}.fingerprint")) {
                    lines.push(Line::from(format!("fingerprint: {v}")));
                }
                if self.has(&format!("{base}.auth")) {
                    hints.push(dim(
                        "auth: (set) — its credentials are never shown; the file is written for you only.",
                    ));
                }
                hints.push(dim("Enter shows its keys, or folds them away."));
                format!(
                    "PPA {}",
                    self.get(&format!("{base}.name")).unwrap_or_default()
                )
            }
            Row::Artifact(at) => {
                let path = format!("{at}.name");
                if let Some(f) = self.follows(&path) {
                    hints.push(dim(&follow_hint(&f)));
                }
                if foldable(at) {
                    hints.push(dim("Enter shows its keys, or folds them away."));
                }
                at.clone()
            }
            Row::Part(path) => {
                // the keys and how many entries each holds: never a value
                if let Some(Yaml::Hash(h)) = def::at(&self.doc, path) {
                    for (k, v) in h {
                        let n = match v {
                            Yaml::Array(a) => a.len(),
                            _ => 1,
                        };
                        lines.push(Line::from(format!("• {}: {n}", k.as_str().unwrap_or("?"))));
                    }
                }
                hints.push(dim(
                    "Not a key idiot knows: the sheet carries it as it is, and e edits it.",
                ));
                path.clone()
            }
        };
        let about = match row {
            Row::Key(path) | Row::List(path) => describe(path),
            Row::Field(path) => describe(path),
            Row::Entry(at) => describe(above(at)),
            Row::Snap(_) => "A snap installed in the image, from the channel shown.",
            Row::Package(_) => "A package installed on top of the root filesystem's own.",
            Row::Ppa(_) => "A PPA the image's packages may come from.",
            Row::Artifact(_) => "A file the build writes, and its name.",
            _ => "",
        };
        let mut ps = self.row_problems(i);
        ps.sort_by_key(|p| !p.error);
        lines.extend(ps.into_iter().map(|p| {
            let (mark, style) = if p.error {
                ("✗ ", t.error())
            } else {
                ("! ", t.warning())
            };
            Line::from(vec![
                Span::styled(mark, style),
                Span::styled(format!("{} ", p.at), t.bold()),
                Span::raw(p.msg.clone()),
            ])
        }));
        if !about.is_empty() {
            if !lines.is_empty() {
                lines.push(Line::raw(""));
            }
            lines.push(Line::raw(about));
        }
        lines.extend(hints);
        (title, Text::from(lines))
    }

    /// Whether `path` is a value that can follow another.
    fn follower(path: &str) -> bool {
        matches!(
            path,
            "display-name"
                | "rootfs.seed.branch"
                | "rootfs.mirror"
                | "kernel"
                | "gadget.url"
                | "gadget.type"
                | "gadget.branch"
        ) || (path.starts_with("artifacts.") && path.ends_with(".name"))
    }

    fn status(&self) -> Vec<Span<'static>> {
        let t = self.t;
        let e = self.all().filter(|p| p.error).count();
        let w = self.all().filter(|p| !p.error).count();
        let mut s = Vec::new();
        if e > 0 {
            s.push(Span::styled(format!("✗ {}", plural(e, "error")), t.error()));
        }
        if w > 0 {
            if !s.is_empty() {
                s.push(Span::styled(" · ", t.dim()));
            }
            s.push(Span::styled(
                format!("! {}", plural(w, "warning")),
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

    // ---- editing ----------------------------------------------------------------

    fn choices(words: &[&str]) -> Vec<(String, String)> {
        words
            .iter()
            .map(|w| ((*w).to_string(), (*w).to_string()))
            .collect()
    }

    fn open_menu(&mut self, mut m: Menu, current: Option<String>) {
        if let Some(c) = current {
            m.select(&c);
        }
        self.mode = Mode::Menu(Box::new(m));
    }

    fn open_row(&mut self) {
        let Some(row) = self.selected_row().cloned() else {
            return;
        };
        match row {
            Row::Head(_) => {}
            Row::ListHead(_) => self.add(),
            Row::List(_) => self.add(),
            Row::Key(path) => self.open_value(path),
            Row::Field(path) => self.open_value(&path),
            Row::Board => {
                let arch = self.get("architecture").unwrap_or_default();
                let c: Vec<(String, String)> = self
                    .boards_for(&arch)
                    .iter()
                    .map(|b| {
                        (
                            b.name.clone(),
                            format!("{:<10} {}  {}", b.name, b.kernel, b.url),
                        )
                    })
                    .collect();
                if c.is_empty() {
                    self.say(
                        format!("no board for {arch}: give the gadget's url and type yourself"),
                        true,
                    );
                    return;
                }
                let m = Menu::new(&format!("boards for {arch}"), Purpose::Board, c);
                self.open_menu(m, self.board.clone());
            }
            Row::Source => self.open_menu(
                Menu::new(
                    "root filesystem source",
                    Purpose::Source,
                    vec![
                        (
                            "seed".into(),
                            "seed           Ubuntu's seeds (germinate)".into(),
                        ),
                        (
                            "tarball".into(),
                            "tarball        a root filesystem tarball".into(),
                        ),
                        (
                            "archive-tasks".into(),
                            "archive-tasks  tasks from the archive".into(),
                        ),
                    ],
                ),
                self.source().map(str::to_string),
            ),
            Row::Snap(_) | Row::Package(_) | Row::Ppa(_) | Row::Artifact(_) | Row::Entry(_) => {
                // several keys: its rows; one: that key
                let at = Self::entry_at(&row).unwrap_or_default();
                if foldable(&at) {
                    let open = !self.fold.is_open(&at);
                    self.unfold(&at, open);
                } else if let Some(path) = entry_fields(&at).first() {
                    self.open_value(path);
                }
            }
            Row::Part(p) => self.say(
                format!("{p} isn't a key idiot knows: it is carried as it is, and e edits it"),
                false,
            ),
        }
    }

    /// Enter on a value: a menu for a key with fixed values or a boolean,
    /// the editor for a document, else the value edited in its row.
    fn open_value(&mut self, path: &str) {
        let key = schema_key(path);
        let channel = path
            .strip_prefix(SNAPS)
            .and_then(|r| r.strip_suffix(".channel"))
            .and_then(|r| r.trim_start_matches('.').parse::<usize>().ok());
        if path == "series" {
            let c = self.series.iter().map(|s| (s.clone(), s.clone())).collect();
            let mut m = Menu::new("series", Purpose::Pick(path.into()), c);
            m.typed = true;
            self.open_menu(m, self.get(path));
        } else if let Some(n) = channel {
            self.pick_channel(n);
        } else if let Some(k) = key.filter(|k| !k.values.is_empty() || k.ty == Ty::Bool) {
            let values: &[&str] = if k.ty == Ty::Bool {
                &["true", "false"]
            } else {
                k.values
            };
            let m = Menu::new(
                label(path),
                Purpose::Pick(path.into()),
                Self::choices(values),
            );
            self.open_menu(m, self.get(path));
        } else if kind(path) == Kind::Doc {
            self.doc_edit = Some(path.into());
        } else if secret(path) {
            // never the value it has: a new one, typed unseen
            self.mode = Mode::Edit(path.into(), Input::new(""));
        } else if kind(path) == Kind::Words {
            self.mode = Mode::Edit(path.into(), Input::new(&self.words(path).join(" ")));
        } else {
            self.mode = Mode::Edit(path.into(), Input::new(&self.get(path).unwrap_or_default()));
        }
    }

    /// The list the highlighted row is in: Snaps, Packages, PPAs or
    /// Artifacts, or a path of `LISTS`.
    fn list_here(&self) -> Option<&'static str> {
        let row = self.selected_row()?;
        let at = match row {
            Row::ListHead(h) => return Some(h),
            Row::List(l) => return Some(l),
            Row::Field(p) => above(p).to_string(),
            r => Self::entry_at(r)?,
        };
        if at.starts_with("artifacts.") {
            return Some("Artifacts");
        }
        match above(&at) {
            SNAPS => Some("Snaps"),
            PACKAGES => Some("Packages"),
            PPAS => Some("PPAs"),
            _ => listed(&at),
        }
    }

    fn add(&mut self) {
        match self.list_here() {
            Some("Snaps") => {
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
            Some("Packages") => {
                let path = format!("{PACKAGES}.{}.name", self.len(PACKAGES));
                self.mode = Mode::Ask("add a package".into(), path, Input::new(""));
            }
            Some("PPAs") => {
                let path = format!("{PPAS}.{}.name", self.len(PPAS));
                self.mode = Mode::Ask("add a PPA (owner/name)".into(), path, Input::new(""));
            }
            Some("Artifacts") => {
                let m = Menu::new(
                    "add an artifact",
                    Purpose::AddArtifact,
                    Self::choices(def::ARTIFACT_KEYS),
                );
                self.mode = Mode::Menu(Box::new(m));
            }
            Some(list) => {
                // an entry starts with the first key it can't be without
                let keys = schema::entry_keys(list);
                let Some(first) = keys.iter().find(|k| k.required).or(keys.first()) else {
                    return;
                };
                let key = leaf(first.path);
                let path = format!("{list}.{}.{key}", self.len(list));
                self.mode = Mode::Ask(
                    format!("add to {}: its {key}", list_title(list)),
                    path,
                    Input::new(""),
                );
            }
            None => self.say("a adds to a list: move to one (Snaps, fstab, …)", false),
        }
    }

    fn pick_channel(&mut self, n: usize) {
        let name = self.get(&format!("{SNAPS}.{n}.name")).unwrap_or_default();
        let arch = self.get("architecture").unwrap_or_default();
        let key = format!("channels/{arch}/{name}");
        let mut m = Menu::new(
            &format!("{name}: channels with an {arch} revision"),
            Purpose::Channel(n),
            Vec::new(),
        );
        m.typed = true;
        match self.cache.get(&key).cloned() {
            Some(l) => self.channel_choices(&mut m, &l),
            None => self.start_load(&mut m, &key, &["--arch", &arch, &name]),
        }
        self.mode = Mode::Menu(Box::new(m));
    }

    fn channel_choices(&self, m: &mut Menu, lines: &[String]) {
        let Purpose::Channel(n) = m.purpose else {
            return;
        };
        m.choices = lines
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
        m.rebuild();
        if let Some(c) = self.get(&format!("{SNAPS}.{n}.channel")) {
            m.select(&c);
        }
    }

    fn start_load(&self, m: &mut Menu, what: &str, extra: &[&str]) {
        let cmd = if what == "snaps" {
            &self.snaps_cmd
        } else {
            &self.channels_cmd
        };
        let Some(cmd) = cmd else {
            m.note = Some("no list to offer: type one".into());
            return;
        };
        match Load::start(cmd, extra) {
            Ok(l) => m.load = Some(l),
            Err(e) => m.note = Some(e),
        }
        m.title = format!("{}\t{what}", m.title);
    }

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
                let Mode::Menu(mut m) = std::mem::replace(&mut self.mode, Mode::Browse) else {
                    return;
                };
                if what == "snaps" {
                    let names: Vec<String> = lines
                        .iter()
                        .filter_map(|l| l.split('\t').next())
                        .map(str::to_string)
                        .collect();
                    m.choices = names.iter().map(|n| (n.clone(), n.clone())).collect();
                    m.rebuild();
                    self.cache.insert(what, names);
                } else {
                    self.channel_choices(&mut m, &lines);
                    self.cache.insert(what, lines);
                }
                if m.choices.is_empty() {
                    m.note = Some("none: type one".into());
                }
                self.mode = Mode::Menu(m);
            }
            Err(e) => m.note = Some(e),
        }
    }

    fn choose(&mut self, m: Menu) {
        let Some(key) = m.list.selected().map(|i| i.key.clone()) else {
            return;
        };
        match m.purpose {
            Purpose::Pick(path) => {
                let path = path.as_str();
                self.put(path, &key);
                if Self::follower(path) {
                    self.set.insert(path.into());
                }
                if path == "gadget.type" && key != "git" {
                    // a directory isn't the board's gadget any more
                    for k in BOARD_KEYS {
                        self.set.insert((*k).into());
                    }
                    self.remove("gadget.branch");
                    self.remove("gadget.ref");
                }
            }
            Purpose::Board => {
                self.board = Some(key);
                self.auto_board = true;
                self.apply_board();
                let kept: Vec<&str> = ["gadget.url", "gadget.type", "gadget.branch", "kernel"]
                    .into_iter()
                    .filter(|k| self.set.contains(*k))
                    .collect();
                if !kept.is_empty() {
                    self.say(
                        format!(
                            "{} set by you: kept (d on a row takes the board's)",
                            kept.join(", ")
                        ),
                        false,
                    );
                }
            }
            Purpose::Source => {
                if self.source() == Some(key.as_str()) {
                    return;
                }
                for k in def::ROOTFS_SOURCES {
                    self.remove(&format!("rootfs.{k}"));
                }
                match key.as_str() {
                    "seed" => {
                        self.put("rootfs.seed.urls.0", SEEDS);
                        self.put_words("rootfs.seed.names", SEED_NAMES);
                        self.set.remove("rootfs.seed.branch");
                    }
                    "tarball" => {
                        self.mode = Mode::Ask(
                            "the tarball's url (https://… or file://…)".into(),
                            "rootfs.tarball.url".into(),
                            Input::new(""),
                        );
                    }
                    _ => {
                        self.mode = Mode::Ask(
                            "the tasks, separated by spaces".into(),
                            "rootfs.archive-tasks".into(),
                            Input::new(""),
                        );
                    }
                }
            }
            Purpose::AddArtifact => {
                let list = def::DISK_ARTIFACTS.contains(&key.as_str());
                let at = if list {
                    format!("artifacts.{key}.{}", self.len(&format!("artifacts.{key}")))
                } else {
                    format!("artifacts.{key}")
                };
                if !list && self.has(&at) {
                    self.say(format!("a definition names one {key}"), true);
                    return;
                }
                let taken: Vec<String> = self
                    .artifact_paths()
                    .iter()
                    .filter_map(|a| self.get(&format!("{a}.name")))
                    .collect();
                let name = self.get("name").unwrap_or_default();
                let mut suffix = format!(".{key}");
                let mut n = 2;
                while taken.contains(&format!("{name}{suffix}")) {
                    suffix = format!("-{n}.{key}");
                    n += 1;
                }
                let path = format!("{at}.name");
                if self.put(&path, &format!("{name}{suffix}")) {
                    self.suffix.insert(path, suffix);
                    self.rows = self.build_rows();
                    self.select(&Row::Artifact(at));
                }
            }
            Purpose::AddSnap => {
                let names: Vec<String> = (0..self.len(SNAPS))
                    .filter_map(|i| self.get(&format!("{SNAPS}.{i}.name")))
                    .collect();
                if names.contains(&key) {
                    self.say(format!("{key} is already listed"), true);
                    return;
                }
                let n = self.len(SNAPS);
                if self.put(&format!("{SNAPS}.{n}.name"), &key) {
                    self.rows = self.build_rows();
                    self.select(&Row::Snap(n));
                }
            }
            Purpose::Channel(n) => {
                self.put(&format!("{SNAPS}.{n}.channel"), &key);
            }
        }
    }

    /// A value typed into a row (or asked for a new entry).
    fn commit(&mut self, path: &str, v: &str) {
        let v = v.trim();
        if v.contains('\t') {
            self.say("a value can't hold a tab", true);
            return;
        }
        if secret(path) && v.is_empty() {
            // nothing typed: the one it has stays
            return;
        }
        if kind(path) == Kind::Words {
            let words: Vec<&str> = v.split_whitespace().collect();
            self.put_words(path, &words);
            return;
        }
        let was = self.get(path).unwrap_or_default();
        if v == was {
            return;
        }
        if v.is_empty() {
            self.clear(path);
        } else {
            self.put(path, v);
        }
        if Self::follower(path) {
            self.set.insert(path.into());
            self.suffix.remove(path);
        }
    }

    /// Remove the value at `path`. An entry is gone with its last value:
    /// the entries after it move up, and so does what is unfolded.
    fn clear(&mut self, path: &str) {
        let entry = above(path).to_string();
        let before = self.len(above(&entry));
        self.remove(path);
        if self.len(above(&entry)) < before {
            self.fold.removed(&entry);
        }
    }

    /// Remove the entry at `at`.
    fn remove_entry(&mut self, at: &str) {
        self.remove(at);
        self.fold.removed(at);
    }

    /// `d`: remove the entry or the value; a value that was set and can
    /// follow another follows it again.
    fn delete(&mut self) {
        let Some(row) = self.selected_row().cloned() else {
            return;
        };
        match row {
            Row::Key(path) if Self::follower(path) && self.set.contains(path) => {
                self.set.remove(path);
                // nothing to follow: it goes
                if matches!(
                    path,
                    "kernel" | "gadget.url" | "gadget.type" | "gadget.branch"
                ) && self.board.is_none()
                {
                    self.remove(path);
                }
                self.say(format!("{} follows again", key_info(path).0), false);
            }
            Row::Key(path) => {
                if self.shown(path).is_none() {
                    return;
                }
                if self.follows(path).is_some() {
                    self.say("it follows another value: Enter sets it", false);
                    return;
                }
                if self.required(path) {
                    self.say(
                        format!("{} is required: Enter changes it", key_info(path).0),
                        true,
                    );
                    return;
                }
                self.remove(path);
            }
            Row::Snap(_) | Row::Package(_) | Row::Ppa(_) | Row::Entry(_) => {
                let at = Self::entry_at(&row).unwrap_or_default();
                self.remove_entry(&at);
            }
            Row::Field(path) => {
                if Self::follower(&path)
                    && self.set.contains(&path)
                    && !self.suffix.contains_key(&path)
                {
                    // an artifact's name of your own: back to the definition's
                    let kind = path.split('.').nth(1).unwrap_or_default().to_string();
                    self.set.remove(&path);
                    self.suffix.insert(path, format!(".{kind}"));
                    self.say("the name follows the definition's again", false);
                } else if self.follows(&path).is_some() {
                    self.say("it follows another value: Enter sets it", false);
                } else if self.has(&path) {
                    self.clear(&path);
                }
            }
            Row::Artifact(at) => {
                let path = format!("{at}.name");
                if self.set.contains(&path) && !self.suffix.contains_key(&path) {
                    // a name of your own: back to the definition's
                    let kind = at.split('.').nth(1).unwrap_or_default().to_string();
                    self.set.remove(&path);
                    self.suffix.insert(path, format!(".{kind}"));
                    self.say(
                        "the name follows the definition's again (d removes it)",
                        false,
                    );
                } else {
                    // lists renumber: what followed is settled again
                    self.remove_entry(&at);
                    self.settle_artifacts();
                }
            }
            Row::Board => {
                for k in ["gadget.url", "gadget.type", "gadget.branch", "kernel"] {
                    self.set.remove(k);
                }
                self.auto_board = true;
                self.say("the gadget and kernel follow the board again", false);
            }
            Row::Source => self.say("a root filesystem takes one source: Enter picks it", false),
            Row::Part(p) => self.say(format!("{p} is carried as it is: e edits it"), false),
            Row::Head(_) | Row::ListHead(_) | Row::List(_) => {}
        }
    }

    /// After an artifact left: the paths of a list moved up by one, so
    /// what follows the name is read again from the names themselves.
    fn settle_artifacts(&mut self) {
        let name = self.get("name").unwrap_or_default();
        let paths: Vec<String> = self
            .artifact_paths()
            .into_iter()
            .map(|a| format!("{a}.name"))
            .collect();
        let was_set: Vec<String> = self
            .set
            .iter()
            .filter(|p| p.starts_with("artifacts."))
            .cloned()
            .collect();
        for p in was_set {
            self.set.remove(&p);
        }
        self.suffix.clear();
        for path in paths {
            match self.get(&path) {
                Some(v) if v.starts_with(&name) => {
                    self.suffix.insert(path, v[name.len()..].to_string());
                }
                _ => {
                    self.set.insert(path);
                }
            }
        }
    }

    fn write(&mut self) -> Flow {
        let e = self.errors();
        if e > 0 {
            self.say(
                format!(
                    "{} remain{} — fix {} before writing",
                    plural(e, "error"),
                    if e == 1 { "s" } else { "" },
                    if e == 1 { "it" } else { "them" }
                ),
                true,
            );
            return Flow::Continue;
        }
        match def::emit(&self.doc) {
            Ok(y) => {
                self.out = Some(y);
                Flow::Quit(0)
            }
            Err((_, e)) => {
                self.say(e, true);
                Flow::Continue
            }
        }
    }

    /// The result file: each path the user set.
    fn result(&self) -> String {
        self.set.iter().map(|p| format!("set={p}\n")).collect()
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
                    m.note = Some("cancelled: type one".into());
                } else {
                    self.mode = Mode::Browse;
                }
            }
            KeyCode::Up => m.list.move_by(-1),
            KeyCode::Down => m.list.move_by(1),
            KeyCode::PageUp => m.list.move_by(-10),
            KeyCode::PageDown => m.list.move_by(10),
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
                // rows may move: stay on the row (or the one just added)
                let on = self.selected_row().cloned();
                self.refresh();
                if let Some(r) = on {
                    self.select(&r);
                }
            }
            _ => {}
        }
    }

    /// `text` in the user's editor, as a file of theirs alone in the work
    /// directory: what they saved, or None (said) when it didn't work.
    fn edit_file(&mut self, name: &str, text: &str) -> Option<Vec<u8>> {
        let path = self.work.join(name);
        let wrote = {
            use std::io::Write;
            use std::os::unix::fs::OpenOptionsExt;
            let _ = std::fs::remove_file(&path);
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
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
                "the editor exited with an error — the definition is as it was",
                true,
            );
            return None;
        }
        match back {
            Ok(b) => Some(b),
            Err(e) => {
                self.say(format!("can't read it back: {e}"), true);
                None
            }
        }
    }

    /// The document at `path` in the editor, alone: what is saved becomes
    /// the value, and nothing saved removes it.
    fn run_doc_editor(&mut self, path: &str) {
        let was = self.get(path).unwrap_or_default();
        let name = format!("sheet-edit-{}.yaml", leaf(path));
        let Some(bytes) = self.edit_file(&name, &was) else {
            return;
        };
        let Ok(text) = String::from_utf8(bytes) else {
            self.say("that isn't text (UTF-8) — the value is as it was", true);
            return;
        };
        if text == was {
            self.say(format!("{}: unchanged", leaf(path)), false);
            return;
        }
        let done = if text.trim().is_empty() {
            self.remove(path)
        } else {
            self.put(path, &text)
        };
        if done {
            self.refresh();
            self.say(format!("back from the editor: {} set", leaf(path)), false);
        }
    }

    fn run_editor(&mut self) {
        let text = match self.bad_edit.take() {
            Some(t) => t,
            None => match def::emit(&self.doc) {
                Ok(y) => y,
                Err((_, e)) => {
                    self.say(e, true);
                    return;
                }
            },
        };
        let Some(bytes) = self.edit_file("sheet-edit.yaml", &text) else {
            return;
        };
        match def::parse(&bytes) {
            Ok(doc) => {
                self.doc = doc;
                // entries may have moved
                self.fold.clear();
                self.settle();
                self.refresh();
                self.say("back from the editor: checked again", false);
            }
            Err((_, e)) => {
                self.bad_edit = Some(String::from_utf8_lossy(&bytes).into_owned());
                self.say(
                    format!(
                        "that isn't a definition ({}) — e opens your text again; any other key drops it",
                        idiot_ui::show_controls(&e)
                    ),
                    true,
                );
            }
        }
    }
}

impl Screen for Sheet {
    fn draw(&mut self, f: &mut Frame) {
        let t = self.t;
        let source = format!("definition {}", self.get("name").unwrap_or_default());
        let message = self
            .message
            .as_ref()
            .map(|(m, w)| Span::styled(m.clone(), if *w { t.warning() } else { t.accent() }));
        let body = Chrome {
            name: "image define",
            source: &source,
            tabs: &[],
            active: 0,
            crumbs: &[],
            keys: match &self.mode {
                Mode::Menu(m) if m.typed => &MENU_TYPED_KEYS,
                Mode::Menu(_) => &MENU_KEYS,
                _ if self.list_here().is_some() => &LIST_KEYS,
                _ => &KEYS,
            },
            status: self.status(),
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
        let a = f.area();
        let centred = |w: u16, h: u16| {
            let (w, h) = (w.min(a.width), h.min(a.height));
            Rect::new(a.x + (a.width - w) / 2, a.y + (a.height - h) / 2, w, h)
        };
        match &mut self.mode {
            Mode::Menu(m) => {
                let w = 64.min(a.width.saturating_sub(4));
                let h = (m.choices.len() as u16 + 4).clamp(6, a.height.saturating_sub(4));
                let r = centred(w, h);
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
            Mode::Ask(title, _, input) => {
                let r = centred(56, 3);
                f.render_widget(Clear, r);
                let mut spans = vec![Span::raw(" ")];
                spans.extend(input.spans(t));
                f.render_widget(
                    Paragraph::new(Line::from(spans)).block(widgets::pane(
                        Line::styled(format!(" {title} "), t.bold()),
                        t,
                        true,
                    )),
                    r,
                );
            }
            Mode::Confirm => {
                let r = centred(44, 4);
                f.render_widget(Clear, r);
                f.render_widget(
                    Paragraph::new(vec![
                        Line::from(" The definition has changes."),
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
            Mode::Browse | Mode::Edit(..) => {}
        }
        if self.help {
            widgets::help(f, t, "definition sheet keys", &HELP);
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
            Mode::Ask(_, path, input) => {
                match k.code {
                    KeyCode::Esc => self.mode = Mode::Browse,
                    KeyCode::Enter => {
                        let (path, v) = (path.clone(), input.text());
                        self.mode = Mode::Browse;
                        self.commit(&path, &v);
                        self.refresh();
                        // the row it made: its entry's (a new entry of
                        // fstab or manual shows its other keys), else
                        // its own
                        let entry = above(&path).to_string();
                        if listed(&entry).is_some() && self.has(&entry) {
                            self.unfold(&entry, true);
                        }
                        let row = self.entry_row(&entry).or_else(|| {
                            let at = |r: &Row| Self::row_path(r).unwrap_or_default();
                            self.rows.iter().find(|r| at(r) == path).cloned()
                        });
                        if let Some(r) = row {
                            self.select(&r);
                        }
                    }
                    _ => input.key(&k),
                }
                return Flow::Continue;
            }
            Mode::Edit(path, input) => {
                match k.code {
                    KeyCode::Esc => self.mode = Mode::Browse,
                    KeyCode::Enter | KeyCode::Tab | KeyCode::Up | KeyCode::Down => {
                        let (path, v) = (path.clone(), input.text());
                        self.mode = Mode::Browse;
                        self.commit(&path, &v);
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
        if k.code != KeyCode::Char('e') {
            self.bad_edit = None;
        }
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
            KeyCode::Right | KeyCode::Char('l') => self.fold_here(true),
            KeyCode::Left | KeyCode::Char('h') => self.fold_here(false),
            KeyCode::Char('a') => self.add(),
            KeyCode::Char('d') | KeyCode::Delete => {
                self.delete();
                self.refresh();
            }
            KeyCode::Char('e') => return Flow::Suspend,
            KeyCode::Char('w') => return self.write(),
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
            Some(path) => self.run_doc_editor(&path),
            None => self.run_editor(),
        }
    }
}

// ---- the command --------------------------------------------------------------

fn usage() -> u8 {
    eprintln!(
        "usage: idiot-helper ui definition <file.yaml> --result <file> [--given p,…] [--problems <file>] [--boards <file>] [--series \"<s> …\"] [--snaps-cmd <cmd>] [--channels-cmd <cmd>]"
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
            o @ ("--result" | "--given" | "--problems" | "--boards" | "--series"
            | "--snaps-cmd" | "--channels-cmd") => match it.next() {
                Some(v) => {
                    opts.insert(o, v.clone());
                }
                None => return usage(),
            },
            f if file.is_none() && !f.starts_with('-') => file = Some(f.to_string()),
            _ => return usage(),
        }
    }
    let (Some(file), Some(result)) = (file, opts.get("--result")) else {
        return usage();
    };
    let doc = match std::fs::read(&file)
        .map_err(|e| e.to_string())
        .and_then(|b| def::parse(&b).map_err(|(_, e)| e))
    {
        Ok(d) => d,
        Err(e) => {
            eprintln!("idiot-helper ui: {file}: {}", idiot_ui::show_controls(&e));
            return 2;
        }
    };
    let boards = opts
        .get("--boards")
        .and_then(|p| std::fs::read_to_string(p).ok())
        .map(|t| read_boards(&t))
        .unwrap_or_default();
    let series = opts
        .get("--series")
        .map(|s| s.split_whitespace().map(str::to_string).collect())
        .unwrap_or_default();
    let given: Vec<String> = opts
        .get("--given")
        .map(|g| {
            g.split(',')
                .filter(|p| !p.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default();
    let mut s = Sheet::open(doc, Theme::from_env(), boards, series, &given);
    s.snaps_cmd = opts.get("--snaps-cmd").cloned();
    s.channels_cmd = opts.get("--channels-cmd").cloned();
    if let Some(dir) = std::path::Path::new(&file).parent() {
        if !dir.as_os_str().is_empty() {
            s.work = dir.to_path_buf();
        }
    }
    if let Some(p) = opts.get("--problems") {
        let ps = read_problems(&std::fs::read_to_string(p).unwrap_or_default());
        s.keep(ps);
    }
    // the first row with an error, else the name
    let first = (0..s.rows.len())
        .find(|&i| s.row_problems(i).iter().any(|p| p.error))
        .unwrap_or(1);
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
    use super::*;
    use crate::ui::test::{key, keys, render, send, text};

    const BOARDS: &str = "# boards\npc\tamd64\thttps://github.com/snapcore/pc-gadget.git\tgit\tclassic\tlinux-image-generic\nraspi\tarm64,armhf\thttps://github.com/snapcore/pi-gadget.git\tgit\tclassic\tlinux-image-raspi\n";

    /// What `idiot image define --arch amd64 --set name=desk` starts from.
    const NEW: &str = "name: desk
display-name: desk
revision: 1
architecture: amd64
series: resolute
class: preinstalled
kernel: linux-image-generic
gadget:
  url: https://github.com/snapcore/pc-gadget.git
  type: git
  branch: classic
rootfs:
  seed:
    urls:
      - git://git.launchpad.net/~ubuntu-core-dev/ubuntu-seeds/+git/
    names:
      - server
      - minimal
    branch: resolute
artifacts:
  img:
    - name: desk.img
  manifest:
    name: desk.manifest
";

    /// A definition as --from gives one: parts the sheet doesn't edit,
    /// and two secrets.
    const BASE: &str = "name: desk
display-name: desk
architecture: arm64
series: noble
class: preinstalled
gadget:
  url: https://example.com/kiosk-gadget.git
  type: git
  ref: v2
rootfs:
  mirror: http://ports.ubuntu.com/
  tarball:
    url: https://example.com/rootfs.tar.gz
customization:
  extra-snaps:
    - name: chromium
      channel: stable
  extra-ppas:
    - name: canonical/private
      fingerprint: 0123456789ABCDEF0123456789ABCDEF01234567
      auth: \"user:s3cr3tppa\"
  manual:
    execute:
      - path: /usr/bin/setup-kiosk
      - path: /usr/bin/lock-down
    add-user:
      - name: kiosk
        password: pw-s3cr3t
artifacts:
  img:
    - name: desk.img
";

    fn sheet_given(yaml: &str, given: &[&str]) -> Sheet {
        let given: Vec<String> = given.iter().map(|g| (*g).to_string()).collect();
        let mut s = Sheet::open(
            def::parse(yaml.as_bytes()).unwrap(),
            Theme { color: true },
            read_boards(BOARDS),
            vec!["resolute".into(), "noble".into(), "jammy".into()],
            &given,
        );
        s.editor = "false".into();
        s
    }

    fn sheet(yaml: &str) -> Sheet {
        sheet_given(yaml, &[])
    }

    fn screen(s: &mut Sheet, w: u16, h: u16) -> String {
        text(&render(s, w, h))
    }

    fn on(s: &mut Sheet, row: Row) {
        let i = s.rows.iter().position(|r| *r == row).expect("row shown");
        s.state.select(Some(i));
    }

    /// Enter on `row`, type `v`, Enter.
    fn edit(s: &mut Sheet, row: Row, v: &str) {
        on(s, row);
        send(s, &keys(&format!("\n{v}\n")));
    }

    fn wait_load(s: &mut Sheet) {
        for _ in 0..300 {
            s.tick();
            match &s.mode {
                Mode::Menu(m) if m.load.is_some() => {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                _ => return,
            }
        }
        panic!("the list never loaded");
    }

    fn menu_keys(s: &Sheet) -> Vec<String> {
        match &s.mode {
            Mode::Menu(m) => m.choices.iter().map(|(k, _)| k.clone()).collect(),
            _ => panic!("no menu open"),
        }
    }

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("idiot-defsheet-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    // ---- what follows what --------------------------------------------------

    #[test]
    fn the_display_name_and_artifacts_follow_the_name_until_set() {
        let mut s = sheet(NEW);
        edit(&mut s, Row::Key("name"), "kiosk");
        assert_eq!(s.get("display-name").as_deref(), Some("kiosk"));
        assert_eq!(s.get("artifacts.img.0.name").as_deref(), Some("kiosk.img"));
        assert_eq!(
            s.get("artifacts.manifest.name").as_deref(),
            Some("kiosk.manifest")
        );
        edit(&mut s, Row::Key("display-name"), "The Kiosk");
        // an img has a volume too: Enter shows its keys
        on(&mut s, Row::Artifact("artifacts.img.0".into()));
        send(&mut s, &keys("\n"));
        edit(
            &mut s,
            Row::Field("artifacts.img.0.name".into()),
            "disk.img",
        );
        edit(&mut s, Row::Key("name"), "desk");
        assert_eq!(s.get("display-name").as_deref(), Some("The Kiosk"));
        assert_eq!(s.get("artifacts.img.0.name").as_deref(), Some("disk.img"));
        assert_eq!(
            s.get("artifacts.manifest.name").as_deref(),
            Some("desk.manifest")
        );
        // d on a set follower: it follows again
        on(&mut s, Row::Key("display-name"));
        send(&mut s, &keys("d"));
        assert_eq!(s.get("display-name").as_deref(), Some("desk"));
        assert!(!s.set.contains("display-name"));
    }

    #[test]
    fn the_seed_branch_follows_the_series() {
        let mut s = sheet(NEW);
        on(&mut s, Row::Key("series"));
        send(&mut s, &keys("\nnoble\n"));
        assert_eq!(s.get("series").as_deref(), Some("noble"));
        assert_eq!(s.get("rootfs.seed.branch").as_deref(), Some("noble"));
        edit(&mut s, Row::Key("rootfs.seed.branch"), "mine");
        on(&mut s, Row::Key("series"));
        send(&mut s, &keys("\njammy\n"));
        assert_eq!(s.get("rootfs.seed.branch").as_deref(), Some("mine"));
    }

    #[test]
    fn a_given_path_is_set_from_the_start() {
        let mut s = sheet_given(NEW, &["rootfs.seed.branch", "display-name"]);
        edit(&mut s, Row::Key("name"), "kiosk");
        on(&mut s, Row::Key("series"));
        send(&mut s, &keys("\nnoble\n"));
        assert_eq!(s.get("rootfs.seed.branch").as_deref(), Some("resolute"));
        assert_eq!(s.get("display-name").as_deref(), Some("desk"));
        assert_eq!(s.get("artifacts.img.0.name").as_deref(), Some("kiosk.img"));
    }

    #[test]
    fn the_mirror_board_and_kernel_follow_the_architecture() {
        let mut s = sheet(NEW);
        assert_eq!(s.board.as_deref(), Some("pc"));
        assert_eq!(s.get("rootfs.mirror"), None);
        on(&mut s, Row::Key("architecture"));
        send(&mut s, &keys("\narm64\n"));
        assert_eq!(s.get("architecture").as_deref(), Some("arm64"));
        assert_eq!(s.get("rootfs.mirror").as_deref(), Some(PORTS));
        assert_eq!(s.board.as_deref(), Some("raspi"));
        assert_eq!(s.get("kernel").as_deref(), Some("linux-image-raspi"));
        assert_eq!(
            s.get("gadget.url").as_deref(),
            Some("https://github.com/snapcore/pi-gadget.git")
        );
        // no board for riscv64: no gadget, no kernel, and the img says so
        on(&mut s, Row::Key("architecture"));
        send(&mut s, &keys("\nriscv64\n"));
        assert_eq!(s.board, None);
        assert!(!s.has("gadget") && !s.has("kernel"));
        assert!(s
            .problems
            .iter()
            .any(|p| p.error && p.msg.contains("needs a gadget")));
        on(&mut s, Row::Key("architecture"));
        send(&mut s, &keys("\namd64\n"));
        assert_eq!(s.get("rootfs.mirror"), None);
        assert_eq!(s.get("kernel").as_deref(), Some("linux-image-generic"));
    }

    #[test]
    fn a_gadget_of_your_own_follows_no_board() {
        let mut s = sheet(BASE);
        assert_eq!(s.board, None);
        assert!(s.set.contains("gadget.url"));
        on(&mut s, Row::Key("architecture"));
        send(&mut s, &keys("\namd64\n"));
        assert_eq!(
            s.get("gadget.url").as_deref(),
            Some("https://example.com/kiosk-gadget.git")
        );
        // the mirror was the architecture's: it still follows
        assert_eq!(s.get("rootfs.mirror"), None);
        assert!(screen(&mut s, 100, 40).contains("(none: the gadget is your own)"));
    }

    // ---- the screen -------------------------------------------------------------

    #[test]
    fn a_new_definition_on_the_screen() {
        let mut s = sheet(NEW);
        let out = screen(&mut s, 110, 70);
        for want in [
            "idiot image define",
            "definition desk",
            "✓ ready to write",
            "Image",
            "name               desk",
            "display-name       desk  follows name",
            "revision *         1",
            "Gadget",
            "board *            pc  a proposal",
            "kernel *           linux-image-generic  from board pc",
            "Model",
            "model-assertion *  –",
            "Root filesystem",
            "source             seed",
            "seed names         server minimal",
            "seed branch *      resolute  follows series",
            "mirror *           –",
            "seed vcs *         –",
            "archive *          –",
            "flavor *           –",
            "deb822 sources *   –",
            "Customization",
            "preseeds *         –",
            "user-data *        –",
            "Snaps (0)",
            "Packages (0)",
            "PPAs (0)",
            "fstab (0)",
            "manual make-dirs (0)",
            "manual copy-file (0)",
            "manual execute (0)",
            "manual touch-file (0)",
            "manual add-group (0)",
            "manual add-user (0)",
            "Artifacts (2)",
            "▸ img            desk.img  follows name",
            "manifest       desk.manifest  follows name",
        ] {
            assert!(out.contains(want), "missing {want:?} in:\n{out}");
        }
        assert!(!out.contains("Edited with e"));
    }

    #[test]
    fn what_it_carries_and_secrets_never_drawn() {
        let mut s = sheet(&format!("{BASE}colour: blue\n"));
        let out = screen(&mut s, 110, 70);
        assert!(out.contains("canonical/private"), "{out}");
        assert!(out.contains("auth (set)"), "{out}");
        assert!(out.contains("source             tarball"), "{out}");
        assert!(out.contains("manual execute (2)"), "{out}");
        assert!(out.contains("/usr/bin/setup-kiosk"), "{out}");
        // only a key the schema lacks is carried
        assert!(out.contains("Edited with e"), "{out}");
        assert_eq!(
            s.rows.iter().filter(|r| matches!(r, Row::Part(_))).count(),
            1
        );
        on(&mut s, Row::Part("colour".into()));
        send(&mut s, &keys("\n"));
        assert!(matches!(s.mode, Mode::Browse));
        // every entry unfolded: no row or pane draws a secret
        for at in [
            "customization.extra-ppas.0",
            "customization.manual.add-user.0",
        ] {
            s.unfold(at, true);
        }
        let out = screen(&mut s, 110, 90);
        assert!(out.contains("auth *             (set)"), "{out}");
        assert!(out.contains("password *         (set)"), "{out}");
        for i in 0..s.rows.len() {
            s.state.select(Some(i));
            let out = screen(&mut s, 110, 90);
            assert!(!out.contains("s3cr3t"), "a secret on row {i}:\n{out}");
        }
        // typed: a dot for each character, then only that it is set
        let auth = Row::Field("customization.extra-ppas.0.auth".into());
        on(&mut s, auth.clone());
        send(&mut s, &keys("\nuser:n3wpass"));
        let out = screen(&mut s, 110, 90);
        assert!(out.contains("auth *             ••••••••••••"), "{out}");
        assert!(!out.contains("n3wpass"), "{out}");
        send(&mut s, &keys("\n"));
        assert_eq!(
            s.get("customization.extra-ppas.0.auth").as_deref(),
            Some("user:n3wpass")
        );
        assert!(!screen(&mut s, 110, 90).contains("n3wpass"));
        // Enter with nothing typed keeps it; d removes it
        on(&mut s, auth.clone());
        send(&mut s, &keys("\n\n"));
        assert!(s.has("customization.extra-ppas.0.auth"));
        on(&mut s, auth);
        send(&mut s, &keys("d"));
        assert!(!s.has("customization.extra-ppas.0.auth"));
        assert!(screen(&mut s, 110, 90).contains("auth *             –"));
    }

    #[test]
    fn a_key_that_had_no_row() {
        let mut s = sheet(NEW);
        edit(&mut s, Row::Key("rootfs.flavor"), "ubuntu");
        edit(&mut s, Row::Key("rootfs.archive"), "ubuntu");
        edit(
            &mut s,
            Row::Key("customization.components"),
            "main universe",
        );
        edit(
            &mut s,
            Row::Key("customization.installer.layers"),
            "minimal",
        );
        // a boolean: a menu, written as one
        on(&mut s, Row::Key("rootfs.sources-list-deb822"));
        send(&mut s, &keys("\n"));
        assert_eq!(menu_keys(&s), ["true", "false"]);
        send(&mut s, &keys("true\n"));
        on(&mut s, Row::Key("rootfs.seed.vcs"));
        send(&mut s, &keys("\nfalse\n"));
        on(&mut s, Row::Key("customization.pocket"));
        send(&mut s, &keys("\n"));
        assert_eq!(menu_keys(&s), schema::POCKETS);
        send(&mut s, &keys("security\n"));
        assert_eq!(send(&mut s, &keys("w")), Some(0));
        let y = s.out.clone().unwrap();
        for want in [
            "  flavor: ubuntu\n",
            "  archive: ubuntu\n",
            "  sources-list-deb822: true\n",
            "    vcs: false\n",
            "  pocket: security\n",
            "  components:\n    - main\n    - universe\n",
            "    layers:\n      - minimal\n",
        ] {
            assert!(y.contains(want), "missing {want:?} in:\n{y}");
        }
        // and removed again
        on(&mut s, Row::Key("rootfs.flavor"));
        send(&mut s, &keys("d"));
        assert!(!s.has("rootfs.flavor"));
    }

    #[test]
    fn a_document_in_the_editor_alone() {
        let d = tmp("doc");
        let ed = d.join("ed");
        std::fs::write(
            &ed,
            "#!/bin/sh\n[ \"$(stat -c %a \"$1\")\" = 600 ] || exit 1\n[ -s \"$1\" ] && exit 1\nprintf '#cloud-config\\nusers:\\n  - name: ada\\n' >\"$1\"\n",
        )
        .unwrap();
        let mut s = sheet(NEW);
        s.work.clone_from(&d);
        s.editor = format!("sh {}", ed.display());
        let row = Row::Key("customization.cloud-init.user-data");
        on(&mut s, row.clone());
        // Enter gives the terminal to the editor, on this value alone
        send(&mut s, &keys("\n"));
        assert_eq!(
            s.doc_edit.as_deref(),
            Some("customization.cloud-init.user-data")
        );
        s.suspended();
        assert!(s.doc_edit.is_none());
        assert_eq!(
            s.get("customization.cloud-init.user-data").as_deref(),
            Some("#cloud-config\nusers:\n  - name: ada\n")
        );
        assert!(std::fs::read_dir(&d).unwrap().count() == 1, "only ed left");
        on(&mut s, row.clone());
        let out = screen(&mut s, 110, 70);
        assert!(out.contains("user-data *        3 lines"), "{out}");
        assert!(!out.contains("name: ada"), "{out}");
        assert_eq!(send(&mut s, &keys("w")), Some(0));
        let y = s.out.clone().unwrap();
        let back = def::parse(y.as_bytes()).unwrap();
        assert_eq!(
            def::text_at(&back, "customization.cloud-init.user-data").as_deref(),
            Some("#cloud-config\nusers:\n  - name: ada\n")
        );
        // saved empty: the key goes
        std::fs::write(&ed, "#!/bin/sh\n: >\"$1\"\n").unwrap();
        on(&mut s, row);
        send(&mut s, &keys("\n"));
        s.suspended();
        assert!(!s.has("customization.cloud-init"));
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn an_fstab_entry_from_nothing() {
        let mut s = sheet(NEW);
        let list = Row::List("customization.fstab");
        on(&mut s, list);
        send(&mut s, &keys("awritable\n"));
        // the entry is there, unfolded, and says what it still needs
        let at = "customization.fstab.0";
        assert_eq!(s.selected_row(), Some(&Row::Entry(at.into())));
        assert!(s.fold.is_open(at));
        assert_eq!(s.errors(), 3);
        let out = screen(&mut s, 110, 90);
        assert!(out.contains("fstab (1)"), "{out}");
        assert!(out.contains("✗     mountpoint         (required)"), "{out}");
        assert_eq!(send(&mut s, &keys("w")), None);
        edit(&mut s, Row::Field(format!("{at}.mountpoint")), "/");
        edit(&mut s, Row::Field(format!("{at}.filesystem-type")), "ext4");
        // a number is one: text is refused, and says what the key takes
        edit(&mut s, Row::Field(format!("{at}.fsck-order")), "first");
        assert!(s
            .message
            .as_ref()
            .is_some_and(|(m, w)| *w && m.contains("takes a whole number")));
        edit(&mut s, Row::Field(format!("{at}.fsck-order")), "1");
        on(&mut s, Row::Field(format!("{at}.dump")));
        send(&mut s, &keys("\n"));
        assert_eq!(menu_keys(&s), ["true", "false"]);
        send(&mut s, &keys("true\n"));
        assert_eq!(s.errors(), 0);
        assert_eq!(send(&mut s, &keys("w")), Some(0));
        let y = s.out.clone().unwrap();
        assert!(
            y.contains("  fstab:\n    - label: writable\n      mountpoint: /\n      filesystem-type: ext4\n      fsck-order: 1\n      dump: true\n"),
            "{y}"
        );
    }

    #[test]
    fn manual_entries_added_folded_and_removed() {
        let mut s = sheet(BASE);
        // one key: Enter edits it where it is
        let exec = "customization.manual.execute";
        edit(&mut s, Row::Entry(format!("{exec}.0")), "/usr/bin/first");
        assert_eq!(
            s.get(&format!("{exec}.0.path")).as_deref(),
            Some("/usr/bin/first")
        );
        on(&mut s, Row::List("customization.manual.execute"));
        send(&mut s, &keys("a/usr/bin/third\n"));
        assert_eq!(s.len(exec), 3);
        assert_eq!(s.selected_row(), Some(&Row::Entry(format!("{exec}.2"))));
        // several keys: a, then the entry's rows
        let dirs = "customization.manual.make-dirs";
        on(&mut s, Row::List("customization.manual.make-dirs"));
        send(&mut s, &keys("a/srv/a\n"));
        send(&mut s, &keys("a/srv/b\n"));
        assert!(s.fold.is_open(&format!("{dirs}.0")) && s.fold.is_open(&format!("{dirs}.1")));
        edit(&mut s, Row::Field(format!("{dirs}.1.permissions")), "0750");
        assert_eq!(s.errors(), 0);
        // ← on a key folds its entry and stays on it; → shows them again
        on(&mut s, Row::Field(format!("{dirs}.1.permissions")));
        send(&mut s, &[key(KeyCode::Left)]);
        assert_eq!(s.selected_row(), Some(&Row::Entry(format!("{dirs}.1"))));
        assert!(!s.rows.contains(&Row::Field(format!("{dirs}.1.path"))));
        assert!(screen(&mut s, 110, 90).contains("▸ /srv/b               0750"));
        send(&mut s, &keys("l"));
        assert!(s.rows.contains(&Row::Field(format!("{dirs}.1.path"))));
        // the first one removed: the second is the first, still unfolded
        on(&mut s, Row::Entry(format!("{dirs}.0")));
        send(&mut s, &keys("d"));
        assert_eq!(s.get(&format!("{dirs}.0.path")).as_deref(), Some("/srv/b"));
        assert!(s.fold.is_open(&format!("{dirs}.0")) && !s.fold.is_open(&format!("{dirs}.1")));
        // a key it can't be without, emptied: an error, and w is refused
        on(&mut s, Row::Field(format!("{dirs}.0.path")));
        send(&mut s, &keys("d"));
        assert!(s.has(&format!("{dirs}.0")));
        assert_eq!(s.errors(), 1);
        send(&mut s, &[key(KeyCode::Left)]);
        let out = screen(&mut s, 110, 90);
        assert!(out.contains("✗ ▸ (required)           0750"), "{out}");
        assert_eq!(send(&mut s, &keys("w")), None);
        // its last value gone: so is the entry
        send(&mut s, &keys("l"));
        on(&mut s, Row::Field(format!("{dirs}.0.permissions")));
        send(&mut s, &keys("d"));
        assert_eq!(s.len(dirs), 0);
        assert_eq!(s.errors(), 0);
        assert_eq!(send(&mut s, &keys("w")), Some(0));
        let y = s.out.clone().unwrap();
        assert!(y.contains("      - path: /usr/bin/third\n"), "{y}");
        assert!(y.contains("password: pw-s3cr3t"), "{y}");
    }

    #[test]
    fn the_keys_of_snaps_ppas_and_artifacts() {
        let mut s = sheet(BASE);
        on(&mut s, Row::Snap(0));
        send(&mut s, &keys("\n"));
        let snap = "customization.extra-snaps.0";
        edit(&mut s, Row::Field(format!("{snap}.revision")), "42");
        edit(&mut s, Row::Field(format!("{snap}.store")), "kiosk-store");
        on(&mut s, Row::Ppa(0));
        send(&mut s, &[key(KeyCode::Right)]);
        let ppa = "customization.extra-ppas.0";
        on(&mut s, Row::Field(format!("{ppa}.keep-enabled")));
        send(&mut s, &keys("\nfalse\n"));
        on(&mut s, Row::Artifact("artifacts.img.0".into()));
        send(&mut s, &keys("\n"));
        edit(&mut s, Row::Field("artifacts.img.0.volume".into()), "pc");
        on(&mut s, Row::ListHead("Artifacts"));
        send(&mut s, &keys("arootfs-tarball\n"));
        send(&mut s, &keys("\n"));
        on(
            &mut s,
            Row::Field("artifacts.rootfs-tarball.compression".into()),
        );
        send(&mut s, &keys("\n"));
        assert_eq!(menu_keys(&s), schema::COMPRESSIONS);
        send(&mut s, &keys("zstd\n"));
        assert_eq!(s.errors(), 0, "{:?}", s.problems);
        assert_eq!(send(&mut s, &keys("w")), Some(0));
        let y = s.out.clone().unwrap();
        for want in [
            "      revision: 42\n",
            "      store: kiosk-store\n",
            "      keep-enabled: false\n",
            "      volume: pc\n",
            "    compression: zstd\n",
        ] {
            assert!(y.contains(want), "missing {want:?} in:\n{y}");
        }
        // the artifact's names were the base's: they stay
        assert!(y.contains("    - name: desk.img\n"), "{y}");
    }

    #[test]
    fn a_base_is_written_as_it_was() {
        // a board's gadget and no kernel: none is added on its behalf
        let base = NEW
            .replace("kernel: linux-image-generic\n", "")
            .replace("desk.img", "disk-of-mine.img");
        let mut s = sheet(&base);
        assert_eq!(s.board.as_deref(), Some("pc"));
        assert!(!s.has("kernel"));
        assert!(!s.changed());
        assert_eq!(send(&mut s, &keys("w")), Some(0));
        let y = s.out.clone().unwrap();
        assert!(!y.contains("kernel"), "{y}");
        assert!(y.contains("    - name: disk-of-mine.img\n"), "{y}");
        assert!(y.contains("    name: desk.manifest\n"), "{y}");
    }

    #[test]
    fn a_problem_as_it_is_made() {
        let mut s = sheet(NEW);
        on(&mut s, Row::Key("series"));
        // the menu takes a typed series: an empty one can only be made by d
        send(&mut s, &keys("d"));
        assert_eq!(s.get("series").as_deref(), Some("resolute"));
        // through the editor's eyes: the key gone
        s.remove("series");
        s.refresh();
        let out = screen(&mut s, 110, 44);
        assert!(out.contains("✗ series             (required)"), "{out}");
        assert!(out.contains("✗ 1 error"), "{out}");
        assert_eq!(send(&mut s, &keys("w")), None);
        assert!(s.out.is_none());
        assert!(screen(&mut s, 110, 44).contains("1 error remains"));
        on(&mut s, Row::Key("series"));
        send(&mut s, &keys("\nnoble\n"));
        assert_eq!(s.errors(), 0);
        assert_eq!(send(&mut s, &keys("w")), Some(0));
        assert!(s
            .out
            .as_deref()
            .is_some_and(|y| y.contains("series: noble")));
    }

    #[test]
    fn a_small_terminal() {
        let mut s = sheet(NEW);
        assert!(screen(&mut s, 50, 16).contains("Make the terminal at least 60×16"));
        assert!(screen(&mut s, 60, 16).contains("idiot image define"));
    }

    // ---- menus --------------------------------------------------------------------

    #[test]
    fn the_menus_and_their_choices() {
        let mut s = sheet(NEW);
        on(&mut s, Row::Key("class"));
        send(&mut s, &keys("\n"));
        assert_eq!(menu_keys(&s), ["preinstalled", "cloud", "installer"]);
        send(&mut s, &keys("cloud\n"));
        assert_eq!(s.get("class").as_deref(), Some("cloud"));

        on(&mut s, Row::Key("architecture"));
        send(&mut s, &keys("\n"));
        assert_eq!(menu_keys(&s), schema::ARCHES);
        send(&mut s, &keys("\x1b"));

        on(&mut s, Row::Key("series"));
        send(&mut s, &keys("\n"));
        assert_eq!(menu_keys(&s), ["resolute", "noble", "jammy"]);
        // one idiot doesn't know: accepted as typed
        send(&mut s, &keys("plucky\n"));
        assert_eq!(s.get("series").as_deref(), Some("plucky"));

        on(&mut s, Row::Key("rootfs.pocket"));
        send(&mut s, &keys("\n"));
        assert_eq!(menu_keys(&s), schema::POCKETS);
        send(&mut s, &keys("updates\n"));
        assert_eq!(s.get("rootfs.pocket").as_deref(), Some("updates"));

        on(&mut s, Row::Key("gadget.type"));
        send(&mut s, &keys("\n"));
        assert_eq!(menu_keys(&s), schema::GADGET_TYPES);
        send(&mut s, &keys("directory\n"));
        assert_eq!(s.get("gadget.type").as_deref(), Some("directory"));
        assert!(!s.has("gadget.branch"), "a directory has no branch");
        assert!(!s.rows.contains(&Row::Key("gadget.branch")));
    }

    #[test]
    fn picking_a_board_sets_what_still_follows_it() {
        let mut s = sheet(NEW);
        on(&mut s, Row::Key("architecture"));
        send(&mut s, &keys("\narmhf\n"));
        edit(&mut s, Row::Key("kernel"), "linux-image-mine");
        on(&mut s, Row::Board);
        send(&mut s, &keys("\n"));
        assert_eq!(menu_keys(&s), ["raspi"]);
        send(&mut s, &keys("\n"));
        assert_eq!(s.board.as_deref(), Some("raspi"));
        assert_eq!(s.get("kernel").as_deref(), Some("linux-image-mine"));
        assert_eq!(s.get("gadget.branch").as_deref(), Some("classic"));
        // d on the board: everything is the board's again
        send(&mut s, &keys("d"));
        assert_eq!(s.get("kernel").as_deref(), Some("linux-image-raspi"));
    }

    #[test]
    fn the_root_filesystem_takes_one_source() {
        let mut s = sheet(NEW);
        on(&mut s, Row::Source);
        send(&mut s, &keys("\n"));
        assert_eq!(menu_keys(&s), ["seed", "tarball", "archive-tasks"]);
        send(&mut s, &keys("tarball\n"));
        assert!(matches!(s.mode, Mode::Ask(..)));
        send(&mut s, &keys("https://example.com/r.tar.gz\n"));
        assert!(!s.has("rootfs.seed"));
        assert_eq!(
            s.get("rootfs.tarball.url").as_deref(),
            Some("https://example.com/r.tar.gz")
        );
        assert_eq!(s.selected_row(), Some(&Row::Key("rootfs.tarball.url")));
        assert_eq!(s.errors(), 0);
        // and back: Ubuntu's seeds on the series' branch
        on(&mut s, Row::Source);
        send(&mut s, &keys("\nseed\n"));
        assert!(!s.has("rootfs.tarball"));
        assert_eq!(s.get("rootfs.seed.urls.0").as_deref(), Some(SEEDS));
        assert_eq!(s.get("rootfs.seed.branch").as_deref(), Some("resolute"));
        assert_eq!(s.words("rootfs.seed.names"), SEED_NAMES);
    }

    #[test]
    fn a_list_of_words() {
        let mut s = sheet(NEW);
        edit(&mut s, Row::Key("rootfs.components"), "main universe");
        assert_eq!(s.words("rootfs.components"), ["main", "universe"]);
        edit(&mut s, Row::Key("rootfs.seed.names"), "server");
        assert_eq!(s.words("rootfs.seed.names"), ["server"]);
        on(&mut s, Row::Key("rootfs.components"));
        send(&mut s, &keys("d"));
        assert!(!s.has("rootfs.components"));
        // a required value isn't removed
        on(&mut s, Row::Key("name"));
        send(&mut s, &keys("d"));
        assert_eq!(s.get("name").as_deref(), Some("desk"));
    }

    // ---- lists ----------------------------------------------------------------------

    #[test]
    fn packages_ppas_and_artifacts_added_and_removed() {
        let mut s = sheet(NEW);
        on(&mut s, Row::ListHead("Packages"));
        send(&mut s, &keys("avim\n"));
        send(&mut s, &keys("agit\n"));
        assert_eq!(
            s.get("customization.extra-packages.1.name").as_deref(),
            Some("git")
        );
        assert_eq!(s.selected_row(), Some(&Row::Package(1)));
        on(&mut s, Row::Package(0));
        send(&mut s, &keys("d"));
        assert_eq!(
            s.get("customization.extra-packages.0.name").as_deref(),
            Some("git")
        );
        assert_eq!(s.len(PACKAGES), 1);

        on(&mut s, Row::ListHead("PPAs"));
        send(&mut s, &keys("aowner/ppa\n"));
        assert_eq!(
            s.get("customization.extra-ppas.0.name").as_deref(),
            Some("owner/ppa")
        );

        on(&mut s, Row::ListHead("Artifacts"));
        send(&mut s, &keys("a"));
        assert_eq!(menu_keys(&s), def::ARTIFACT_KEYS);
        send(&mut s, &keys("qcow2\n"));
        assert_eq!(
            s.get("artifacts.qcow2.0.name").as_deref(),
            Some("desk.qcow2")
        );
        // a second img can't share the first's name, and both follow
        send(&mut s, &keys("aimg\n"));
        assert_eq!(s.get("artifacts.img.1.name").as_deref(), Some("desk-2.img"));
        edit(&mut s, Row::Key("name"), "kiosk");
        assert_eq!(
            s.get("artifacts.img.1.name").as_deref(),
            Some("kiosk-2.img")
        );
        assert_eq!(
            s.get("artifacts.qcow2.0.name").as_deref(),
            Some("kiosk.qcow2")
        );
        on(&mut s, Row::Artifact("artifacts.img.0".into()));
        send(&mut s, &keys("d"));
        assert_eq!(
            s.get("artifacts.img.0.name").as_deref(),
            Some("kiosk-2.img")
        );
        assert_eq!(s.len("artifacts.img"), 1);
        // one manifest only
        on(&mut s, Row::ListHead("Artifacts"));
        send(&mut s, &keys("amanifest\n"));
        assert!(s
            .message
            .as_ref()
            .is_some_and(|(m, w)| *w && m.contains("one manifest")));
        assert_eq!(s.errors(), 0);
    }

    #[test]
    fn a_snap_typed_before_the_list_loads() {
        let mut s = sheet(NEW);
        s.snaps_cmd = Some("sleep 5; echo".into());
        on(&mut s, Row::ListHead("Snaps"));
        send(&mut s, &keys("a"));
        assert!(matches!(&s.mode, Mode::Menu(m) if m.load.is_some()));
        send(&mut s, &keys("hello\n"));
        assert_eq!(
            s.get("customization.extra-snaps.0.name").as_deref(),
            Some("hello")
        );
        assert_eq!(s.selected_row(), Some(&Row::Snap(0)));
        assert!(screen(&mut s, 110, 44).contains("hello                (the default channel)"));
        send(&mut s, &keys("d"));
        assert_eq!(s.len(SNAPS), 0);
    }

    #[test]
    fn the_snaps_and_a_snaps_channels_from_the_store() {
        let mut s = sheet(NEW);
        s.snaps_cmd = Some("printf 'hello\\tx\\nchromium\\ty\\n'".into());
        // only the definition's architecture has a revision here
        s.channels_cmd = Some(
            "f() { [ \"$1\" = --arch ] && [ \"$2\" = arm64 ] && printf 'latest/stable\\t%s\\t7\\t1.0\\nlatest/edge\\t%s\\t9\\t1.1\\n' \"$2\" \"$2\"; }; f"
                .into(),
        );
        on(&mut s, Row::Key("architecture"));
        send(&mut s, &keys("\narm64\n"));
        on(&mut s, Row::ListHead("Snaps"));
        send(&mut s, &keys("a"));
        wait_load(&mut s);
        assert_eq!(menu_keys(&s), ["hello", "chromium"]);
        send(&mut s, &keys("chromium\n"));
        assert_eq!(
            s.get("customization.extra-snaps.0.name").as_deref(),
            Some("chromium")
        );
        // Enter on the snap shows its keys; on its channel, the channels
        // for arm64
        send(&mut s, &keys("\n"));
        on(
            &mut s,
            Row::Field("customization.extra-snaps.0.channel".into()),
        );
        send(&mut s, &keys("\n"));
        wait_load(&mut s);
        assert_eq!(menu_keys(&s), ["latest/stable", "latest/edge"]);
        send(&mut s, &keys("latest/edge\n"));
        assert_eq!(
            s.get("customization.extra-snaps.0.channel").as_deref(),
            Some("latest/edge")
        );
        // the same snap twice is refused
        on(&mut s, Row::ListHead("Snaps"));
        send(&mut s, &keys("achromium\n"));
        assert_eq!(s.len(SNAPS), 1);
    }

    // ---- the editor, writing, cancelling --------------------------------------------

    #[test]
    fn the_editor_round_trip() {
        let d = tmp("editor");
        let ed = d.join("ed");
        std::fs::write(
            &ed,
            "#!/bin/sh\n[ \"$(stat -c %a \"$1\")\" = 600 ] || exit 1\nsed -i 's/^kernel:.*/kernel: linux-image-raspi/; s/^series:.*/series: noble/' \"$1\"\n",
        )
        .unwrap();
        let mut s = sheet(NEW);
        s.work.clone_from(&d);
        s.editor = format!("sh {}", ed.display());
        s.run_editor();
        assert_eq!(s.get("kernel").as_deref(), Some("linux-image-raspi"));
        // the kernel is no longer the board's: it is set; the branch still
        // followed the series it was changed with
        assert!(s.set.contains("kernel"));
        assert_eq!(s.get("series").as_deref(), Some("noble"));
        assert!(s.set.contains("rootfs.seed.branch"));
        assert!(!d.join("sheet-edit.yaml").exists());
        assert!(s
            .message
            .as_ref()
            .is_some_and(|(m, _)| m.contains("back from the editor")));

        // text that isn't a definition: reported, and e opens it again
        std::fs::write(
            &ed,
            "#!/bin/sh\ngrep -q '^just: text' \"$1\" && exit 0\nprintf 'just: text\\n' >\"$1\"\n",
        )
        .unwrap();
        s.run_editor();
        assert!(s
            .message
            .as_ref()
            .is_some_and(|(m, w)| *w && m.contains("isn't a definition")));
        assert_eq!(s.bad_edit.as_deref(), Some("just: text\n"));
        assert_eq!(s.get("kernel").as_deref(), Some("linux-image-raspi"));
        // the editor sees the text it left; still not a definition
        s.run_editor();
        assert!(s.bad_edit.is_some());
        // another key drops it
        send(&mut s, &keys("j"));
        assert!(s.bad_edit.is_none());
        let _ = std::fs::remove_dir_all(&d);
    }

    #[test]
    fn problems_from_the_check_until_the_value_changes() {
        let mut s = sheet(NEW);
        on(&mut s, Row::Key("gadget.type"));
        send(&mut s, &keys("\nprebuilt\n"));
        edit(&mut s, Row::Key("gadget.url"), "file://gadget");
        s.keep(read_problems(
            "error\tgadget.url\tdirectory not found: /w/gadget\nwarning\tmodel-assertion\tis for another store\n",
        ));
        let out = screen(&mut s, 110, 44);
        assert!(out.contains("✗ url                file://gadget"), "{out}");
        assert!(out.contains("✗ 1 error · ! 1 warning"), "{out}");
        on(&mut s, Row::Key("gadget.url"));
        assert!(screen(&mut s, 110, 44).contains("gadget.url directory not found:"));
        // sh checks again when writing: its error doesn't hold w back
        edit(&mut s, Row::Key("gadget.url"), "file://other");
        assert!(!screen(&mut s, 110, 44).contains("✗"));
        assert_eq!(s.store.len(), 1);
    }

    #[test]
    fn writing_and_what_was_set() {
        let mut s = sheet(NEW);
        edit(&mut s, Row::Key("display-name"), "The Desk");
        assert_eq!(send(&mut s, &keys("w")), Some(0));
        let y = s.out.clone().unwrap();
        assert!(
            y.starts_with("name: desk\ndisplay-name: The Desk\nrevision: 1\n"),
            "{y}"
        );
        assert_eq!(s.result(), "set=display-name\n");
        assert_eq!(def::problems(&def::parse(y.as_bytes()).unwrap()).len(), 0);
    }

    #[test]
    fn escape_asks_only_when_something_changed() {
        let mut s = sheet(NEW);
        assert_eq!(send(&mut s, &keys("\x1b")), Some(1));
        let mut s = sheet(NEW);
        edit(&mut s, Row::Key("kernel"), "linux-image-mine");
        assert_eq!(send(&mut s, &keys("\x1b")), None);
        assert!(screen(&mut s, 110, 44).contains("The definition has changes."));
        assert_eq!(send(&mut s, &keys("n")), None);
        assert_eq!(send(&mut s, &keys("\x1by")), Some(1));
        assert!(s.out.is_none());
    }

    #[test]
    fn the_keys_and_moving() {
        let mut s = sheet(NEW);
        send(&mut s, &keys("?"));
        let out = screen(&mut s, 110, 44);
        assert!(
            out.contains("definition sheet keys")
                && out.contains("write (not while there are errors)"),
            "{out}"
        );
        send(&mut s, &keys("x"));
        on(&mut s, Row::Key("name"));
        send(&mut s, &[key(KeyCode::Down)]);
        assert_eq!(s.selected_row(), Some(&Row::Key("display-name")));
        send(&mut s, &keys("G"));
        assert_eq!(s.state.selected(), Some(s.rows.len() - 1));
        send(&mut s, &keys("g"));
        assert_eq!(s.state.selected(), Some(0));
        // a outside a list says where it works
        on(&mut s, Row::Key("name"));
        send(&mut s, &keys("a"));
        assert!(s
            .message
            .as_ref()
            .is_some_and(|(m, _)| m.contains("a adds to a list")));
    }

    #[test]
    fn every_key_is_described() {
        let mut s = sheet(NEW);
        for i in 0..s.rows.len() {
            if let Row::Key(path) = s.rows[i].clone() {
                assert!(!describe(path).is_empty(), "{path}");
            }
        }
        on(&mut s, Row::Key("gadget.ref"));
        let out = screen(&mut s, 110, 44);
        assert!(out.contains("A git reference to build the gadget"), "{out}");
    }
}
