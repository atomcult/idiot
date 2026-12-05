//! idiot's palette for the terminal UI: the 16 ANSI colours only, so a
//! screen follows the terminal's own theme, and none under `NO_COLOR`
//! (bold, dim and reverse still mark things).

use ratatui::style::{Color, Modifier, Style};

#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub color: bool,
}

impl Theme {
    /// `NO_COLOR` set to anything but the empty string turns colour off.
    pub fn from_env() -> Self {
        Theme {
            color: std::env::var_os("NO_COLOR").is_none_or(|v| v.is_empty()),
        }
    }

    fn fg(self, c: Color) -> Style {
        if self.color {
            Style::new().fg(c)
        } else {
            Style::new()
        }
    }

    /// Names, the prompt, the active pane's border.
    pub fn accent(self) -> Style {
        self.fg(Color::Cyan)
    }

    /// A section's title inside a sheet (help's headings are bold blue too).
    pub fn heading(self) -> Style {
        self.fg(Color::Blue).add_modifier(Modifier::BOLD)
    }

    pub fn bold(self) -> Style {
        Style::new().add_modifier(Modifier::BOLD)
    }

    /// Hints, defaults, inactive borders.
    pub fn dim(self) -> Style {
        Style::new().add_modifier(Modifier::DIM)
    }

    pub fn warning(self) -> Style {
        self.fg(Color::Yellow)
    }

    /// ✗ marks and error counts.
    pub fn error(self) -> Style {
        self.fg(Color::Red).add_modifier(Modifier::BOLD)
    }

    /// "ready to write".
    pub fn good(self) -> Style {
        self.fg(Color::Green)
    }

    /// The highlighted row: black on cyan, or reverse video without colour.
    pub fn selected(self) -> Style {
        if self.color {
            Style::new()
                .fg(Color::Black)
                .bg(Color::Cyan)
                .add_modifier(Modifier::BOLD)
        } else {
            Style::new().add_modifier(Modifier::REVERSED | Modifier::BOLD)
        }
    }

    /// The active tab, and the screen's name in the top line.
    pub fn tab_active(self) -> Style {
        self.selected()
    }

    pub fn border(self, focused: bool) -> Style {
        if focused {
            self.accent()
        } else {
            self.dim()
        }
    }
}
