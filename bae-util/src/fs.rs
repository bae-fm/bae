/// The content hash for a host-provided file whose bytes are already held for
/// `put_file`. Coven owns hashing user-provided files during their preparation.
pub fn hash_bytes(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    hex::encode(Sha256::digest(bytes))
}

/// `error` with the path it happened at in its text: a bare "Permission denied"
/// or "Access is denied" names no file, and a user report of it is
/// undiagnosable. The kind is kept.
pub fn io_error_at(path: &std::path::Path, error: std::io::Error) -> std::io::Error {
    std::io::Error::new(error.kind(), format!("{}: {error}", path.display()))
}

/// Writes `contents` to `path`, making its folder first, and leaves the file
/// alone when it already holds these bytes, so a build that watches the file's
/// timestamp does not redo what did not change. For the dev tools that generate
/// files in the repo, never for a library's files, which go through coven.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: a dev tool's generated files in the repo, never a library's"
)]
pub fn write_if_changed(path: &std::path::Path, contents: &str) -> std::io::Result<()> {
    if std::fs::read(path).is_ok_and(|existing| existing == contents.as_bytes()) {
        return Ok(());
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|error| io_error_at(parent, error))?;
    }
    std::fs::write(path, contents).map_err(|error| io_error_at(path, error))
}

#[cfg(test)]
#[path = "fs_tests.rs"]
mod tests;
