//! The account's home directory, and the directories that this user alone can open. The
//! election of the player and the updater keep their files in them.

#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

use std::io;

#[cfg(unix)]
pub(crate) use unix::account_home;
#[cfg(target_os = "linux")]
pub(crate) use unix::effective_uid;
#[cfg(unix)]
pub use unix::open;
#[cfg(windows)]
pub(crate) use windows::{account_home, open};

/// Why [`open`] has no directory to give.
#[derive(Debug)]
pub enum OpenError {
    /// The directory is missing and could not be made.
    Create(io::Error),
    /// The directory is there, and it does not open or is not this user's alone.
    Refused(io::Error),
}

impl From<OpenError> for io::Error {
    fn from(error: OpenError) -> Self {
        match error {
            OpenError::Create(error) | OpenError::Refused(error) => error,
        }
    }
}

/// The refusal of a file, a directory or a peer that is not this user's alone.
pub(crate) fn permission(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, message)
}
