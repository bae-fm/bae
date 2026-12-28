//! This device's own files, such as its preferences, which are outside the library.

use std::{
    borrow::Cow,
    fmt::Display,
    fs,
    io::{self, Write},
    path::Path,
};

use serde::{de::DeserializeOwned, Serialize};

use crate::{bridge_words::DisplayError, diagnostics::error_preference_save, strings::Strings};

/// The bytes of the file at `path`, none while there is no file.
#[expect(clippy::disallowed_methods, reason = "the device's own files live outside the library")]
pub fn read_file(path: &Path) -> io::Result<Option<Vec<u8>>> {
    match fs::read(path) {
        Ok(bytes) => Ok(Some(bytes)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(error) => Err(error),
    }
}

/// What the JSON file at `path` holds, none while there is no file. `what` names the file's
/// contents in the error.
pub fn read_json_file<T: DeserializeOwned>(what: &str, path: &Path) -> io::Result<Option<T>> {
    let bytes = read_file(path).map_err(|error| read_error(what, path, error.kind(), error))?;
    bytes
        .map(|bytes| {
            serde_json::from_slice(&bytes)
                .map_err(|error| read_error(what, path, io::ErrorKind::InvalidData, error))
        })
        .transpose()
}

/// Why the file of `what` at `path` can't be read.
pub fn read_error(what: &str, path: &Path, kind: io::ErrorKind, reason: impl Display) -> io::Error {
    io::Error::new(kind, format!("Cannot read {what} at {}. {reason}", path.display()))
}

/// Replaces the file at `path` with `value` as JSON, as [`replace_file`] does.
pub fn replace_json_file(path: &Path, value: &impl Serialize) -> io::Result<()> {
    replace_file(path, &serde_json::to_vec(value)?)
}

/// Replaces the file at `path` with `bytes`: the file holds the whole of what it had or of
/// `bytes`.
#[expect(clippy::disallowed_methods, reason = "the device's own files live outside the library")]
pub fn replace_file(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let parent = path.parent().expect("a file of the device is in a directory");
    fs::create_dir_all(parent)?;
    let mut staged = tempfile::NamedTempFile::new_in(parent)?;
    staged.write_all(bytes)?;
    staged.as_file().sync_all()?;
    staged.persist(path)?;
    Ok(())
}

/// Logs that the device's preference file at `path` was not saved, and says so for an alert.
pub fn not_saved(path: &Path, error: &io::Error, strings: &Strings) -> DisplayError {
    error_preference_save(path, error);
    failure_notice_words(text!(strings, Core, "ui.gpui.settings.not_saved"), error)
}

/// `line`, which says what a failed preference file means for the person, over `error` as its
/// cause.
pub(crate) fn failure_notice_words(line: Cow<'_, str>, error: &io::Error) -> DisplayError {
    DisplayError { detail: Some(error.to_string()), ..DisplayError::new(line.into_owned()) }
}
