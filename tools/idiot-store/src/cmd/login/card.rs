//! The login card: `idiot auth add`'s login drawn inline where the user
//! is (idiot-ui's `run_card`), with what the credential will carry, the
//! email, the password (dots only) and, once Ubuntu One asks, a one-time
//! password. A refused login is said in the card and tried again, up to
//! three times; the card's last frame stays in the scrollback, with no
//! password in it.
//!
//! The password and one-time password are kept in `Zeroizing` buffers and
//! never drawn or written; only the credential (to `--output`) and the
//! settled values (to `--result`) leave the card.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use idiot_store::store::login::{Login, Restrictions};
use idiot_store::StoreError;
use idiot_ui::theme::Theme;
use idiot_ui::widgets::{pane, Input};
use idiot_ui::{Flow, Screen};
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;
use std::collections::BTreeSet;
use std::sync::mpsc::{channel, Receiver};
use std::time::{Instant, SystemTime, UNIX_EPOCH};
use zeroize::Zeroizing;

/// The card's height: its rows, the rule, the status line and borders.
pub const HEIGHT: u16 = 14;

/// How many refusals end the card.
const TRIES: u32 = 3;

/// The login itself, behind a trait so the card can be driven against a
/// fake one in tests.
pub trait Backend: Send + 'static {
    fn login(
        &mut self,
        r: &Restrictions,
        email: &str,
        password: &str,
        otp: Option<&str>,
    ) -> Result<String, StoreError>;
}

/// The real login: the store's root macaroon for the restrictions (again
/// when they change), then Ubuntu One's discharge.
#[derive(Default)]
pub struct Real {
    started: Option<(Restrictions, Login)>,
}

impl Backend for Real {
    fn login(
        &mut self,
        r: &Restrictions,
        email: &str,
        password: &str,
        otp: Option<&str>,
    ) -> Result<String, StoreError> {
        if self.started.as_ref().is_none_or(|(had, _)| had != r) {
            self.started = Some((r.clone(), Login::start(r)?));
        }
        let (_, login) = self.started.as_ref().expect("started above");
        login.finish(email, password, otp)
    }
}

/// A secret typed into the card: kept zeroed, shown only as dots.
#[derive(Default)]
struct Secret(Zeroizing<String>);

impl Secret {
    fn key(&mut self, k: &KeyEvent) {
        let ctrl = k.modifiers.contains(KeyModifiers::CONTROL);
        match k.code {
            KeyCode::Char('u') if ctrl => self.clear(),
            KeyCode::Char(c) if !ctrl => self.0.push(c),
            KeyCode::Backspace => {
                self.0.pop();
            }
            _ => {}
        }
    }

    fn clear(&mut self) {
        // Zeroizing<String> zeroes on drop; a new one drops the old
        self.0 = Zeroizing::new(String::new());
    }

    fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn dots(&self) -> String {
        "•".repeat(self.0.chars().count())
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    Permissions,
    Snaps,
    Channels,
    Expires,
    Email,
    Password,
    Otp,
}

/// How the card ended.
#[derive(Debug, PartialEq)]
pub enum Outcome {
    Saved,
    Cancelled,
    /// The store's message and the exit status.
    Failed(String, u8),
}

type Answer<B> = (B, Result<String, StoreError>);

enum Mode<B> {
    Edit,
    Checklist(usize),
    Waiting(Receiver<Answer<B>>, Instant),
    Done(Outcome),
}

/// What the card starts with.
pub struct Start {
    pub name: String,
    pub store: String,
    /// (permission, what it allows), in the order to offer them.
    pub choices: Vec<(String, String)>,
    pub permissions: Vec<String>,
    pub snaps: Vec<String>,
    pub channels: Vec<String>,
    /// RFC 3339.
    pub expires: String,
    pub description: String,
}

pub struct Card<B: Backend> {
    t: Theme,
    name: String,
    store: String,
    choices: Vec<(String, String)>,
    chosen: BTreeSet<String>,
    snaps: Input,
    channels: Input,
    expires: Input,
    /// The expiry as typed at first (the date of `expires_at`), and the
    /// RFC 3339 time it stands for until it is edited.
    expires_shown: String,
    expires_given: String,
    email: Input,
    password: Secret,
    otp: Option<Secret>,
    focus: Field,
    status: Option<(String, Style)>,
    refusals: u32,
    description: String,
    backend: Option<B>,
    mode: Mode<B>,
    /// The credential, once Ubuntu One discharged it.
    pub credential: Option<Zeroizing<String>>,
    now: fn() -> i64,
}

fn now_unix() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i64)
}

impl<B: Backend> Card<B> {
    pub fn new(start: Start, backend: B, t: Theme) -> Self {
        let shown = start
            .expires
            .get(..10)
            .unwrap_or(&start.expires)
            .to_string();
        let mut chosen: BTreeSet<String> = start.permissions.iter().cloned().collect();
        chosen.retain(|p| !p.is_empty());
        Card {
            t,
            name: start.name,
            store: start.store,
            choices: start.choices,
            chosen,
            snaps: Input::new(&start.snaps.join(", ")),
            channels: Input::new(&start.channels.join(", ")),
            expires: Input::new(&shown),
            expires_shown: shown,
            expires_given: start.expires,
            email: Input::new(""),
            password: Secret::default(),
            otp: None,
            focus: Field::Email,
            status: None,
            refusals: 0,
            description: start.description,
            backend: Some(backend),
            mode: Mode::Edit,
            credential: None,
            now: now_unix,
        }
    }

    pub fn outcome(&self) -> Option<&Outcome> {
        match &self.mode {
            Mode::Done(o) => Some(o),
            _ => None,
        }
    }

    /// The permissions, in the order they are offered.
    pub fn permissions(&self) -> Vec<String> {
        let mut l: Vec<String> = self
            .choices
            .iter()
            .filter(|(p, _)| self.chosen.contains(p))
            .map(|(p, _)| p.clone())
            .collect();
        for p in &self.chosen {
            if !l.contains(p) {
                l.push(p.clone());
            }
        }
        l
    }

    fn list(input: &Input) -> Vec<String> {
        input
            .text()
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect()
    }

    pub fn snaps(&self) -> Vec<String> {
        Self::list(&self.snaps)
    }

    pub fn channels(&self) -> Vec<String> {
        Self::list(&self.channels)
    }

    /// The expiry as RFC 3339, or why it can't be used.
    pub fn expires(&self) -> Result<String, String> {
        let text = self.expires.text();
        if text.trim() == self.expires_shown {
            return Ok(self.expires_given.clone());
        }
        parse_expiry(text.trim(), (self.now)())
    }

    pub fn restrictions(&self) -> Result<Restrictions, String> {
        Ok(Restrictions {
            permissions: self.permissions(),
            description: self.description.clone(),
            expires: self.expires()?,
            snaps: self.snaps(),
            channels: self.channels(),
        })
    }

    fn fields(&self) -> Vec<Field> {
        let mut f = vec![
            Field::Permissions,
            Field::Snaps,
            Field::Channels,
            Field::Expires,
            Field::Email,
            Field::Password,
        ];
        if self.otp.is_some() {
            f.push(Field::Otp);
        }
        f
    }

    fn move_by(&mut self, d: isize) {
        let f = self.fields();
        let i = f.iter().position(|x| *x == self.focus).unwrap_or(0) as isize;
        self.focus = f[(i + d).clamp(0, f.len() as isize - 1) as usize];
    }

    fn say(&mut self, m: impl Into<String>, s: Style) {
        self.status = Some((m.into(), s));
    }

    /// Log in with what the card holds, in the background.
    fn submit(&mut self) {
        let r = match self.restrictions() {
            Ok(r) => r,
            Err(e) => {
                self.focus = Field::Expires;
                return self.say(e, self.t.error());
            }
        };
        if r.permissions.is_empty() {
            self.focus = Field::Permissions;
            return self.say("pick at least one permission", self.t.error());
        }
        let email = self.email.text().trim().to_string();
        if email.is_empty() {
            self.focus = Field::Email;
            return self.say("the Ubuntu One email is needed", self.t.warning());
        }
        if self.password.is_empty() {
            self.focus = Field::Password;
            return self.say("the password is needed", self.t.warning());
        }
        let otp: Option<Zeroizing<String>> = match &self.otp {
            Some(o) if o.is_empty() => {
                self.focus = Field::Otp;
                return self.say("the one-time password is needed", self.t.warning());
            }
            Some(o) => Some(Zeroizing::new(o.0.trim().to_string())),
            None => None,
        };
        let Some(mut backend) = self.backend.take() else {
            return;
        };
        let password = Zeroizing::new(self.password.0.to_string());
        let (tx, rx) = channel();
        std::thread::spawn(move || {
            let res = backend.login(&r, &email, &password, otp.as_deref().map(String::as_str));
            let _ = tx.send((backend, res));
        });
        self.status = None;
        self.mode = Mode::Waiting(rx, Instant::now());
    }

    fn answered(&mut self, backend: B, res: Result<String, StoreError>) -> Flow {
        self.backend = Some(backend);
        self.mode = Mode::Edit;
        match res {
            Ok(c) => {
                self.credential = Some(Zeroizing::new(c));
                self.password.clear();
                self.otp = None;
                self.say(
                    format!("✓ logged in as {}", self.email.text().trim()),
                    self.t.good(),
                );
                self.mode = Mode::Done(Outcome::Saved);
                Flow::Quit(0)
            }
            Err(StoreError::TwoFactorRequired) => {
                self.otp = Some(Secret::default());
                self.focus = Field::Otp;
                self.say(
                    "Ubuntu One asks for a one-time password (from your authenticator)",
                    self.t.accent(),
                );
                Flow::Continue
            }
            Err(StoreError::AuthenticationFailed(m)) => {
                self.refusals += 1;
                if self.refusals >= TRIES {
                    self.password.clear();
                    self.otp = None;
                    self.say(format!("✗ {m} — nothing saved"), self.t.error());
                    self.mode =
                        Mode::Done(Outcome::Failed(format!("authentication failed: {m}"), 2));
                    return Flow::Quit(2);
                }
                match self.otp.as_mut() {
                    Some(o) if !o.is_empty() => {
                        o.clear();
                        self.focus = Field::Otp;
                    }
                    _ => {
                        self.password.clear();
                        self.focus = Field::Password;
                    }
                }
                let left = TRIES - self.refusals;
                self.say(
                    format!(
                        "✗ {m} — try again ({left} {} left)",
                        if left == 1 { "try" } else { "tries" }
                    ),
                    self.t.error(),
                );
                Flow::Continue
            }
            Err(e) => {
                self.password.clear();
                self.otp = None;
                let code = e.exit_code() as u8;
                self.say(format!("✗ {e} — nothing saved"), self.t.error());
                self.mode = Mode::Done(Outcome::Failed(e.to_string(), code));
                Flow::Quit(code)
            }
        }
    }

    fn cancel(&mut self) -> Flow {
        self.password.clear();
        self.otp = None;
        self.say("Cancelled: nothing saved.", self.t.dim());
        self.mode = Mode::Done(Outcome::Cancelled);
        Flow::Quit(1)
    }

    // ---- drawing -------------------------------------------------------

    fn label(&self, f: Option<Field>, text: &str) -> Vec<Span<'static>> {
        let t = self.t;
        let focused = f.is_some() && f == Some(self.focus) && matches!(self.mode, Mode::Edit);
        vec![
            Span::styled(if focused { "› " } else { "  " }, t.accent()),
            Span::styled(
                format!("{text:<18}"),
                if focused {
                    t.accent().patch(t.bold())
                } else {
                    t.dim()
                },
            ),
        ]
    }

    fn input_row(&self, f: Field, text: &str, input: &Input, empty: &str) -> Line<'static> {
        let t = self.t;
        let mut spans = self.label(Some(f), text);
        if self.focus == f && matches!(self.mode, Mode::Edit) {
            spans.extend(input.spans(t));
        } else if input.text().trim().is_empty() {
            spans.push(Span::styled(empty.to_string(), t.dim()));
        } else {
            spans.push(Span::raw(input.text()));
        }
        Line::from(spans)
    }

    fn secret_row(&self, f: Field, text: &str, s: &Secret) -> Line<'static> {
        let t = self.t;
        let mut spans = self.label(Some(f), text);
        match &self.mode {
            Mode::Done(_) => spans.push(Span::styled("not kept", t.dim())),
            _ => {
                spans.push(Span::raw(s.dots()));
                if self.focus == f && matches!(self.mode, Mode::Edit) {
                    spans.push(Span::styled(" ", t.selected()));
                }
            }
        }
        Line::from(spans)
    }

    fn rows(&self, width: usize) -> Vec<Line<'static>> {
        let t = self.t;
        let mut l = Vec::new();
        let mut store = self.label(None, "Store");
        store.push(Span::raw(self.store.clone()));
        l.push(Line::from(store));
        // permissions: as many as fit, then "… N more"
        let mut perms = self.label(Some(Field::Permissions), "Permissions");
        let names = self.permissions();
        let room = width.saturating_sub(22);
        let mut shown = String::new();
        let mut n = 0;
        for p in &names {
            let next = if shown.is_empty() {
                p.clone()
            } else {
                format!("{shown}, {p}")
            };
            if next.chars().count() + 10 > room && n > 0 {
                break;
            }
            shown = next;
            n += 1;
        }
        if names.is_empty() {
            perms.push(Span::styled("none — Enter picks", t.error()));
        } else {
            perms.push(Span::raw(shown));
            if n < names.len() {
                perms.push(Span::styled(
                    format!(" … {} more", names.len() - n),
                    t.dim(),
                ));
            }
        }
        l.push(Line::from(perms));
        l.push(self.input_row(Field::Snaps, "Snaps", &self.snaps, "any"));
        l.push(self.input_row(Field::Channels, "Channels", &self.channels, "any"));
        let mut exp = vec![self.input_row(Field::Expires, "Expires", &self.expires, "")];
        match self.expires() {
            Ok(rfc) if self.expires.text().trim() != self.expires_shown => {
                exp[0].spans.push(Span::styled(
                    format!("  → {}", &rfc[..10.min(rfc.len())]),
                    t.dim(),
                ));
            }
            Ok(_) => {}
            Err(e) => exp[0]
                .spans
                .push(Span::styled(format!("  ✗ {e}"), t.error())),
        }
        l.extend(exp);
        l.push(Line::styled("─".repeat(width), t.dim()));
        l.push(self.input_row(Field::Email, "Ubuntu One email", &self.email, ""));
        l.push(self.secret_row(Field::Password, "Password", &self.password));
        if let Some(o) = &self.otp {
            l.push(self.secret_row(Field::Otp, "One-time password", o));
        }
        l
    }

    fn status_line(&self) -> Line<'static> {
        let t = self.t;
        match (&self.mode, &self.status) {
            (Mode::Waiting(_, started), _) => {
                const FRAMES: [char; 10] = ['⠋', '⠙', '⠹', '⠸', '⠼', '⠴', '⠦', '⠧', '⠇', '⠏'];
                let c = FRAMES[(started.elapsed().as_millis() / 100) as usize % FRAMES.len()];
                Line::styled(format!("  {c} Checking with Ubuntu One…"), t.accent())
            }
            (_, Some((m, s))) => Line::styled(format!("  {m}"), *s),
            (Mode::Checklist(_), None) => Line::styled(
                "  Space ticks · Enter or Esc: back",
                t.dim(),
            ),
            _ => Line::styled(
                "  ↑↓ (Ctrl-N/P) move · Enter on Permissions picks · Enter on the password logs in · Esc cancels",
                t.dim(),
            ),
        }
    }

    fn checklist(&self, sel: usize, height: usize) -> Vec<Line<'static>> {
        let t = self.t;
        let top = sel.saturating_sub(height.saturating_sub(1));
        self.choices
            .iter()
            .enumerate()
            .skip(top)
            .take(height)
            .map(|(i, (p, what))| {
                if p == "-" {
                    return Line::styled(format!("  ── {what} ──"), t.dim());
                }
                let mark = if self.chosen.contains(p) {
                    "[x]"
                } else {
                    "[ ]"
                };
                let style = if i == sel { t.selected() } else { Style::new() };
                Line::from(vec![
                    Span::styled(if i == sel { "› " } else { "  " }, t.accent()),
                    Span::styled(format!("{mark} {p:<18}"), style),
                    Span::styled(format!(" {what}"), t.dim()),
                ])
            })
            .collect()
    }
}

/// `<N>d` from `now`, `YYYY-MM-DD` (midnight UTC) or
/// `YYYY-MM-DDTHH:MM[:SS]` with `Z`, `+HH:MM` or none (UTC), as RFC 3339 in
/// UTC (`…+00:00`); refused when it isn't one of those or isn't after now.
pub fn parse_expiry(s: &str, now: i64) -> Result<String, String> {
    let bad = || format!("'{s}' isn't <N>d or a date (YYYY-MM-DD)");
    let t = if let Some(n) = s.strip_suffix('d') {
        let n: i64 = n.parse().map_err(|_| bad())?;
        if n <= 0 {
            return Err(bad());
        }
        now + n * 86400
    } else {
        let (date, time) = s.split_once(['T', ' ']).unwrap_or((s, ""));
        let d: Vec<i64> = date
            .split('-')
            .map(|x| x.parse().ok())
            .collect::<Option<_>>()
            .ok_or_else(bad)?;
        let [y, m, dd] = d.as_slice() else {
            return Err(bad());
        };
        if !(1..=12).contains(m) || !(1..=31).contains(dd) || date.len() != 10 {
            return Err(bad());
        }
        let (clock, offset) = match time.find(['Z', '+', '-']) {
            Some(i) => (&time[..i], &time[i..]),
            None => (time, ""),
        };
        let c: Vec<i64> = if clock.is_empty() {
            vec![0, 0, 0]
        } else {
            clock
                .split(':')
                .map(|x| x.parse().ok())
                .collect::<Option<_>>()
                .ok_or_else(bad)?
        };
        let (hh, mm, ss) = match c.as_slice() {
            [h, m] => (*h, *m, 0),
            [h, m, s] => (*h, *m, *s),
            _ => return Err(bad()),
        };
        if hh > 23 || mm > 59 || ss > 60 {
            return Err(bad());
        }
        let off = match offset {
            "" | "Z" => 0,
            o => {
                let sign = if o.starts_with('-') { -1 } else { 1 };
                let (oh, om) = o[1..].split_once(':').ok_or_else(bad)?;
                let (oh, om): (i64, i64) = (
                    oh.parse().map_err(|_| bad())?,
                    om.parse().map_err(|_| bad())?,
                );
                sign * (oh * 3600 + om * 60)
            }
        };
        days_from_civil(*y, *m, *dd) * 86400 + hh * 3600 + mm * 60 + ss - off
    };
    if t <= now {
        return Err(format!("'{s}' is in the past"));
    }
    let (y, m, d) = civil_from_days(t.div_euclid(86400));
    let r = t.rem_euclid(86400);
    Ok(format!(
        "{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}+00:00",
        r / 3600,
        r % 3600 / 60,
        r % 60
    ))
}

// Howard Hinnant's civil date algorithms
fn days_from_civil(y: i64, m: i64, d: i64) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146097 + doe - 719468
}

fn civil_from_days(z: i64) -> (i64, i64, i64) {
    let z = z + 719468;
    let era = z.div_euclid(146097);
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    (if m <= 2 { y + 1 } else { y }, m, d)
}

impl<B: Backend> Screen for Card<B> {
    fn draw(&mut self, f: &mut Frame) {
        let t = self.t;
        let a = f.area();
        let w = a.width.min(84);
        let area = Rect::new(a.x, a.y, w, a.height);
        let title = Line::from(vec![Span::styled(" Log in to the Snap Store ", t.bold())]);
        let right = Line::from(vec![
            Span::styled(" credential ", t.dim()),
            Span::styled(format!("{} ", self.name), t.accent().patch(t.bold())),
        ])
        .right_aligned();
        let done = matches!(self.mode, Mode::Done(_));
        let block = pane(title, t, !done).title(right);
        let inner = block.inner(area);
        f.render_widget(block, area);
        let body_h = inner.height.saturating_sub(1) as usize;
        let mut lines = match self.mode {
            Mode::Checklist(sel) => self.checklist(sel, body_h),
            _ => self.rows(inner.width as usize),
        };
        lines.truncate(body_h);
        while lines.len() < body_h {
            lines.push(Line::raw(""));
        }
        lines.push(self.status_line());
        f.render_widget(Paragraph::new(lines), inner);
    }

    fn key(&mut self, k: KeyEvent) -> Flow {
        match &mut self.mode {
            Mode::Done(_) => return Flow::Continue,
            Mode::Waiting(..) => {
                if k.code == KeyCode::Esc {
                    // the request can't be taken back; it ends with the card
                    return self.cancel();
                }
                return Flow::Continue;
            }
            Mode::Checklist(sel) => {
                match k.code {
                    // a separator ("-") is passed over: never under the cursor
                    KeyCode::Up | KeyCode::Char('k') => {
                        if let Some(i) = (0..*sel).rev().find(|i| self.choices[*i].0 != "-") {
                            *sel = i;
                        }
                    }
                    KeyCode::Down | KeyCode::Char('j') => {
                        if let Some(i) =
                            (*sel + 1..self.choices.len()).find(|i| self.choices[*i].0 != "-")
                        {
                            *sel = i;
                        }
                    }
                    KeyCode::Char(' ') => {
                        if let Some((p, _)) = self.choices.get(*sel).filter(|(p, _)| p != "-") {
                            if !self.chosen.remove(p) {
                                self.chosen.insert(p.clone());
                            }
                        }
                    }
                    KeyCode::Enter | KeyCode::Esc | KeyCode::Tab => {
                        self.mode = Mode::Edit;
                        self.status = None;
                    }
                    _ => {}
                }
                return Flow::Continue;
            }
            Mode::Edit => {}
        }
        match k.code {
            KeyCode::Esc => return self.cancel(),
            KeyCode::Up | KeyCode::BackTab => self.move_by(-1),
            KeyCode::Down | KeyCode::Tab => self.move_by(1),
            KeyCode::Enter => match self.focus {
                Field::Permissions => {
                    self.mode = Mode::Checklist(0);
                    self.status = None;
                }
                Field::Password | Field::Otp => self.submit(),
                _ => self.move_by(1),
            },
            _ => {
                self.status = None;
                match self.focus {
                    Field::Permissions => {
                        if k.code == KeyCode::Char(' ') {
                            self.mode = Mode::Checklist(0);
                        }
                    }
                    Field::Snaps => self.snaps.key(&k),
                    Field::Channels => self.channels.key(&k),
                    Field::Expires => self.expires.key(&k),
                    Field::Email => self.email.key(&k),
                    Field::Password => self.password.key(&k),
                    Field::Otp => {
                        if let Some(o) = self.otp.as_mut() {
                            o.key(&k);
                        }
                    }
                }
            }
        }
        Flow::Continue
    }

    fn tick(&mut self) -> Flow {
        let answer = match &self.mode {
            Mode::Waiting(rx, _) => rx.try_recv().ok(),
            _ => None,
        };
        match answer {
            Some((b, res)) => self.answered(b, res),
            None => Flow::Continue,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use idiot_ui::test::{key, keys, render_card, send, text};
    use std::sync::{Arc, Mutex};

    /// One login attempt: email, password, one-time password, restrictions.
    type Attempt = (String, String, Option<String>, Restrictions);

    /// Answers in turn; records each attempt.
    #[derive(Clone, Default)]
    struct Fake {
        answers: Arc<Mutex<Vec<Result<String, StoreError>>>>,
        seen: Arc<Mutex<Vec<Attempt>>>,
    }

    impl Backend for Fake {
        fn login(
            &mut self,
            r: &Restrictions,
            email: &str,
            password: &str,
            otp: Option<&str>,
        ) -> Result<String, StoreError> {
            self.seen.lock().unwrap().push((
                email.into(),
                password.into(),
                otp.map(str::to_string),
                r.clone(),
            ));
            let mut a = self.answers.lock().unwrap();
            if a.is_empty() {
                Ok("CREDENTIAL".into())
            } else {
                a.remove(0)
            }
        }
    }

    fn choices() -> Vec<(String, String)> {
        [
            ("package_access", "Access packages"),
            ("package_manage", "Manage collaborators"),
            ("package_metrics", "View package metrics"),
            ("package_push", "Push packages"),
            ("package_register", "Register snap names"),
            ("package_release", "Publish releases"),
            ("package_update", "Update package metadata"),
            ("store_admin", "Administer store"),
        ]
        .iter()
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .collect()
    }

    fn card(answers: Vec<Result<String, StoreError>>) -> (Card<Fake>, Fake) {
        let fake = Fake::default();
        *fake.answers.lock().unwrap() = answers;
        let mut c = Card::new(
            Start {
                name: "work".into(),
                store: "Global (snapcraft.io)".into(),
                choices: choices(),
                permissions: choices()[..7].iter().map(|(p, _)| p.clone()).collect(),
                snaps: vec![],
                channels: vec![],
                expires: "2027-12-01T10:00:00+00:00".into(),
                description: "idiot@host".into(),
            },
            fake.clone(),
            Theme { color: true },
        );
        c.now = || 1_796_000_000; // 2026-11-30T00:53:20Z
        (c, fake)
    }

    /// Send keys, then wait for the background login, as the loop does.
    fn run(c: &mut Card<Fake>, ks: &str) -> Option<u8> {
        if let Some(code) = send(c, &keys(ks)) {
            return Some(code);
        }
        for _ in 0..200 {
            if !matches!(c.mode, Mode::Waiting(..)) {
                return None;
            }
            if let Flow::Quit(code) = c.tick() {
                return Some(code);
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        panic!("no answer");
    }

    fn screen(c: &mut Card<Fake>) -> String {
        text(&render_card(c, 80, HEIGHT))
    }

    #[test]
    fn the_login_card() {
        let (mut c, _) = card(vec![]);
        let out = screen(&mut c);
        assert!(
            out.contains("Log in to the Snap Store") && out.contains("credential work"),
            "{out}"
        );
        assert!(out.contains("Global (snapcraft.io)"), "{out}");
        assert!(
            out.contains("package_access") && out.contains("more"),
            "{out}"
        );
        assert!(out.contains("Snaps") && out.contains("any"), "{out}");
        assert!(out.contains("2027-12-01"), "{out}");
        assert!(
            out.contains("Ubuntu One email") && out.contains("Password"),
            "{out}"
        );
        assert!(
            !out.contains("One-time"),
            "no one-time password until asked: {out}"
        );
    }

    #[test]
    fn logs_in_and_never_draws_the_password() {
        let (mut c, fake) = card(vec![]);
        assert_eq!(run(&mut c, "dev@example.com\tHunter2-secret"), None);
        let out = screen(&mut c);
        assert!(
            !out.contains("Hunter2") && out.contains("••••••••••••••"),
            "{out}"
        );
        assert_eq!(run(&mut c, "\n"), Some(0));
        assert_eq!(c.outcome(), Some(&Outcome::Saved));
        assert_eq!(
            c.credential.as_deref().map(String::as_str),
            Some("CREDENTIAL")
        );
        let seen = fake.seen.lock().unwrap();
        assert_eq!(seen[0].0, "dev@example.com");
        assert_eq!(seen[0].1, "Hunter2-secret");
        assert_eq!(
            seen[0].3.expires, "2027-12-01T10:00:00+00:00",
            "the given expiry, unedited"
        );
        let out = screen(&mut c);
        assert!(
            out.contains("logged in as dev@example.com") && out.contains("not kept"),
            "{out}"
        );
        assert!(!out.contains('•') && !out.contains("Hunter2"), "{out}");
    }

    #[test]
    fn another_try() {
        let refused = || {
            Err(StoreError::AuthenticationFailed(
                "Provided email/password is not correct.".into(),
            ))
        };
        let (mut c, fake) = card(vec![refused()]);
        assert_eq!(run(&mut c, "dev@example.com\twrong\n"), None);
        let out = screen(&mut c);
        assert!(
            out.contains("not correct") && out.contains("2 tries left"),
            "{out}"
        );
        assert_eq!(c.email.text(), "dev@example.com", "the email kept");
        assert!(
            c.password.is_empty() && c.focus == Field::Password,
            "the password cleared"
        );
        assert_eq!(run(&mut c, "right\n"), Some(0));
        assert_eq!(fake.seen.lock().unwrap()[1].1, "right");
        // three refusals end it
        let (mut c, _) = card(vec![refused(), refused(), refused()]);
        run(&mut c, "dev@example.com\ta\n");
        run(&mut c, "b\n");
        assert_eq!(run(&mut c, "c\n"), Some(2));
        assert!(matches!(c.outcome(), Some(Outcome::Failed(_, 2))));
        assert!(c.credential.is_none());
    }

    #[test]
    fn two_factor_in_the_card() {
        let (mut c, fake) = card(vec![Err(StoreError::TwoFactorRequired)]);
        assert_eq!(run(&mut c, "dev@example.com\tpw\n"), None);
        assert!(c.otp.is_some() && c.focus == Field::Otp);
        let out = screen(&mut c);
        assert!(
            out.contains("One-time password") && out.contains("one-time password"),
            "{out}"
        );
        assert_eq!(run(&mut c, "123456\n"), Some(0));
        let seen = fake.seen.lock().unwrap();
        assert_eq!(seen[1].2.as_deref(), Some("123456"));
        assert!(!screen(&mut c).contains("123456"));
    }

    #[test]
    fn alt_j_moves_between_fields_and_is_not_typed() {
        let (mut c, _) = card(vec![]);
        assert_eq!(c.focus, Field::Email);
        let alt = |ch| KeyEvent::new(KeyCode::Char(ch), KeyModifiers::ALT);
        send(&mut c, &[alt('j')]);
        assert_eq!(c.focus, Field::Password);
        send(&mut c, &[alt('k')]);
        assert_eq!(c.focus, Field::Email);
        send(
            &mut c,
            &[KeyEvent::new(KeyCode::Char('p'), KeyModifiers::CONTROL)],
        );
        assert_ne!(c.focus, Field::Email);
        assert!(!screen(&mut c).contains("Email  j"), "nothing typed");
    }

    #[test]
    fn a_separator_in_the_checklist() {
        let (mut c, _) = card(vec![]);
        c.choices
            .insert(7, ("-".into(), "Snap Store administrators only".into()));
        c.mode = Mode::Checklist(6);
        let lines: Vec<String> = c.checklist(6, 20).iter().map(|l| l.to_string()).collect();
        assert_eq!(lines[7], "  ── Snap Store administrators only ──");
        // down passes over it, space ticks what is below, up goes back over
        c.key(KeyEvent::from(KeyCode::Down));
        assert!(matches!(c.mode, Mode::Checklist(8)));
        c.key(KeyEvent::from(KeyCode::Char(' ')));
        assert!(c.permissions().contains(&"store_admin".to_string()));
        assert!(!c.permissions().contains(&"-".to_string()));
        c.key(KeyEvent::from(KeyCode::Up));
        assert!(matches!(c.mode, Mode::Checklist(6)));
    }

    #[test]
    fn permissions_in_the_card() {
        let (mut c, fake) = card(vec![]);
        // up to Permissions (from Email: 4 up), open, down 4 to package_register, untick
        send(&mut c, &[key(KeyCode::Up); 4]);
        assert_eq!(c.focus, Field::Permissions);
        send(&mut c, &keys("\n"));
        send(&mut c, &[key(KeyCode::Down); 4]);
        let out = screen(&mut c);
        assert!(out.contains("[x] package_register"), "{out}");
        send(&mut c, &keys(" \n"));
        assert_eq!(c.permissions().len(), 6);
        assert!(!c.permissions().contains(&"package_register".to_string()));
        send(&mut c, &[key(KeyCode::Down); 4]);
        run(&mut c, "dev@example.com\tpw\n");
        assert_eq!(fake.seen.lock().unwrap()[0].3.permissions.len(), 6);
    }

    #[test]
    fn expiry_typed_in_the_card() {
        let (mut c, fake) = card(vec![]);
        send(&mut c, &[key(KeyCode::Up)]);
        assert_eq!(c.focus, Field::Expires);
        send(&mut c, &keys("30d"));
        assert_eq!(c.expires().unwrap(), "2026-12-30T00:53:20+00:00");
        assert!(screen(&mut c).contains("→ 2026-12-30"));
        send(&mut c, &[key(KeyCode::Char('u')).with_ctrl()]);
        send(&mut c, &keys("2020-01-01"));
        assert!(screen(&mut c).contains("in the past"));
        send(&mut c, &keys("\tdev@example.com\tpw\n"));
        assert!(matches!(c.mode, Mode::Edit), "refused before logging in");
        assert_eq!(c.focus, Field::Expires);
        assert!(fake.seen.lock().unwrap().is_empty());
    }

    #[test]
    fn cancelled_card() {
        let (mut c, _) = card(vec![]);
        assert_eq!(run(&mut c, "dev@example.com\tsecret\x1b"), Some(1));
        assert_eq!(c.outcome(), Some(&Outcome::Cancelled));
        let out = screen(&mut c);
        assert!(
            out.contains("Cancelled: nothing saved") && !out.contains('•'),
            "{out}"
        );
    }

    #[test]
    fn expiry_forms() {
        let now = 1_796_000_000;
        assert_eq!(
            parse_expiry("2027-01-02", now).unwrap(),
            "2027-01-02T00:00:00+00:00"
        );
        assert_eq!(
            parse_expiry("2027-01-02T12:30", now).unwrap(),
            "2027-01-02T12:30:00+00:00"
        );
        assert_eq!(
            parse_expiry("2027-01-02T12:30:05+02:00", now).unwrap(),
            "2027-01-02T10:30:05+00:00"
        );
        assert_eq!(
            parse_expiry("2027-01-02T12:30:05Z", now).unwrap(),
            "2027-01-02T12:30:05+00:00"
        );
        assert!(parse_expiry("0d", now).is_err());
        assert!(parse_expiry("soon", now).is_err());
        assert!(parse_expiry("2027-13-01", now).is_err());
    }

    trait Ctrl {
        fn with_ctrl(self) -> Self;
    }
    impl Ctrl for KeyEvent {
        fn with_ctrl(mut self) -> Self {
            self.modifiers = KeyModifiers::CONTROL;
            self
        }
    }
}
