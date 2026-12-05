//! `ui state`: the explorer of snapd's state that `idiot inspect state`
//! opens on a terminal.
//!
//! Tabs for Snaps, Connections, Changes, Systems (recovery systems, merged
//! with the seed and modeenv `inspect state` read beside the state) and
//! Tree; each a list with a
//! detail pane (beside it from 100 columns, below it otherwise). The rows
//! and details are the `snapd-state --list/--show` reports, so the shell's
//! and the screen's views never drift apart. Each tab keeps a stack of
//! places: Enter pushes one (a change's tasks, the Tree at an item), going
//! back pops it with its row and filter as they were.
//!
//! The state is redacted again on load (the shell already redacted it;
//! redacting is idempotent), so nothing unredacted can reach the screen.

use super::theme::Theme;
use super::widgets::{self, Chrome, FilterList, Item};
use super::{ansi, Flow, Screen};
use crate::snapd_state::{self, systems, views, Colors};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Constraint, Layout};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{List, ListItem, ListState, Paragraph, Wrap};
use ratatui::Frame;
use serde_json::Value;
use std::collections::HashSet;

const TABS: [&str; 5] = ["Snaps", "Connections", "Changes", "Systems", "Tree"];

const KEYS: [(&str, &str); 6] = [
    ("tab", "views"),
    ("⏎", "open"),
    ("⌫", "back"),
    ("/", "filter"),
    ("?", "keys"),
    ("q", "quit"),
];

const HELP: [(&str, &str); 15] = [
    ("↑ ↓  k j", "move"),
    ("Ctrl-N/P Alt-J/K", "move, also while typing a filter"),
    ("PgUp PgDn", "move a page"),
    ("Home End", "first, last row"),
    ("Enter", "open: a change's tasks, the tree at an item; fold"),
    ("→ ←", "tree: open, close (← on a leaf: its parent)"),
    (
        "Backspace Esc",
        "back to where you were (clears a filter first)",
    ),
    ("Tab Shift-Tab", "next, previous view"),
    ("1 2 3 4 5", "Snaps, Connections, Changes, Systems, Tree"),
    ("/", "filter as you type (Enter keeps it, Esc clears it)"),
    ("Ctrl-D Ctrl-U", "scroll the detail pane"),
    ("?", "these keys"),
    ("q", "quit"),
    ("Ctrl-C", "quit (exit 130)"),
    ("", "Everything shown is redacted."),
];

#[derive(Clone, Debug, PartialEq)]
enum Kind {
    Snaps,
    Connections,
    Changes,
    Tasks(String),
    Systems,
    Tree,
}

/// One row of the tree.
#[derive(Clone, Debug)]
struct Node {
    pointer: String,
    path: String,
    label: String,
    depth: usize,
    container: bool,
    summary: String,
}

/// The state as a JSON tree that folds; filtered, it shows every path that
/// matches, with its parents.
#[derive(Clone, Debug)]
struct TreeView {
    expanded: HashSet<String>,
    filter: String,
    editing: bool,
    rows: Vec<Node>,
    state: ListState,
}

fn walk(
    v: &Value,
    pointer: &str,
    path: &str,
    depth: usize,
    tv: &TreeView,
    out: &mut Vec<Node>,
) -> bool {
    let needle = tv.filter.to_lowercase();
    let children: Vec<(String, String, String, &Value)> = match v {
        Value::Object(o) => o
            .iter()
            .map(|(k, item)| {
                let member = views::display_member(k, path.is_empty());
                let label = views::display_member(k, true);
                (
                    format!("{pointer}/{}", views::pointer_token(k)),
                    format!("{path}{member}"),
                    label,
                    item,
                )
            })
            .collect(),
        Value::Array(a) => a
            .iter()
            .enumerate()
            .map(|(i, item)| {
                (
                    format!("{pointer}/{i}"),
                    format!("{path}[{i}]"),
                    format!("[{i}]"),
                    item,
                )
            })
            .collect(),
        _ => Vec::new(),
    };
    let mut any = false;
    for (p, d, label, item) in children {
        let container = matches!(item, Value::Object(_) | Value::Array(_));
        let at = out.len();
        out.push(Node {
            pointer: p.clone(),
            path: d.clone(),
            label,
            depth,
            container,
            summary: views::summary(item),
        });
        let hit = !needle.is_empty() && d.to_lowercase().contains(&needle);
        let below = if needle.is_empty() {
            if container && tv.expanded.contains(&p) {
                walk(item, &p, &d, depth + 1, tv, out);
            }
            true
        } else {
            container && walk(item, &p, &d, depth + 1, tv, out)
        };
        if needle.is_empty() || hit || below {
            any = true;
        } else {
            out.truncate(at);
        }
    }
    any
}

impl TreeView {
    /// The tree, unfolded to `at` and highlighting it when given.
    fn new(state: &Value, at: Option<&str>) -> Self {
        let mut tv = TreeView {
            expanded: HashSet::new(),
            filter: String::new(),
            editing: false,
            rows: Vec::new(),
            state: ListState::default(),
        };
        if let Some(at) = at {
            let mut p = String::new();
            for tok in at.split('/').skip(1) {
                p.push('/');
                p.push_str(tok);
                tv.expanded.insert(p.clone());
            }
        }
        tv.rebuild(state);
        if let Some(at) = at {
            tv.select_pointer(at);
        }
        tv
    }

    fn rebuild(&mut self, state: &Value) {
        let keep = self.selected().map(|n| n.pointer.clone());
        let mut rows = Vec::new();
        walk(state, "", "", 0, self, &mut rows);
        self.rows = rows;
        let found = keep.is_some_and(|p| self.select_pointer(&p));
        if !found {
            self.state
                .select(if self.rows.is_empty() { None } else { Some(0) });
        }
    }

    fn select_pointer(&mut self, p: &str) -> bool {
        match self.rows.iter().position(|n| n.pointer == p) {
            Some(i) => {
                self.state.select(Some(i));
                true
            }
            None => false,
        }
    }

    fn selected(&self) -> Option<&Node> {
        self.state.selected().and_then(|i| self.rows.get(i))
    }

    fn move_by(&mut self, d: isize) {
        if self.rows.is_empty() {
            return;
        }
        let cur = self.state.selected().unwrap_or(0) as isize;
        let last = self.rows.len() as isize - 1;
        self.state.select(Some((cur + d).clamp(0, last) as usize));
    }

    fn set_filter(&mut self, state: &Value, f: &str) {
        self.filter = f.to_string();
        self.rebuild(state);
    }

    /// Open (`Some(true)`), close (`Some(false)`) or toggle the selected
    /// row; a closed row or leaf closing selects its parent.
    fn fold(&mut self, state: &Value, open: Option<bool>) {
        let Some(n) = self.selected().cloned() else {
            return;
        };
        let is_open = self.expanded.contains(&n.pointer);
        let want = open.unwrap_or(!is_open);
        if n.container && want != is_open && self.filter.is_empty() {
            if want {
                self.expanded.insert(n.pointer);
            } else {
                self.expanded.remove(&n.pointer);
            }
            self.rebuild(state);
        } else if open == Some(false) {
            if let Some((parent, _)) = n.pointer.rsplit_once('/') {
                if !parent.is_empty() {
                    self.select_pointer(parent);
                }
            }
        } else if open == Some(true) && is_open {
            self.move_by(1);
        }
    }

    fn render(&mut self, f: &mut Frame, area: ratatui::layout::Rect, t: Theme) {
        let filtering = !self.filter.is_empty();
        let rows: Vec<ListItem> = if self.rows.is_empty() {
            vec![ListItem::new(Line::styled(
                if filtering { "(no match)" } else { "(none)" },
                t.dim(),
            ))]
        } else {
            self.rows
                .iter()
                .map(|n| {
                    let mark = if !n.container {
                        "  "
                    } else if filtering || self.expanded.contains(&n.pointer) {
                        "▾ "
                    } else {
                        "▸ "
                    };
                    ListItem::new(Line::from(vec![
                        Span::raw("  ".repeat(n.depth)),
                        Span::styled(mark, t.dim()),
                        Span::styled(n.label.clone(), t.accent()),
                        Span::raw("  "),
                        if n.container {
                            Span::styled(n.summary.clone(), t.dim())
                        } else {
                            Span::raw(n.summary.clone())
                        },
                    ]))
                })
                .collect()
        };
        let mut head = vec![
            Span::styled(" Tree ", t.bold()),
            Span::styled(format!("{} rows ", self.rows.len()), t.dim()),
        ];
        if self.editing || filtering {
            head.push(Span::styled("/", t.accent()));
            head.push(Span::styled(self.filter.clone(), t.bold()));
            if self.editing {
                head.push(Span::styled("▏", t.accent()));
            }
            head.push(Span::raw(" "));
        }
        let list = List::new(rows)
            .block(widgets::pane(Line::from(head), t, true))
            .highlight_style(t.selected())
            .highlight_symbol("› ");
        f.render_stateful_widget(list, area, &mut self.state);
    }
}

enum Body {
    List(FilterList),
    Tree(TreeView),
}

/// Where the user is: a view, its rows as they left them, the crumbs it
/// adds to the trail, and how far its detail is scrolled.
struct Place {
    kind: Kind,
    crumbs: Vec<String>,
    body: Body,
    scroll: u16,
}

pub struct Explorer {
    state: Value,
    c: Colors,
    t: Theme,
    source: String,
    tab: usize,
    stacks: Vec<Vec<Place>>,
    help: bool,
    /// What inspect state read beside the state: the seed's systems, modeenv.
    beside: systems::Beside,
}

/// The `key<TAB>shown` rows a `--list` report prints, as list items.
fn items(report: &str) -> Vec<Item> {
    report
        .lines()
        .filter_map(|l| {
            let (key, shown) = l.split_once('\t')?;
            if key.is_empty() {
                return None;
            }
            Some(Item {
                key: key.to_string(),
                line: ansi::line(shown),
                text: ansi::plain(shown),
            })
        })
        .collect()
}

impl Explorer {
    #[cfg(test)]
    pub fn new(state: Value, t: Theme, source: String, view: &str) -> Self {
        Self::with_systems(state, t, source, view, systems::Beside::default())
    }

    pub fn with_systems(
        mut state: Value,
        t: Theme,
        source: String,
        view: &str,
        beside: systems::Beside,
    ) -> Self {
        snapd_state::redact::redact(&mut state);
        let c = Colors::fixed(t.color);
        let mut ex = Explorer {
            state,
            c,
            t,
            source,
            tab: 0,
            stacks: Vec::new(),
            help: false,
            beside,
        };
        let roots = [
            Kind::Snaps,
            Kind::Connections,
            Kind::Changes,
            Kind::Systems,
            Kind::Tree,
        ];
        ex.stacks = roots
            .into_iter()
            .map(|k| vec![ex.place(k, Vec::new())])
            .collect();
        ex.tab = match view {
            "connections" => 1,
            "changes" => 2,
            "systems" => 3,
            "tree" => 4,
            _ => 0,
        };
        ex
    }

    fn place(&self, kind: Kind, crumbs: Vec<String>) -> Place {
        let list = |s: String| Body::List(FilterList::new(items(&s)));
        let body = match &kind {
            Kind::Snaps => list(views::list_snaps(&self.state, &self.c)),
            Kind::Connections => list(views::list_connections(&self.state, &self.c)),
            Kind::Changes => list(views::list_changes(&self.state, &self.c)),
            Kind::Tasks(id) => {
                list(views::list_tasks(&self.state, id, &self.c).unwrap_or_default())
            }
            Kind::Systems => list(systems::list_systems(&self.state, &self.beside, &self.c)),
            Kind::Tree => Body::Tree(TreeView::new(&self.state, None)),
        };
        Place {
            kind,
            crumbs,
            body,
            scroll: 0,
        }
    }

    fn tree_at(&self, pointer: &str, crumbs: Vec<String>) -> Place {
        Place {
            kind: Kind::Tree,
            crumbs,
            body: Body::Tree(TreeView::new(&self.state, Some(pointer))),
            scroll: 0,
        }
    }

    fn top(&mut self) -> &mut Place {
        self.stacks[self.tab]
            .last_mut()
            .expect("a tab's stack is never empty")
    }

    /// The trail: the tab, each place's crumbs, and the highlighted row's
    /// key in a list.
    fn crumbs(&self) -> Vec<String> {
        let stack = &self.stacks[self.tab];
        let mut out = vec![TABS[self.tab].to_string()];
        for p in stack {
            out.extend(p.crumbs.iter().cloned());
        }
        if let Some(Place {
            body: Body::List(l),
            ..
        }) = stack.last()
        {
            if let Some(i) = l.selected() {
                out.push(i.key.clone());
            }
        }
        out
    }

    fn detail(&self, p: &Place) -> (String, Text<'static>) {
        let shown = match &p.body {
            Body::List(l) => l.selected().map(|i| i.key.clone()).map(|k| {
                let r = match &p.kind {
                    Kind::Snaps => views::show_snap(&self.state, &k, &self.c),
                    Kind::Connections => views::show_connection(&self.state, &k, &self.c),
                    Kind::Changes => views::show_change(&self.state, &k, &self.c),
                    Kind::Tasks(_) => views::show_task(&self.state, &k, &self.c),
                    Kind::Systems => systems::show_system(&self.state, &self.beside, &k, &self.c),
                    Kind::Tree => views::show_path(&self.state, &k, &self.c),
                };
                (k, r)
            }),
            Body::Tree(tv) => tv.selected().map(|n| {
                (
                    n.path.clone(),
                    views::show_path(&self.state, &n.pointer, &self.c),
                )
            }),
        };
        match shown {
            None => (String::new(), Text::default()),
            Some((k, Ok(s))) => (k, ansi::text(&s)),
            Some((k, Err(views::NotFound(m)))) => (k, Text::styled(m, self.t.dim())),
        }
    }

    fn open(&mut self) {
        let tok = |k: &str| views::pointer_token(k);
        let tab = self.tab;
        let st = &self.state;
        let p = self.stacks[tab]
            .last_mut()
            .expect("a tab's stack is never empty");
        let key = match &mut p.body {
            Body::List(l) => match l.selected() {
                Some(i) => i.key.clone(),
                None => return,
            },
            Body::Tree(tv) => {
                tv.fold(st, None);
                return;
            }
        };
        let p = self.stacks[tab]
            .last()
            .expect("a tab's stack is never empty");
        let next = match &p.kind {
            Kind::Snaps => self.tree_at(
                &format!("/data/snaps/{}", tok(&key)),
                vec![key, "tree".into()],
            ),
            Kind::Connections => self.tree_at(
                &format!("/data/conns/{}", tok(&key)),
                vec![key, "tree".into()],
            ),
            Kind::Changes => self.place(Kind::Tasks(key.clone()), vec![key, "tasks".into()]),
            Kind::Tasks(_) => {
                self.tree_at(&format!("/tasks/{}", tok(&key)), vec![key, "tree".into()])
            }
            // a system the state records: the Tree at its seeded-systems entry
            Kind::Systems => {
                let Some(i) = systems::merge(&self.state, &self.beside)
                    .iter()
                    .find(|s| s.label == key)
                    .and_then(|s| s.seeded_index)
                else {
                    return;
                };
                self.tree_at(
                    &format!("/data/seeded-systems/{i}"),
                    vec![key, "tree".into()],
                )
            }
            Kind::Tree => return,
        };
        self.stacks[self.tab].push(next);
    }

    /// Back: clear a filter first, then pop a place; quit from a tab's root.
    fn back(&mut self) -> Flow {
        let st = &self.state;
        let p = self.stacks[self.tab]
            .last_mut()
            .expect("a tab's stack is never empty");
        match &mut p.body {
            Body::List(l) if !l.filter.is_empty() => {
                l.set_filter("");
                return Flow::Continue;
            }
            Body::Tree(tv) if !tv.filter.is_empty() => {
                tv.set_filter(st, "");
                return Flow::Continue;
            }
            _ => {}
        }
        if self.stacks[self.tab].len() > 1 {
            self.stacks[self.tab].pop();
            Flow::Continue
        } else {
            Flow::Quit(0)
        }
    }

    /// A key while the filter is being typed.
    fn filter_key(&mut self, k: &KeyEvent) -> bool {
        let st = &self.state;
        let p = self.stacks[self.tab]
            .last_mut()
            .expect("a tab's stack is never empty");
        let changed = match &mut p.body {
            Body::List(l) => widgets::filter_key(l, k),
            Body::Tree(tv) => {
                if !tv.editing {
                    if k.code == KeyCode::Char('/') {
                        tv.editing = true;
                        return true;
                    }
                    return false;
                }
                match k.code {
                    KeyCode::Esc => {
                        tv.editing = false;
                        tv.set_filter(st, "");
                    }
                    KeyCode::Enter | KeyCode::Down | KeyCode::Up => tv.editing = false,
                    KeyCode::Backspace => {
                        let mut s = tv.filter.clone();
                        if s.pop().is_none() {
                            tv.editing = false;
                        }
                        tv.set_filter(st, &s);
                    }
                    KeyCode::Char(c) => {
                        let s = format!("{}{c}", tv.filter);
                        tv.set_filter(st, &s);
                    }
                    _ => {}
                }
                true
            }
        };
        if changed {
            p.scroll = 0;
        }
        changed
    }

    fn move_by(&mut self, d: isize) {
        let p = self.top();
        p.scroll = 0;
        match &mut p.body {
            Body::List(l) => l.move_by(d),
            Body::Tree(tv) => tv.move_by(d),
        }
    }
}

impl Screen for Explorer {
    fn draw(&mut self, f: &mut Frame) {
        let t = self.t;
        let crumbs = self.crumbs();
        let note = (TABS[self.tab] == "Systems")
            .then(|| systems::note(&self.state, &self.beside))
            .flatten()
            .map(|n| Span::styled(n, t.dim()));
        let body = Chrome {
            name: "state",
            source: &self.source,
            tabs: &TABS,
            active: self.tab,
            crumbs: &crumbs,
            keys: &KEYS,
            status: Vec::new(),
            message: note,
        }
        .render(f, t);
        let [list_area, detail_area] = if body.width >= 100 {
            Layout::horizontal([Constraint::Percentage(45), Constraint::Percentage(55)]).areas(body)
        } else {
            Layout::vertical([Constraint::Percentage(45), Constraint::Percentage(55)]).areas(body)
        };
        let tab = self.tab;
        let p = self.stacks[tab]
            .last()
            .expect("a tab's stack is never empty");
        let (key, text) = self.detail(p);
        let scroll = p.scroll;
        let title = match &p.kind {
            Kind::Tasks(id) => format!("Tasks of change {id}"),
            Kind::Tree => "Tree".into(),
            _ => TABS[tab].to_string(),
        };
        match &mut self.stacks[tab]
            .last_mut()
            .expect("a tab's stack is never empty")
            .body
        {
            Body::List(l) => l.render(f, list_area, &title, t, true),
            Body::Tree(tv) => tv.render(f, list_area, t),
        }
        let head = if key.is_empty() {
            Line::from(Span::styled(" detail ", t.dim()))
        } else {
            Line::from(Span::styled(format!(" {key} "), t.bold()))
        };
        f.render_widget(
            Paragraph::new(text)
                .block(widgets::text_pane(head, t))
                .wrap(Wrap { trim: false })
                .scroll((scroll, 0)),
            detail_area,
        );
        if self.help {
            widgets::help(f, t, "state explorer keys", &HELP);
        }
    }

    fn key(&mut self, k: KeyEvent) -> Flow {
        if self.help {
            self.help = false;
            return Flow::Continue;
        }
        if self.filter_key(&k) {
            return Flow::Continue;
        }
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        match k.code {
            KeyCode::Char('d') if ctrl => self.top().scroll += 10,
            KeyCode::Char('u') if ctrl => {
                let p = self.top();
                p.scroll = p.scroll.saturating_sub(10);
            }
            KeyCode::Char('q') => return Flow::Quit(0),
            KeyCode::Char('?') => self.help = true,
            KeyCode::Tab => self.tab = (self.tab + 1) % TABS.len(),
            KeyCode::BackTab => self.tab = (self.tab + TABS.len() - 1) % TABS.len(),
            KeyCode::Char(c @ '1'..='5') => self.tab = c as usize - '1' as usize,
            KeyCode::Up | KeyCode::Char('k') => self.move_by(-1),
            KeyCode::Down | KeyCode::Char('j') => self.move_by(1),
            KeyCode::PageUp => self.move_by(-10),
            KeyCode::PageDown => self.move_by(10),
            KeyCode::Home | KeyCode::Char('g') => self.move_by(isize::MIN / 2),
            KeyCode::End | KeyCode::Char('G') => self.move_by(isize::MAX / 2),
            KeyCode::Enter => self.open(),
            KeyCode::Right | KeyCode::Left => {
                let st = &self.state;
                let open = k.code == KeyCode::Right;
                let p = self.stacks[self.tab]
                    .last_mut()
                    .expect("a tab's stack is never empty");
                match &mut p.body {
                    Body::Tree(tv) => tv.fold(st, Some(open)),
                    Body::List(_) if open => self.open(),
                    Body::List(_) => return self.back(),
                }
            }
            KeyCode::Esc | KeyCode::Backspace => return self.back(),
            _ => {}
        }
        Flow::Continue
    }
}

fn usage() -> u8 {
    eprintln!(
        "usage: idiot-helper ui state <file> [--view snaps|connections|changes|systems|tree] [--systems <file>] [--source <label>] [--redacted <n>]"
    );
    2
}

pub fn run(args: &[String]) -> u8 {
    let mut file = None;
    let mut view = "snaps".to_string();
    let mut source = String::new();
    let mut redacted = None;
    let mut beside = systems::Beside::default();
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--view" => match it.next().map(String::as_str) {
                Some(v @ ("snaps" | "connections" | "changes" | "systems" | "tree")) => {
                    view = v.into()
                }
                _ => return usage(),
            },
            "--systems" => match it.next().map(std::fs::read_to_string) {
                Some(Ok(t)) => beside = systems::parse_beside(&t),
                Some(Err(e)) => {
                    eprintln!("idiot-helper: --systems: {e}");
                    return 2;
                }
                None => return usage(),
            },
            "--source" => match it.next() {
                Some(s) => source = s.clone(),
                None => return usage(),
            },
            "--redacted" => match it.next().and_then(|n| n.parse::<usize>().ok()) {
                Some(n) => redacted = Some(n),
                None => return usage(),
            },
            f if file.is_none() && !f.starts_with('-') => file = Some(f.to_string()),
            _ => return usage(),
        }
    }
    let Some(file) = file else {
        return usage();
    };
    let state = match snapd_state::load(&file) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("idiot-helper: {file}: {e}");
            return 2;
        }
    };
    let label = match redacted {
        Some(n) if source.is_empty() => format!("{n} redacted"),
        Some(n) => format!("{source} · {n} redacted"),
        None => source,
    };
    let mut ex = Explorer::with_systems(state, Theme::from_env(), label, &view, beside);
    super::run_screen(&mut ex)
}

#[cfg(test)]
mod tests {
    use super::super::test::{keys, render, send, text};
    use super::*;
    use ratatui::style::Color;

    const FIXTURE: &str = include_str!("../testdata/state.json");

    fn ex() -> Explorer {
        Explorer::new(
            serde_json::from_str(FIXTURE).unwrap(),
            Theme { color: true },
            "state.json · 3 redacted".into(),
            "snaps",
        )
    }

    fn screen(e: &mut Explorer, w: u16, h: u16) -> String {
        text(&render(e, w, h))
    }

    fn list(e: &mut Explorer) -> &mut FilterList {
        match &mut e.top().body {
            Body::List(l) => l,
            Body::Tree(_) => panic!("not a list"),
        }
    }

    #[test]
    fn opens_on_snaps_with_chrome() {
        let mut e = ex();
        let s = screen(&mut e, 120, 40);
        assert!(s.contains("idiot state"), "{s}");
        assert!(s.contains("state.json · 3 redacted"), "{s}");
        assert!(
            s.contains("1 Snaps") && s.contains("4 Systems") && s.contains("5 Tree"),
            "{s}"
        );
        assert!(s.contains("pc-kernel"), "{s}");
    }

    #[test]
    fn kept_revisions() {
        let mut e = ex();
        assert!(list(&mut e).select_key("pc-kernel"));
        let s = screen(&mut e, 120, 40);
        assert!(s.contains("1801") && s.contains("1855"), "{s}");
        assert!(s.contains("* 1900") && s.contains("current"), "{s}");
        assert!(s.contains("Snaps › pc-kernel"), "{s}");
    }

    #[test]
    fn a_failed_change() {
        let mut e = ex();
        send(&mut e, &keys("3"));
        assert!(list(&mut e).select_key("7"));
        send(&mut e, &keys("\n"));
        assert_eq!(e.top().kind, Kind::Tasks("7".into()));
        let mut found = false;
        for _ in 0..10 {
            let s = screen(&mut e, 120, 40);
            if s.contains("ERROR") {
                found = true;
                assert!(s.contains("Changes › 7 › tasks ›"), "{s}");
                let buf = render(&mut e, 120, 40);
                assert!(
                    buf.content.iter().any(|c| c.fg == Color::Red),
                    "the ERROR line is highlighted"
                );
                break;
            }
            send(&mut e, &keys("j"));
        }
        assert!(found, "a task of change 7 shows an ERROR line");
    }

    #[test]
    fn back_from_tasks() {
        let mut e = ex();
        send(&mut e, &keys("3"));
        list(&mut e).select_key("7");
        send(&mut e, &keys("\n\x1b"));
        assert_eq!(e.top().kind, Kind::Changes);
        assert_eq!(list(&mut e).selected().unwrap().key, "7");
        assert_eq!(send(&mut e, &keys("\x1b")), Some(0));
    }

    #[test]
    fn back_to_where_you_were() {
        let mut e = ex();
        send(&mut e, &keys("3/refresh\n"));
        assert_eq!(list(&mut e).filter, "refresh");
        let key = list(&mut e).selected().unwrap().key.clone();
        send(&mut e, &keys("\n\x7f"));
        assert_eq!(e.top().kind, Kind::Changes);
        assert_eq!(list(&mut e).filter, "refresh");
        assert_eq!(list(&mut e).selected().unwrap().key, key);
        assert_eq!(
            send(&mut e, &keys("\x1b")),
            None,
            "Escape clears the filter"
        );
        assert_eq!(list(&mut e).filter, "");
        assert_eq!(send(&mut e, &keys("\x1b")), Some(0));
    }

    #[test]
    fn tree_at_a_snap() {
        let mut e = ex();
        list(&mut e).select_key("pc");
        send(&mut e, &keys("\n"));
        let s = screen(&mut e, 120, 40);
        assert!(s.contains("Snaps › pc › tree"), "{s}");
        match &e.top().body {
            Body::Tree(tv) => assert_eq!(tv.selected().unwrap().pointer, "/data/snaps/pc"),
            Body::List(_) => panic!("not the tree"),
        }
        assert!(
            s.contains("\"sequence\""),
            "the detail shows pc's JSON: {s}"
        );
    }

    #[test]
    fn raw_tree() {
        let mut e = ex();
        send(&mut e, &keys("5/snaps.pc.sequence"));
        let Body::Tree(tv) = &e.top().body else {
            panic!("not the tree")
        };
        assert!(tv.rows.iter().any(|n| n.path == "data.snaps.pc.sequence"));
        assert!(tv
            .rows
            .iter()
            .any(|n| n.path == "data.snaps.pc.sequence[0]"));
        for n in &tv.rows {
            assert!(
                n.path.contains("snaps.pc.sequence")
                    || "data.snaps.pc.sequence".starts_with(&n.path),
                "{} is neither a match nor a parent of one",
                n.path
            );
        }
    }

    #[test]
    fn tree_folds() {
        let mut e = ex();
        send(&mut e, &keys("5"));
        let rows = |e: &mut Explorer| match &e.top().body {
            Body::Tree(tv) => tv.rows.len(),
            Body::List(_) => 0,
        };
        let closed = rows(&mut e);
        send(&mut e, &[super::super::test::key(KeyCode::Right)]);
        assert!(rows(&mut e) > closed, "Right opens");
        send(&mut e, &[super::super::test::key(KeyCode::Left)]);
        assert_eq!(rows(&mut e), closed, "Left closes");
    }

    #[test]
    fn a_preseeded_image() {
        let mut v: Value = serde_json::from_str(FIXTURE).unwrap();
        v.as_object_mut().unwrap().remove("changes");
        let mut e = Explorer::new(v, Theme { color: true }, String::new(), "changes");
        let s = screen(&mut e, 80, 24);
        assert!(s.contains("(none)"), "{s}");
        assert_eq!(send(&mut e, &keys("j\n")), None, "stays open");
    }

    #[test]
    fn narrow_stacks_panes() {
        let mut e = ex();
        let s = screen(&mut e, 80, 24);
        let lines: Vec<&str> = s.lines().collect();
        let list_row = lines.iter().position(|l| l.contains("Snaps 6/6")).unwrap();
        let detail_row = lines.iter().position(|l| l.contains("╭ core24")).unwrap();
        assert!(
            lines[0].contains("1S") || lines[0].contains("1 Snaps"),
            "tabs fit at 80 columns: {s}"
        );
        assert!(
            detail_row > list_row,
            "detail below the list at 80 columns: {s}"
        );
    }

    #[test]
    fn too_small() {
        let mut e = ex();
        let s = screen(&mut e, 50, 12);
        assert!(s.contains("at least 60×16"), "{s}");
        assert!(!s.contains("pc-kernel"), "{s}");
    }

    #[test]
    fn no_colour() {
        let mut e = Explorer::new(
            serde_json::from_str(FIXTURE).unwrap(),
            Theme { color: false },
            String::new(),
            "snaps",
        );
        let buf = render(&mut e, 120, 40);
        assert!(buf
            .content
            .iter()
            .all(|c| c.fg == Color::Reset && c.bg == Color::Reset));
        assert!(buf
            .content
            .iter()
            .any(|c| c.modifier.contains(ratatui::style::Modifier::REVERSED)));
    }

    fn systems_ex() -> Explorer {
        Explorer::with_systems(
            serde_json::from_str(include_str!("../testdata/systems-state.json")).unwrap(),
            Theme { color: true },
            "booted.img".into(),
            "systems",
            systems::parse_beside(include_str!("../testdata/systems.txt")),
        )
    }

    #[test]
    fn keys_for_the_views() {
        let mut e = systems_ex();
        assert_eq!(e.top().kind, Kind::Systems);
        let s = screen(&mut e, 120, 40);
        assert!(s.contains("20241110") && s.contains("current"), "{s}");
        assert!(s.contains("not seeded"), "{s}");
        send(&mut e, &keys("5"));
        assert_eq!(e.top().kind, Kind::Tree);
        send(&mut e, &keys("4"));
        assert_eq!(e.top().kind, Kind::Systems);
    }

    #[test]
    fn tree_at_a_system() {
        let mut e = systems_ex();
        assert!(list(&mut e).select_key("20240603"));
        let s = screen(&mut e, 120, 40);
        assert!(
            s.contains("Install") && s.contains("derived by idiot"),
            "{s}"
        );
        send(&mut e, &keys("\n"));
        let Body::Tree(tv) = &e.top().body else {
            panic!("not the tree")
        };
        assert_eq!(tv.selected().unwrap().pointer, "/data/seeded-systems/1");
        // a system only in the seed has no entry to open
        send(&mut e, &keys("\x1b"));
        assert!(list(&mut e).select_key("20250101"));
        send(&mut e, &keys("\n"));
        assert_eq!(e.top().kind, Kind::Systems);
    }

    #[test]
    fn seed_not_read_note() {
        let mut e = Explorer::new(
            serde_json::from_str(include_str!("../testdata/systems-state.json")).unwrap(),
            Theme { color: true },
            "st.json".into(),
            "systems",
        );
        let s = screen(&mut e, 120, 40);
        assert!(s.contains("seed wasn't read"), "{s}");
    }

    #[test]
    fn help_and_quit() {
        let mut e = ex();
        send(&mut e, &keys("?"));
        assert!(screen(&mut e, 120, 40).contains("state explorer keys"));
        assert_eq!(send(&mut e, &keys("x")), None, "any key closes the help");
        assert_eq!(send(&mut e, &keys("2q")), Some(0));
    }

    /// `cargo test show_screens -- --ignored --nocapture` prints a few
    /// screens as text, for looking at the layout.
    #[test]
    #[ignore]
    fn show_screens() {
        let mut e = ex();
        list(&mut e).select_key("pc-kernel");
        println!("{}\n", screen(&mut e, 120, 30));
        send(&mut e, &keys("3"));
        list(&mut e).select_key("7");
        send(&mut e, &keys("\njj"));
        println!("{}\n", screen(&mut e, 80, 24));
        send(&mut e, &keys("5/sequence"));
        println!("{}", screen(&mut e, 100, 24));
    }
}
