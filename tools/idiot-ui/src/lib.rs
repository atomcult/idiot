//! idiot's terminal UI layer, shared by its helpers: the theme, the SGR
//! conversion, the widgets, and the terminal handling for full-screen
//! screens. Each screen is a leaf, as fzf is: the shell decides when to
//! open it and what to do with what it returns; the screen draws and
//! edits. The screens themselves live in the binaries (idiot-helper's
//! explorer and draft sheet, idiot-store's login).
//!
//! A screen draws on `/dev/tty` (never stdout, which stays the command's),
//! on the alternate screen in raw mode, and puts the terminal back as it
//! found it however it ends: normally, on Ctrl-C, SIGINT, SIGTERM or
//! SIGHUP, or on a panic. It needs at least [`MIN_W`]×[`MIN_H`] and a
//! terminal that isn't `TERM=dumb`; smaller while open, it shows only a
//! request for more room.
//!
//! [`run_screen`]'s status: what the screen quits with (0 done, 1
//! cancelled), 3 the terminal can't be used (the reason on stderr),
//! 129/130/143 SIGHUP/Ctrl-C or SIGINT/SIGTERM.

pub mod ansi;
pub mod theme;
pub mod widgets;

use crossterm::cursor::{Hide, Show};
use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    disable_raw_mode, enable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen,
};
use ratatui::backend::CrosstermBackend;
use ratatui::{Frame, Terminal, TerminalOptions, Viewport};
use std::fs::{File, OpenOptions};
use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// `s` as it may be printed for a person to read: each control character
/// (C0, DEL and C1) as visible text (`\x1b` for ESC), tab and newline as
/// they are. Text from a file or the store goes through this before it
/// reaches the terminal, so it can't move the cursor, recolour, retitle or
/// overwrite what idiot printed. Never for byte-exact output.
pub fn show_controls(s: &str) -> String {
    if !s.chars().any(|c| c.is_control() && c != '\t' && c != '\n') {
        return s.to_string();
    }
    let mut out = String::with_capacity(s.len() + 8);
    for c in s.chars() {
        if c.is_control() && c != '\t' && c != '\n' {
            out.push_str(&format!("\\x{:02x}", c as u32));
        } else {
            out.push(c);
        }
    }
    out
}

static PREFIX: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();

/// What the layer's messages on stderr start with (`idiot-helper ui`,
/// which the shell reads); set once, by the binary.
pub fn set_prefix(p: &'static str) {
    let _ = PREFIX.set(p);
}

fn prefix() -> &'static str {
    PREFIX.get().copied().unwrap_or("idiot-ui")
}

pub const MIN_W: u16 = 60;
pub const MIN_H: u16 = 16;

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
    /// background, a spinner); it may end the screen, as a key can.
    fn tick(&mut self) -> Flow {
        Flow::Continue
    }
    /// Run with the terminal given back (after `Flow::Suspend`).
    fn suspended(&mut self) {}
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
        eprintln!("{}: {e}", prefix());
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
        eprintln!("{}: needs a terminal (can't open /dev/tty)", prefix());
        return 3;
    };
    let mut guard = match Guard::enter(guard_tty) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("{}: can't set up the terminal: {e}", prefix());
            return 3;
        }
    };
    let mut term = match Terminal::new(CrosstermBackend::new(draw_tty)) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{}: can't set up the terminal: {e}", prefix());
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
        if let Flow::Quit(code) = screen.tick() {
            return code;
        }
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
    eprintln!("{}: lost the terminal: {e}", prefix());
    3
}

/// Why this terminal can't hold an inline card `height` lines tall, as
/// "needs …": a terminal (not `TERM=dumb`) at least [`MIN_W`] wide and
/// four lines taller than the card, that says where its cursor is (the
/// inline viewport needs to know; under `script` writing to a file,
/// nothing answers).
pub fn card_usable(height: u16) -> Result<(), String> {
    if std::env::var("TERM").as_deref() == Ok("dumb") {
        return Err("needs a terminal that isn't TERM=dumb".into());
    }
    if tty().is_err() {
        return Err("needs a terminal (can't open /dev/tty)".into());
    }
    let (w, h) = crossterm::terminal::size()
        .map_err(|_| "needs a terminal (none is attached)".to_string())?;
    card_fits(w, h, height)?;
    crossterm::cursor::position()
        .map(|_| ())
        .map_err(|_| "needs a terminal that says where its cursor is".to_string())
}

pub fn card_fits(w: u16, h: u16, height: u16) -> Result<(), String> {
    let need = height.saturating_add(4);
    if w < MIN_W || h < need {
        return Err(format!(
            "needs a terminal of at least {MIN_W}×{need} (this one is {w}×{h})"
        ));
    }
    Ok(())
}

/// Show the cursor and end raw mode (an inline card's terminal: no
/// alternate screen to leave).
fn restore_inline<W: Write>(w: &mut W) {
    let _ = execute!(w, Show);
    let _ = w.flush();
    let _ = disable_raw_mode();
}

/// Raw mode, cursor hidden, for as long as an inline card lives.
struct InlineGuard<W: Write> {
    out: W,
}

impl<W: Write> InlineGuard<W> {
    fn enter(mut out: W) -> std::io::Result<Self> {
        enable_raw_mode()?;
        if let Err(e) = execute!(out, Hide) {
            let _ = disable_raw_mode();
            return Err(e);
        }
        Ok(InlineGuard { out })
    }
}

impl<W: Write> Drop for InlineGuard<W> {
    fn drop(&mut self) {
        restore_inline(&mut self.out);
    }
}

/// Run `card` as an inline card `height` lines tall, drawn at the cursor
/// on `/dev/tty`, until it quits: its last frame stays where it is, with
/// the cursor on the line below. The status as [`run_screen`]'s.
pub fn run_card<S: Screen>(card: &mut S, height: u16) -> u8 {
    if let Err(e) = card_usable(height) {
        eprintln!("{}: {e}", prefix());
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
            let _ = t.write_all(b"\r\n");
            restore_inline(&mut t);
        }
        default_hook(info);
    }));
    let (Ok(draw_tty), Ok(guard_tty)) = (tty(), tty()) else {
        eprintln!("{}: needs a terminal (can't open /dev/tty)", prefix());
        return 3;
    };
    let _guard = match InlineGuard::enter(guard_tty) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("{}: can't set up the terminal: {e}", prefix());
            return 3;
        }
    };
    let mut term = match Terminal::with_options(
        CrosstermBackend::new(draw_tty),
        TerminalOptions {
            viewport: Viewport::Inline(height),
        },
    ) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("{}: can't set up the terminal: {e}", prefix());
            return 3;
        }
    };
    let code = loop {
        match sig.load(Ordering::Relaxed) {
            0 => {}
            s => break 128 + s as u8,
        }
        if let Err(e) = term.draw(|f| card.draw(f)) {
            return lost(&e);
        }
        let ready = event::poll(Duration::from_millis(100));
        if let Flow::Quit(code) = card.tick() {
            break code;
        }
        match ready {
            Ok(false) => continue,
            Ok(true) => {}
            Err(e) => return lost(&e),
        }
        match event::read() {
            Ok(Event::Key(k)) if k.kind != KeyEventKind::Release => {
                if let Flow::Quit(code) = dispatch(card, k) {
                    break code;
                }
            }
            Ok(_) => {}
            Err(e) => return lost(&e),
        }
    };
    // the last frame, then the cursor under it
    let _ = term.draw(|f| card.draw(f));
    let below = term.get_frame().area().bottom();
    let _ = term.set_cursor_position((0, below.saturating_sub(1)));
    let _ = execute!(term.backend_mut(), Show);
    let _ = term.backend_mut().write_all(b"\r\n");
    let _ = term.backend_mut().flush();
    code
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

/// Ctrl-N/Ctrl-P and Alt-J/Alt-K as Down and Up. Plain j and k only move
/// where nothing takes text; these move everywhere the arrows do (lists,
/// menus, a filter being typed, a card's fields), in every screen.
pub fn nav_key(k: KeyEvent) -> KeyEvent {
    let ctrl = k.modifiers == KeyModifiers::CONTROL;
    let alt = k.modifiers == KeyModifiers::ALT;
    let code = match k.code {
        KeyCode::Char('n') if ctrl => KeyCode::Down,
        KeyCode::Char('p') if ctrl => KeyCode::Up,
        KeyCode::Char('j') if alt => KeyCode::Down,
        KeyCode::Char('k') if alt => KeyCode::Up,
        _ => return k,
    };
    KeyEvent::new(code, KeyModifiers::NONE)
}

/// The keys every screen shares, then the screen's own.
pub fn dispatch<S: Screen>(screen: &mut S, k: KeyEvent) -> Flow {
    if k.code == KeyCode::Char('c') && k.modifiers.contains(KeyModifiers::CONTROL) {
        return Flow::Quit(130);
    }
    screen.key(nav_key(k))
}

#[cfg(test)]
mod show_controls_tests {
    use super::show_controls;

    #[test]
    fn controls_become_text() {
        assert_eq!(show_controls("a\x1b[2Jb"), "a\\x1b[2Jb");
        assert_eq!(show_controls("t\x07\x7f"), "t\\x07\\x7f");
        // C1 (CSI as one character)
        assert_eq!(show_controls("x\u{9b}31m"), "x\\x9b31m");
        assert_eq!(show_controls("\r"), "\\x0d");
    }

    #[test]
    fn text_stays() {
        assert_eq!(show_controls("tab\there\nline"), "tab\there\nline");
        assert_eq!(show_controls("naïve — 日本語"), "naïve — 日本語");
        assert_eq!(show_controls(""), "");
    }

    /// The full-screen screens draw cells, not a byte stream: a control
    /// character in text they are given never becomes one on the terminal.
    #[test]
    fn a_screen_draws_no_control_character() {
        use ratatui::backend::TestBackend;
        use ratatui::widgets::Paragraph;
        use ratatui::Terminal;
        let mut t = Terminal::new(TestBackend::new(30, 2)).unwrap();
        t.draw(|f| f.render_widget(Paragraph::new("a\x1b[2Jb\x07c\u{9b}d"), f.area()))
            .unwrap();
        let drawn: String = t
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|c| c.symbol())
            .collect();
        assert!(!drawn.chars().any(char::is_control), "{drawn:?}");
        assert!(drawn.contains("[2Jb"));
    }
}

#[cfg(any(test, feature = "test-util"))]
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

    /// Draw `card` into a TestBackend of its own size (no full-screen size
    /// check: a card is shorter than a screen).
    pub fn render_card<S: Screen>(card: &mut S, w: u16, h: u16) -> Buffer {
        let mut t = Terminal::new(TestBackend::new(w, h)).unwrap();
        t.draw(|f| card.draw(f)).unwrap();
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
    fn ctrl_n_p_and_alt_j_k_are_the_arrows() {
        let k = |c, m| nav_key(KeyEvent::new(KeyCode::Char(c), m));
        assert_eq!(k('n', KeyModifiers::CONTROL), key(KeyCode::Down));
        assert_eq!(k('p', KeyModifiers::CONTROL), key(KeyCode::Up));
        assert_eq!(k('j', KeyModifiers::ALT), key(KeyCode::Down));
        assert_eq!(k('k', KeyModifiers::ALT), key(KeyCode::Up));
        // plain letters are text, and other chords are left alone
        assert_eq!(k('j', KeyModifiers::NONE).code, KeyCode::Char('j'));
        assert_eq!(k('n', KeyModifiers::ALT).code, KeyCode::Char('n'));
        assert_eq!(k('u', KeyModifiers::CONTROL).code, KeyCode::Char('u'));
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
    fn card_size_limits() {
        assert!(card_fits(60, 18, 14).is_ok());
        let e = card_fits(80, 16, 14).unwrap_err();
        assert!(e.contains("60×18") && e.contains("80×16"), "{e}");
        assert!(card_fits(59, 40, 14).is_err());
    }

    #[test]
    fn inline_guard_restores_without_leaving_a_screen() {
        let mut out = Vec::new();
        drop(InlineGuard { out: &mut out });
        let s = String::from_utf8_lossy(&out);
        assert!(s.contains("\x1b[?25h"), "shows the cursor: {s:?}");
        assert!(
            !s.contains("\x1b[?1049l"),
            "no alternate screen to leave: {s:?}"
        );
    }

    #[test]
    fn size_limits() {
        assert!(fits(60, 16).is_ok());
        let e = fits(50, 12).unwrap_err();
        assert!(e.contains("60×16") && e.contains("50×12"), "{e}");
    }
}
