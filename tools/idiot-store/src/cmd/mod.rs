/// `println!` for lines that carry the store's own words (names, summaries,
/// versions): any control character in the line goes out as text
/// (`idiot_ui::show_controls`), so it can't drive the terminal. Tabs, which
/// separate the fields, stay.
macro_rules! outln {
    ($($arg:tt)*) => {
        println!("{}", idiot_ui::show_controls(&format!($($arg)*)))
    };
}

pub mod download;
pub mod expiry;
pub mod login;
pub mod metrics;
pub mod model_service;
pub mod published;
pub mod query;
pub mod repair;
pub mod whoami;

use idiot_store::StoreError;
use std::fmt;

/// An error with the exit status it should produce.
pub struct Failure {
    pub code: u8,
    pub(crate) message: String,
}

impl Failure {
    /// A snap the store doesn't show (to this credential): exit 4, as
    /// `StoreError::NotFound`, so a caller can tell it from a store error.
    pub fn not_found(snap: &str) -> Self {
        StoreError::NotFound(format!("{snap}: not found in this store")).into()
    }

    /// A usage or local error (exit 1).
    pub fn local(message: impl fmt::Display) -> Self {
        Failure {
            code: 1,
            message: message.to_string(),
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl From<StoreError> for Failure {
    fn from(e: StoreError) -> Self {
        Failure {
            code: e.exit_code() as u8,
            message: e.to_string(),
        }
    }
}

impl From<std::io::Error> for Failure {
    fn from(e: std::io::Error) -> Self {
        Failure::local(e)
    }
}
