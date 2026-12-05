//! What idiot-helper's sheets share: a store list loaded in the
//! background ([`Load`]) and a menu of choices ([`Menu`]).

use super::widgets::{FilterList, Item};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use std::collections::BTreeSet;
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{channel, Receiver};
use std::time::Instant;

/// A store list being fetched by a shell command, in the background.
pub struct Load {
    child: Child,
    rx: Receiver<Result<String, String>>,
    started: Instant,
}

impl Load {
    pub fn start(cmd: &str, extra: &[&str]) -> Result<Load, String> {
        let mut child = Command::new("sh")
            .arg("-c")
            .arg(format!("{cmd} \"$@\""))
            .arg("sh")
            .args(extra)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| format!("can't run it: {e}"))?;
        let (mut out, mut err) = (child.stdout.take(), child.stderr.take());
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let mut o = String::new();
            let mut e = String::new();
            if let Some(out) = out.as_mut() {
                let _ = out.read_to_string(&mut o);
            }
            if let Some(err) = err.as_mut() {
                let _ = err.read_to_string(&mut e);
            }
            let _ = tx.send(if o.trim().is_empty() && !e.trim().is_empty() {
                Err(e.lines().last().unwrap_or("").trim().to_string())
            } else {
                Ok(o)
            });
        });
        Ok(Load {
            child,
            rx,
            started: Instant::now(),
        })
    }

    /// The output once the command is done.
    pub fn poll(&mut self) -> Option<Result<String, String>> {
        let r = self.rx.try_recv().ok()?;
        let st = self.child.wait();
        Some(match (r, st) {
            (Ok(o), Ok(s)) if s.success() || !o.trim().is_empty() => Ok(o),
            (Ok(_), Ok(s)) => Err(format!("it failed (exit {})", s.code().unwrap_or(-1))),
            (Err(e), _) => Err(e),
            (_, Err(e)) => Err(e.to_string()),
        })
    }

    pub fn cancel(mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    pub fn spinner(&self) -> char {
        const FRAMES: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
        FRAMES[(self.started.elapsed().as_millis() / 100) as usize % FRAMES.len()]
    }
}

/// The entries of a sheet's lists that are unfolded into their keys, by
/// path (`customization.fstab.0`).
#[derive(Default)]
pub struct Fold(BTreeSet<String>);

impl Fold {
    pub fn is_open(&self, at: &str) -> bool {
        self.0.contains(at)
    }

    pub fn open(&mut self, at: &str) {
        self.0.insert(at.to_string());
    }

    pub fn close(&mut self, at: &str) {
        self.0.remove(at);
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    /// The entry at `at` left its list: it is closed, and the entries
    /// after it are each one place up.
    pub fn removed(&mut self, at: &str) {
        self.0.remove(at);
        let Some((list, i)) = at
            .rsplit_once('.')
            .and_then(|(l, i)| Some((l, i.parse::<usize>().ok()?)))
        else {
            return;
        };
        for p in std::mem::take(&mut self.0) {
            let index = p
                .strip_prefix(list)
                .and_then(|r| r.strip_prefix('.'))
                .and_then(|r| r.parse::<usize>().ok());
            match index {
                Some(j) if j > i => self.0.insert(format!("{list}.{}", j - 1)),
                _ => self.0.insert(p),
            };
        }
    }
}

/// A filtered list of choices, opened for a purpose the screen names.
pub struct Menu<P> {
    pub title: String,
    pub purpose: P,
    /// (key, label) of each choice.
    pub choices: Vec<(String, String)>,
    /// A typed value is a choice too (a snap or a model name).
    pub typed: bool,
    /// Several can be chosen (Space), with these chosen.
    pub chosen: Option<BTreeSet<String>>,
    pub list: FilterList,
    pub load: Option<Load>,
    /// What loading said when it failed.
    pub note: Option<String>,
}

impl<P> Menu<P> {
    pub fn new(title: &str, purpose: P, choices: Vec<(String, String)>) -> Menu<P> {
        let mut m = Menu {
            title: title.into(),
            purpose,
            choices,
            typed: false,
            chosen: None,
            list: FilterList::new(Vec::new()),
            load: None,
            note: None,
        };
        m.rebuild();
        m
    }

    pub fn rebuild(&mut self) {
        let filter = self.list.filter.clone();
        let keep = self.list.selected().map(|i| i.key.clone());
        let mut items = Vec::new();
        let q = filter.trim();
        if self.typed && !q.is_empty() && !self.choices.iter().any(|(k, _)| k == q) {
            items.push(Item {
                key: q.to_string(),
                line: Line::from(vec![
                    Span::raw(q.to_string()),
                    Span::styled(
                        "  (as typed)",
                        Style::new().add_modifier(ratatui::style::Modifier::DIM),
                    ),
                ]),
                text: q.to_string(),
            });
        }
        for (k, label) in &self.choices {
            let mark = match &self.chosen {
                Some(c) if c.contains(k) => "[x] ",
                Some(_) => "[ ] ",
                None => "",
            };
            // a key starting with ! or ? is shown dim: there, but not to choose
            let line = if k.starts_with('!') || k.starts_with('?') {
                Line::styled(
                    format!("{mark}{label}"),
                    Style::new().add_modifier(ratatui::style::Modifier::DIM),
                )
            } else {
                Line::from(format!("{mark}{label}"))
            };
            items.push(Item {
                key: k.clone(),
                line,
                text: label.clone(),
            });
        }
        self.list = FilterList::new(items);
        self.list.editing = true;
        self.list.set_filter(&filter);
        if let Some(k) = keep {
            self.list.select_key(&k);
        }
    }

    pub fn select(&mut self, key: &str) {
        self.list.select_key(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fold_follows_its_entry_when_one_before_it_leaves() {
        let mut f = Fold::default();
        f.open("fstab.0");
        f.open("fstab.2");
        f.open("artifacts.manifest");
        f.removed("fstab.1");
        assert!(f.is_open("fstab.0") && f.is_open("fstab.1") && !f.is_open("fstab.2"));
        f.removed("fstab.0");
        assert!(f.is_open("fstab.0") && !f.is_open("fstab.1"));
        f.removed("artifacts.manifest");
        assert!(!f.is_open("artifacts.manifest"));
        f.close("fstab.0");
        assert!(!f.is_open("fstab.0"));
    }
}
