//! The pieces every screen shares: the top line (screen, source, tabs),
//! the bottom line (breadcrumb, keys), a filterable list that keeps its
//! selection, the `?` overlay and the "terminal too small" line.

use crate::theme::Theme;
use crate::{MIN_H, MIN_W};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::layout::{Alignment, Constraint, Layout, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, BorderType, Clear, List, ListItem, ListState, Padding, Paragraph};
use ratatui::Frame;

/// The top and bottom lines around a screen's body.
pub struct Chrome<'a> {
    pub name: &'a str,
    pub source: &'a str,
    pub tabs: &'a [&'a str],
    pub active: usize,
    pub crumbs: &'a [String],
    pub keys: &'a [(&'a str, &'a str)],
    /// Shown at the right of the top line when there are no tabs.
    pub status: Vec<Span<'a>>,
    /// Shown in place of the breadcrumb (a message for the user).
    pub message: Option<Span<'a>>,
}

impl Chrome<'_> {
    /// Draw the two lines; the area between them.
    pub fn render(&self, f: &mut Frame, t: Theme) -> Rect {
        let [top, body, bottom] = Layout::vertical([
            Constraint::Length(1),
            Constraint::Min(1),
            Constraint::Length(1),
        ])
        .areas(f.area());

        // top: " idiot state " source … tabs; short of room, the source
        // goes first, then the tabs shrink to their numbers and initials
        let tabs = |short: bool| -> Vec<Span> {
            self.tabs
                .iter()
                .enumerate()
                .map(|(i, name)| {
                    let label = if short {
                        format!(" {}{} ", i + 1, name.chars().next().unwrap_or(' '))
                    } else {
                        format!(" {} {} ", i + 1, name)
                    };
                    let style = if i == self.active {
                        t.tab_active()
                    } else {
                        t.dim()
                    };
                    Span::styled(label, style)
                })
                .collect()
        };
        let name = Span::styled(format!(" idiot {} ", self.name), t.tab_active());
        let source = Span::styled(format!(" {}", self.source), t.dim());
        let width = |s: &[Span]| s.iter().map(|s| s.width()).sum::<usize>();
        let room = top.width as usize;
        let mut spans = vec![name.clone(), source.clone()];
        let mut right = if self.tabs.is_empty() {
            let mut r = self.status.clone();
            r.push(Span::raw(" "));
            r
        } else {
            tabs(false)
        };
        if width(&spans) + width(&right) + 1 > room {
            spans = vec![name.clone()];
        }
        if !self.tabs.is_empty() && width(&spans) + width(&right) + 1 > room {
            right = tabs(true);
        }
        let gap = room.saturating_sub(width(&spans) + width(&right));
        if gap > 0 {
            spans.push(Span::raw(" ".repeat(gap)));
            spans.extend(right);
        }
        f.render_widget(Paragraph::new(Line::from(spans)), top);

        // bottom: breadcrumb … keys (as many as fit)
        let mut crumb: Vec<Span> = vec![Span::raw(" ")];
        if let Some(m) = &self.message {
            crumb.push(m.clone());
        }
        for (i, c) in self.crumbs.iter().enumerate() {
            if i > 0 {
                crumb.push(Span::styled(" › ", t.dim()));
            }
            let last = i + 1 == self.crumbs.len();
            crumb.push(Span::styled(
                c.clone(),
                if last {
                    t.accent().patch(t.bold())
                } else {
                    t.accent()
                },
            ));
        }
        let crumb_w: usize = crumb.iter().map(|s| s.width()).sum();
        let room = (bottom.width as usize).saturating_sub(crumb_w + 2);
        let mut keys: Vec<Span> = Vec::new();
        let mut used = 0;
        for (k, what) in self.keys {
            let w = k.chars().count() + what.chars().count() + 3;
            if used + w > room {
                break;
            }
            used += w;
            keys.push(Span::styled(k.to_string(), t.bold()));
            keys.push(Span::styled(format!(" {what}  "), t.dim()));
        }
        let gap = (bottom.width as usize).saturating_sub(crumb_w + used);
        let mut spans = crumb;
        spans.push(Span::raw(" ".repeat(gap)));
        spans.extend(keys);
        f.render_widget(Paragraph::new(Line::from(spans)), bottom);
        body
    }
}

/// A rounded pane titled `title`, its border bright when focused.
pub fn pane(title: Line<'static>, t: Theme, focused: bool) -> Block<'static> {
    Block::bordered()
        .border_type(BorderType::Rounded)
        .border_style(t.border(focused))
        .title(title)
}

/// A pane for text, with a column of room inside its border.
pub fn text_pane(title: Line<'static>, t: Theme) -> Block<'static> {
    pane(title, t, false).padding(Padding::horizontal(1))
}

/// What a sheet shows for an optional value that isn't set.
pub const UNSET: &str = "–";

/// A section's row in a sheet: its title, then a rule to `width` that
/// carries `note` (the columns of the rows below), so sections read apart
/// without blank rows.
pub fn section(title: &str, note: &str, width: usize, t: Theme) -> Vec<Span<'static>> {
    let mut spans = vec![Span::styled(title.to_string(), t.heading())];
    let mut used = title.chars().count() + 1;
    spans.push(Span::raw(" "));
    if !note.is_empty() {
        spans.push(Span::styled("── ", t.dim()));
        spans.push(Span::styled(format!("{note} "), t.dim()));
        used += note.chars().count() + 4;
    }
    spans.push(Span::styled(
        "─".repeat(width.saturating_sub(used)),
        t.dim(),
    ));
    spans
}

/// One row of a list: its key (what Enter opens), how it is shown, and its
/// text for filtering.
#[derive(Clone, Debug)]
pub struct Item {
    pub key: String,
    pub line: Line<'static>,
    pub text: String,
}

/// A list the user can filter (`/`), keeping its selection by key.
#[derive(Clone, Debug)]
pub struct FilterList {
    items: Vec<Item>,
    shown: Vec<usize>,
    pub filter: String,
    pub editing: bool,
    pub state: ListState,
}

impl FilterList {
    pub fn new(items: Vec<Item>) -> Self {
        let mut l = FilterList {
            shown: (0..items.len()).collect(),
            items,
            filter: String::new(),
            editing: false,
            state: ListState::default(),
        };
        l.state
            .select(if l.shown.is_empty() { None } else { Some(0) });
        l
    }

    pub fn selected(&self) -> Option<&Item> {
        self.state
            .selected()
            .and_then(|i| self.shown.get(i))
            .map(|&i| &self.items[i])
    }

    /// Select the row whose key is `key`, if shown.
    pub fn select_key(&mut self, key: &str) -> bool {
        match self.shown.iter().position(|&i| self.items[i].key == key) {
            Some(p) => {
                self.state.select(Some(p));
                true
            }
            None => false,
        }
    }

    pub fn set_filter(&mut self, filter: &str) {
        let keep = self.selected().map(|i| i.key.clone());
        self.filter = filter.to_string();
        let needle = filter.to_lowercase();
        self.shown = (0..self.items.len())
            .filter(|&i| needle.is_empty() || self.items[i].text.to_lowercase().contains(&needle))
            .collect();
        let found = keep.is_some_and(|k| self.select_key(&k));
        if !found {
            self.state
                .select(if self.shown.is_empty() { None } else { Some(0) });
        }
    }

    /// Move by `d` rows, staying within the list.
    pub fn move_by(&mut self, d: isize) {
        if self.shown.is_empty() {
            return;
        }
        let cur = self.state.selected().unwrap_or(0) as isize;
        let last = self.shown.len() as isize - 1;
        self.state.select(Some((cur + d).clamp(0, last) as usize));
    }

    pub fn render(&mut self, f: &mut Frame, area: Rect, title: &str, t: Theme, focused: bool) {
        let mut head = vec![Span::styled(format!(" {title} "), t.bold())];
        head.push(Span::styled(
            format!("{}/{} ", self.shown.len(), self.items.len()),
            t.dim(),
        ));
        if self.editing || !self.filter.is_empty() {
            head.push(Span::styled("/", t.accent()));
            head.push(Span::styled(self.filter.clone(), t.bold()));
            if self.editing {
                head.push(Span::styled("▏", t.accent()));
            }
            head.push(Span::raw(" "));
        }
        let rows: Vec<ListItem> = if self.shown.is_empty() {
            vec![ListItem::new(Line::styled(
                if self.items.is_empty() {
                    "(none)"
                } else {
                    "(no match)"
                },
                t.dim(),
            ))]
        } else {
            self.shown
                .iter()
                .map(|&i| ListItem::new(self.items[i].line.clone()))
                .collect()
        };
        let list = List::new(rows)
            .block(pane(Line::from(head), t, focused))
            .highlight_style(t.selected())
            .highlight_symbol("› ");
        f.render_stateful_widget(list, area, &mut self.state);
    }
}

/// Handle a key for a list's filter. True when the key was the filter's.
pub fn filter_key(l: &mut FilterList, k: &crossterm::event::KeyEvent) -> bool {
    use crossterm::event::KeyCode;
    if !l.editing {
        if k.code == KeyCode::Char('/') {
            l.editing = true;
            return true;
        }
        return false;
    }
    match k.code {
        KeyCode::Esc => {
            l.editing = false;
            l.set_filter("");
        }
        KeyCode::Enter | KeyCode::Down | KeyCode::Up => l.editing = false,
        KeyCode::Backspace => {
            let mut s = l.filter.clone();
            if s.pop().is_none() {
                l.editing = false;
            }
            l.set_filter(&s);
        }
        KeyCode::Char(c) => {
            let s = format!("{}{c}", l.filter);
            l.set_filter(&s);
        }
        _ => {}
    }
    true
}

/// Just the request for a larger terminal.
pub fn too_small(f: &mut Frame, t: Theme) {
    let a = f.area();
    let msg = format!(
        "Make the terminal at least {MIN_W}×{MIN_H} (now {}×{})",
        a.width, a.height
    );
    let y = a.height / 2;
    f.render_widget(
        Paragraph::new(Line::styled(msg, t.warning()))
            .alignment(Alignment::Center)
            .wrap(ratatui::widgets::Wrap { trim: true }),
        Rect::new(
            a.x,
            a.y + y.min(a.height.saturating_sub(1)),
            a.width,
            a.height - y,
        ),
    );
}

/// The `?` overlay: every key of the screen, in a centred pane.
pub fn help(f: &mut Frame, t: Theme, title: &str, keys: &[(&str, &str)]) {
    let a = f.area();
    let kw = keys
        .iter()
        .map(|(k, _)| k.chars().count())
        .max()
        .unwrap_or(0);
    let lines: Vec<Line> = keys
        .iter()
        .map(|(k, what)| {
            Line::from(vec![
                Span::styled(format!(" {k:<kw$}  "), t.accent().patch(t.bold())),
                Span::raw(what.to_string()),
            ])
        })
        .collect();
    let w = (lines.iter().map(|l| l.width()).max().unwrap_or(0) as u16 + 4).min(a.width);
    let h = (lines.len() as u16 + 2).min(a.height);
    let r = Rect::new(a.x + (a.width - w) / 2, a.y + (a.height - h) / 2, w, h);
    f.render_widget(Clear, r);
    let title = Line::from(vec![
        Span::styled(format!(" {title} "), t.bold()),
        Span::styled("any key closes ", t.dim()),
    ]);
    f.render_widget(Paragraph::new(lines).block(pane(title, t, true)), r);
}

/// A value edited in place: shown selected at first (typing replaces it),
/// then with a cursor. Ctrl-U clears it.
#[derive(Clone, Debug)]
pub struct Input {
    s: Vec<char>,
    cur: usize,
    /// The value is selected: typing replaces it.
    fresh: bool,
}

impl Input {
    pub fn new(v: &str) -> Self {
        let s: Vec<char> = v.chars().collect();
        Input {
            cur: s.len(),
            s,
            fresh: true,
        }
    }

    pub fn text(&self) -> String {
        self.s.iter().collect()
    }

    pub fn key(&mut self, k: &KeyEvent) {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        match k.code {
            KeyCode::Char('u') if ctrl => {
                self.s.clear();
                self.cur = 0;
            }
            KeyCode::Char(c) if !ctrl => {
                if self.fresh {
                    self.s.clear();
                    self.cur = 0;
                }
                self.s.insert(self.cur, c);
                self.cur += 1;
            }
            KeyCode::Backspace => {
                if self.fresh {
                    self.s.clear();
                    self.cur = 0;
                } else if self.cur > 0 {
                    self.cur -= 1;
                    self.s.remove(self.cur);
                }
            }
            KeyCode::Delete if self.cur < self.s.len() => {
                self.s.remove(self.cur);
            }
            KeyCode::Left => self.cur = self.cur.saturating_sub(1),
            KeyCode::Right => self.cur = (self.cur + 1).min(self.s.len()),
            KeyCode::Home => self.cur = 0,
            KeyCode::End => self.cur = self.s.len(),
            _ => return,
        }
        self.fresh = false;
    }

    pub fn spans(&self, t: Theme) -> Vec<Span<'static>> {
        if self.fresh {
            return vec![
                Span::styled(self.text(), t.selected()),
                Span::styled(" ", t.selected()),
            ];
        }
        let before: String = self.s[..self.cur].iter().collect();
        let at: String = self.s.get(self.cur).map_or(" ".into(), |c| c.to_string());
        let after: String = self.s.get(self.cur + 1..).unwrap_or(&[]).iter().collect();
        vec![
            Span::styled(before, t.bold()),
            Span::styled(at, t.selected()),
            Span::styled(after, t.bold()),
        ]
    }
}
