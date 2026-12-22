use std::{
    fs::{DirBuilder, File, OpenOptions},
    io,
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::Path,
};

#[expect(clippy::disallowed_methods, reason = "these directories are outside the library")]
pub fn open(path: &Path) -> io::Result<(File, libc::uid_t)> {
    match DirBuilder::new().mode(0o700).create(path) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    let directory = OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
        .open(path)?;
    let owner = effective_uid();
    let metadata = directory.metadata()?;
    if metadata.uid() != owner || metadata.mode() & 0o777 != 0o700 {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            format!("The directory {} must be private and belong to this user", path.display()),
        ));
    }
    Ok((directory, owner))
}

pub(crate) fn effective_uid() -> libc::uid_t {
    // geteuid has no pointer arguments and cannot fail.
    unsafe { libc::geteuid() }
}
