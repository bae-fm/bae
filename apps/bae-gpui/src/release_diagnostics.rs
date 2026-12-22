use std::{env, fs, io, path::PathBuf};

use bae_gpui::diagnostics::{self, BugEvent, CrashCapture};

use crate::native_capture::Session;

pub(super) fn start_capture() -> io::Result<Option<Box<dyn CrashCapture>>> {
    let dsn = configured(option_env!("BAE_SENTRY_DSN"), "BAE_SENTRY_DSN")?;
    let version = configured(option_env!("BAE_VERSION"), "BAE_VERSION")?;
    let commit = configured(option_env!("BAE_GIT_COMMIT"), "BAE_GIT_COMMIT")?;
    let executable = env::current_exe()?;
    let installed = executable
        .parent()
        .ok_or_else(|| io::Error::other("The executable has no installation directory"))?;
    let database = crash_database()?;
    let session = Session::start(installed, &database, dsn, version, commit)?;
    Ok(Some(Box::new(session)))
}

fn configured(value: Option<&'static str>, key: &str) -> io::Result<&'static str> {
    value
        .filter(|value| !value.trim().is_empty() && !value.starts_with('{'))
        .ok_or_else(|| io::Error::other(format!("The release did not set {key}")))
}

impl CrashCapture for Session {
    fn capture(&mut self, event: BugEvent<'_>) {
        if let Err(error) = self.capture(event.operation, event.detail, event.stack) {
            diagnostics::log_failure("Send a bug report", &error);
        }
    }

    fn close(self: Box<Self>) -> io::Result<()> {
        (*self).close()
    }
}

#[cfg(target_os = "linux")]
#[expect(clippy::disallowed_methods, reason = "the crash database is outside the library")]
fn crash_database() -> io::Result<PathBuf> {
    use std::os::unix::fs::{DirBuilderExt, MetadataExt};

    let directory = env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::other("Could not find the home directory for crash reports"))?
        .join(".bae-crashes");
    match fs::DirBuilder::new().mode(0o700).create(&directory) {
        Ok(()) => {}
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
        Err(error) => return Err(error),
    }
    let metadata = fs::symlink_metadata(&directory)?;
    // SAFETY: geteuid has no preconditions.
    let user = unsafe { libc::geteuid() };
    if metadata.is_dir() && metadata.uid() == user && metadata.mode() & 0o777 == 0o700 {
        Ok(directory)
    } else {
        Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "The crash database directory must be private and owned by this user",
        ))
    }
}

#[cfg(windows)]
#[expect(clippy::disallowed_methods, reason = "the crash database is outside the library")]
fn crash_database() -> io::Result<PathBuf> {
    let directory = env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| {
            io::Error::other("Could not find the local app data directory for crash reports")
        })?
        .join("bae-crashes");
    // Local AppData supplies the user's private access control list.
    fs::create_dir_all(&directory)?;
    Ok(directory)
}
