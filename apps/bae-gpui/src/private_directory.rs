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

/// The refusal of a file, a directory or a peer that is not this user's alone.
pub(crate) fn permission(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, message)
}
