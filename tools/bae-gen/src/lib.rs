//! What bae's generators (loc-gen, theme-gen) share. It depends on nothing but
//! std, so a generator builds without the library's dependencies.

use std::io;
use std::path::Path;

/// Writes `contents` to `path`, making its folder first, and leaves the file
/// alone when it already holds these bytes, so a build that watches the file's
/// timestamp does not redo what did not change. The error's text names the
/// path.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: a dev tool's generated files in the repo, never a library's"
)]
pub fn write_if_changed(path: &Path, contents: &str) -> io::Result<()> {
    if std::fs::read(path).is_ok_and(|existing| existing == contents.as_bytes()) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| error_at(parent, error))?;
    }
    std::fs::write(path, contents).map_err(|error| error_at(path, error))
}

fn error_at(path: &Path, error: io::Error) -> io::Error {
    io::Error::new(error.kind(), format!("{}: {error}", path.display()))
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
