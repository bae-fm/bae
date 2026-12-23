//! This device's own JSON files, such as its preferences, which are outside the library.

use std::{fs, io, path::Path};

use serde::Serialize;

/// Replaces the file at `path` with `value` as JSON: the file holds the whole of
/// the value it had or of the new one.
#[expect(clippy::disallowed_methods, reason = "the device's own files live outside the library")]
pub fn replace_json_file(path: &Path, value: &impl Serialize) -> io::Result<()> {
    let parent = path.parent().expect("a file of the device is in a directory");
    fs::create_dir_all(parent)?;
    let mut staged = tempfile::NamedTempFile::new_in(parent)?;
    serde_json::to_writer(&mut staged, value)?;
    staged.as_file().sync_all()?;
    staged.persist(path)?;
    Ok(())
}
