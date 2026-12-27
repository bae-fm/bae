//! The directories that environment variables name.

use std::{ffi::OsString, io, path::PathBuf};

/// The directory that the `value` of an environment variable names. An unset variable and a
/// relative path name none.
pub fn named_directory(value: Option<OsString>) -> Option<PathBuf> {
    value.map(PathBuf::from).filter(|path| path.is_absolute())
}

/// [`named_directory`] of `variable`, for a directory that bae cannot do without.
pub fn required_directory(variable: &str, value: Option<OsString>) -> io::Result<PathBuf> {
    named_directory(value).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::NotFound,
            format!("The environment variable {variable} names no absolute path"),
        )
    })
}
