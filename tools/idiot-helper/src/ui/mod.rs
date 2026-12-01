//! `ui`: idiot's full-screen terminal screens. Each one is a leaf, as fzf
//! is: the shell decides when to open it and what to do with what it
//! returns; the screen draws and edits.
//!
//! A screen draws on `/dev/tty` (never stdout, which stays the command's),
//! on the alternate screen in raw mode, and puts the terminal back as it
//! found it however it ends: normally, on Ctrl-C, SIGINT, SIGTERM or
//! SIGHUP, or on a panic. It needs at least [`MIN_W`]×[`MIN_H`] and a
//! terminal that isn't `TERM=dumb`; smaller while open, it shows only a
//! request for more room.
//!
//! `ui state <file> [--view v] [--source <label>] [--redacted <n>]`: the
//! state explorer (see [`state`]).
//! `ui draft <draft.json> --type <t> …`: the assertion draft sheet (see
//! [`draft`]).
//! `ui check-size`: exit 0 when a screen can open on this terminal.
//!
//! Exit status: 0 done, 1 cancelled (a screen that edits), 2 usage or an
//! unreadable input, 3 the terminal can't be used (the reason on stderr),
//! 129/130/143 SIGHUP/Ctrl-C or SIGINT/SIGTERM.

pub mod ansi;
mod draft;
mod state;
pub mod theme;
pub mod widgets;

use crossterm::cursor::{Hide, Show};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::{Frame, Terminal};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

pub const MIN_W: u16 = 60;
pub const MIN_H: u16 = 16;

const USAGE: &str = "usage: idiot-helper ui state <file> [--view snaps|connections|changes|tree] [--source <label>] [--redacted <n>]
       idiot-helper ui draft <draft.json> --type <type> --result <file> [options]
       idiot-helper ui check-size";

/// What a screen wants after a key.
#[derive(Debug, PartialEq, Eq)]
pub enum Flow {
    Continue,
    Quit(u8),
    /// Give the terminal back for a while: `Screen::suspended` runs with
    /// the terminal as the shell had it (an editor, say), then the screen
    /// comes back.
    Suspend,
}

/// A full-screen screen: drawn into a frame, driven by keys.
pub trait Screen {
    fn draw(&mut self, f: &mut Frame);
    fn key(&mut self, k: KeyEvent) -> Flow;
    /// Called between keys, about ten times a second (work in the
    /// background, a spinner).
    fn tick(&mut self) {}
    /// Run with the terminal given back (after `Flow::Suspend`).
    fn suspended(&mut self) {}
}

pub fn run(args: &[String]) -> u8 {
    match args.first().map(String::as_str) {
        Some("state") => state::run(&args[1..]),
        Some("draft") => draft::run(&args[1..]),
        Some("check-size") if args.len() == 1 => match usable() {
            Ok(()) => 0,
            Err(e) => {
                eprintln!("idiot-helper ui: {e}");
                3
            }
        },
        _ => {
            eprintln!("{USAGE}");
            2
        }
    }
}

/// Why this terminal can't hold a screen, as "needs …".
pub fn usable() -> Result<(), String> {
    if std::env::var("TERM").as_deref() == Ok("dumb") {
        return Err("needs a terminal that isn't TERM=dumb".into());
    }
    let (w, h) = crossterm::terminal::size()
        .map_err(|_| "needs a terminal (none is attached)".to_string())?;
    fits(w, h)
}

pub fn fits(w: u16, h: u16) -> Result<(), String> {
    if w < MIN_W || h < MIN_H {
        return Err(format!(
            "needs a terminal of at least {MIN_W}×{MIN_H} (this one is {w}×{h})"
        ));
    }
    Ok(())
}

/// Leave the alternate screen, show the cursor and end raw mode.
fn restore<W: Write>(w: &mut W) {
    let _ = execute!(w, Show, LeaveAlternateScreen);
    let _ = w.flush();
    let _ = disable_raw_mode();
}

/// Raw mode and the alternate screen for as long as it lives.
struct Guard<W: Write> {
    out: W,
}

impl<W: Write> Guard<W> {
    fn enter(mut out: W) -> std::io::Result<Self> {
        Self::setup(&mut out)?;
        Ok(Guard { out })
    }

    fn setup(out: &mut W) -> std::io::Result<()> {
        enable_raw_mode()?;
        if let Err(e) = execute!(out, EnterAlternateScreen, Hide) {
            let _ = disable_raw_mode();
            return Err(e);
        }
        Ok(())
    }

    /// The terminal as it was, until `resume`.
    fn suspend(&mut self) {
        restore(&mut self.out);
    }

    fn resume(&mut self) -> std::io::Result<()> {
        Self::setup(&mut self.out)
    }
}

impl<W: Write> Drop for Guard<W> {
    fn drop(&mut self) {
        restore(&mut self.out);
    }
}

fn tty() -> std::io::Result<File> {
    OpenOptions::new().read(true).write(true).open("/dev/tty")
}

/// Run `screen` on the terminal until it quits; its exit status.
pub fn run_screen<S: Screen>(screen: &mut S) -> u8 {
    if let Err(e) = usable() {
        eprintln!("idiot-helper ui: {e}");
        return 3;
    }
    let sig = Arc::new(AtomicUsize::new(0));
    for s in [
        signal_hook::consts::SIGINT,
        signal_hook::consts::SIGTERM,
        signal_hook::consts::SIGHUP,
    ] {
        let _ = signal_hook::flag::register_usize(s, Arc::clone(&sig), s as usize);
    }
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Ok(mut t) = tty() {
            restore(&mut t);
        }
        default_hook(info);
    }));
    let (Ok(draw_tty), Ok(guard_tty)) = (tty(), tty()) else {
        eprintln!("idiot-helper ui: needs a terminal (can't open /dev/tty)");
        return 3;
    };
    let mut guard = match Guard::enter(guard_tty) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("idiot-helper ui: can't set up the terminal: {e}");
            return 3;
        }
    };
    let mut term = match Terminal::new(CrosstermBackend::new(draw_tty)) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("idiot-helper ui: can't set up the terminal: {e}");
            return 3;
        }
    };
    loop {
        match sig.load(Ordering::Relaxed) {
            0 => {}
            s => return 128 + s as u8,
        }
        if let Err(e) = term.draw(|f| frame(screen, f)) {
            return lost(&e);
        }
        let ready = event::poll(Duration::from_millis(100));
        screen.tick();
        match ready {
            Ok(false) => continue,
            Ok(true) => {}
            Err(e) => return lost(&e),
        }
        match event::read() {
            Ok(Event::Key(k)) if k.kind != KeyEventKind::Release => match dispatch(screen, k) {
                Flow::Quit(code) => return code,
                Flow::Suspend => {
                    guard.suspend();
                    screen.suspended();
                    // a new terminal draws everything again (clear() would
                    // ask the terminal where its cursor is)
                    match guard
                        .resume()
                        .and_then(|()| tty())
                        .and_then(|t| Terminal::new(CrosstermBackend::new(t)))
                    {
                        Ok(t) => term = t,
                        Err(e) => return lost(&e),
                    }
                }
                Flow::Continue => {}
            },
            Ok(_) => {}
            Err(e) => return lost(&e),
        }
    }
}

/// Say the terminal can't be used any more; exit status 3.
fn lost(e: &std::io::Error) -> u8 {
    eprintln!("idiot-helper ui: lost the terminal: {e}");
    3
}

/// Draw `screen`, or only the request for more room.
pub fn frame<S: Screen>(screen: &mut S, f: &mut Frame) {
    let a = f.area();
    if fits(a.width, a.height).is_err() {
        widgets::too_small(f, theme::Theme::from_env());
    } else {
        screen.draw(f);
    }
}

/// The keys every screen shares, then the screen's own.
pub fn dispatch<S: Screen>(screen: &mut S, k: KeyEvent) -> Flow {
    if k.code == KeyCode::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL) {
        return Flow::Quit(130);
    }
    screen.key(k)
}

#[cfg(test)]
pub mod test {
    //! Drive a screen without a terminal: draw into a TestBackend, send keys.
    use super::*;
    use ratatui::backend::TestBackend;
    use ratatui::buffer::Buffer;

    pub fn key(c: KeyCode) -> KeyEvent {
        KeyEvent::new(c, KeyModifiers::NONE)
    }

    /// Keys from a string: each char is a key, `\n` Enter, `\x1b` Escape,
    /// `\x7f` Backspace, `\t` Tab.
    pub fn keys(s: &str) -> Vec<KeyEvent> {
        s.chars()
            .map(|c| {
                key(match c {
                    '\n' => KeyCode::Enter,
                    '\x1b' => KeyCode::Esc,
                    '\x7f' => KeyCode::Backspace,
                    '\t' => KeyCode::Tab,
                    c => KeyCode::Char(c),
                })
            })
            .collect()
    }

    pub fn render<S: Screen>(screen: &mut S, w: u16, h: u16) -> Buffer {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| frame(screen, f)).unwrap();
        t.backend().buffer().clone()
    }

    /// The buffer's text, one line per row, trailing spaces trimmed.
    pub fn text(b: &Buffer) -> String {
        let w = b.area.width as usize;
        b.content
            .chunks(w)
            .map(|row| {
                row.iter()
                    .map(|c| c.symbol())
                    .collect::<String>()
                    .trim_end()
                    .to_string()
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Send `ks` one by one; the first Quit, if any.
    pub fn send<S: Screen>(screen: &mut S, ks: &[KeyEvent]) -> Option<u8> {
        for k in ks {
            if let Flow::Quit(c) = dispatch(screen, *k) {
                return Some(c);
            }
        }
        None
    }

    #[test]
    fn guard_restores_on_drop() {
        let mut out = Vec::new();
        {
            let g = Guard { out: &mut out };
            drop(g);
        }
        let s = String::from_utf8_lossy(&out);
        assert!(
            s.contains("\x1b[?1049l"),
            "leaves the alternate screen: {s:?}"
        );
        assert!(s.contains("\x1b[?25h"), "shows the cursor: {s:?}");
    }

    #[test]
    fn size_limits() {
        assert!(fits(60, 16).is_ok());
        let e = fits(50, 12).unwrap_err();
        assert!(e.contains("60×16") && e.contains("50×12"), "{e}");
    }
}
