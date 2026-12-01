//! The SGR escapes idiot-helper's text reports use (see
//! `snapd_state::Colors`), turned into ratatui styles, so a screen can show
//! the same reports the shell prints.

use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};

/// Apply one SGR parameter list (`1`, `0`, `2;36`) to `style`.
fn apply(style: Style, params: &str) -> Style {
    let mut s = style;
    for p in params.split(';') {
        s = match p {
            "" | "0" => Style::new(),
            "1" => s.add_modifier(Modifier::BOLD),
            "2" => s.add_modifier(Modifier::DIM),
            "22" => s.remove_modifier(Modifier::BOLD | Modifier::DIM),
            "7" => s.add_modifier(Modifier::REVERSED),
            "27" => s.remove_modifier(Modifier::REVERSED),
            "31" => s.fg(Color::Red),
            "32" => s.fg(Color::Green),
            "33" => s.fg(Color::Yellow),
            "34" => s.fg(Color::Blue),
            "35" => s.fg(Color::Magenta),
            "36" => s.fg(Color::Cyan),
            "39" => s.fg(Color::Reset),
            _ => s,
        };
    }
    s
}

/// One line of text with SGR escapes as styled spans. Other escapes are
/// dropped, and tabs become two spaces.
pub fn line(s: &str) -> Line<'static> {
    let mut spans = Vec::new();
    let mut style = Style::new();
    let mut buf = String::new();
    let mut chars = s.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                let mut params = String::new();
                let mut fin = None;
                for c in chars.by_ref() {
                    if c.is_ascii_alphabetic() {
                        fin = Some(c);
                        break;
                    }
                    params.push(c);
                }
                if fin == Some('m') {
                    if !buf.is_empty() {
                        spans.push(Span::styled(std::mem::take(&mut buf), style));
                    }
                    style = apply(style, &params);
                }
            }
            continue;
        }
        if ch == '\t' {
            buf.push_str("  ");
        } else if !ch.is_control() {
            buf.push(ch);
        }
    }
    if !buf.is_empty() {
        spans.push(Span::styled(buf, style));
    }
    Line::from(spans)
}

/// Text with SGR escapes, one styled line per line.
pub fn text(s: &str) -> Text<'static> {
    Text::from(s.lines().map(line).collect::<Vec<_>>())
}

/// The text without any escapes, for filtering.
pub fn plain(s: &str) -> String {
    line(s).spans.iter().map(|sp| sp.content.as_ref()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_and_plain() {
        let l = line("\x1b[36mpc\x1b[0m  \x1b[2m148\x1b[0m");
        assert_eq!(l.spans.len(), 3);
        assert_eq!(l.spans[0].content, "pc");
        assert_eq!(l.spans[0].style.fg, Some(Color::Cyan));
        assert!(l.spans[2].style.add_modifier.contains(Modifier::DIM));
        assert_eq!(plain("\x1b[1mx\x1b[0m\ty"), "x  y");
    }

    #[test]
    fn other_escapes_dropped() {
        assert_eq!(plain("a\x1b[2Kb\x07c"), "abc");
    }
}
