//! `ui`: idiot-helper's full-screen screens, on the shared layer
//! ([`idiot_ui`]).
//!
//! `ui state <file> [--view v] [--source <label>] [--redacted <n>]`: the
//! state explorer (see [`state`]).
//! `ui draft <draft.json> --type <t> …`: the assertion draft sheet (see
//! [`draft`]).
//! `ui definition <file.yaml> --result <file> …`: the definition sheet of
//! `idiot image define` (see [`definition`]).
//! `ui check-size`: exit 0 when a screen can open on this terminal.
//!
//! Exit status: 0 done, 1 cancelled (a screen that edits), 2 usage or an
//! unreadable input, 3 the terminal can't be used (the reason on stderr,
//! as `idiot-helper ui: needs …`), 129/130/143 SIGHUP/Ctrl-C or
//! SIGINT/SIGTERM.

mod definition;
mod draft;
mod sheet;
mod state;

#[cfg(test)]
pub use idiot_ui::dispatch;
#[cfg(test)]
pub use idiot_ui::test;
pub use idiot_ui::{ansi, run_screen, theme, usable, widgets, Flow, Screen};

const USAGE: &str = "usage: idiot-helper ui state <file> [--view snaps|connections|changes|tree] [--source <label>] [--redacted <n>]
       idiot-helper ui draft <draft.json> --type <type> --result <file> [options]
       idiot-helper ui definition <file.yaml> --result <file> [options]
       idiot-helper ui check-size";

pub fn run(args: &[String]) -> u8 {
    idiot_ui::set_prefix("idiot-helper ui");
    match args.first().map(String::as_str) {
        Some("state") => state::run(&args[1..]),
        Some("draft") => draft::run(&args[1..]),
        Some("definition") => definition::run(&args[1..]),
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
