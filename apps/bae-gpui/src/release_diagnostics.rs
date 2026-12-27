use std::{env, ffi::OsString, io, path::PathBuf};

use bae_gpui::diagnostics::{self, BugEvent, CrashBuild, CrashCapture};

use crate::native_capture::Session;

/// The variable that names the folder the crash database is in.
#[cfg(target_os = "linux")]
const DATABASE_PARENT: &str = "HOME";
#[cfg(windows)]
const DATABASE_PARENT: &str = "LOCALAPPDATA";

pub(super) fn start_capture() -> io::Result<Option<Box<dyn CrashCapture>>> {
    let build = CrashBuild::stamped(
        option_env!("BAE_SENTRY_DSN"),
        option_env!("BAE_VERSION"),
        option_env!("BAE_GIT_COMMIT"),
    )?;
    let database = crash_database(env::var_os(DATABASE_PARENT))?;
    let session = Session::start(&database, build.dsn, build.version, build.commit)?;
    Ok(Some(Box::new(session)))
}

impl CrashCapture for Session {
    fn capture(&mut self, event: BugEvent<'_>) {
        let fields: Vec<_> = event.fields.iter().collect();
        let fields: Vec<_> = fields.iter().map(|(name, value)| (*name, value.as_str())).collect();
        if let Err(error) = self.capture(event.operation, event.detail, &fields, event.addresses) {
            diagnostics::log_failure("Send a bug report", &error);
        }
    }

    fn close(self: Box<Self>) -> io::Result<()> {
        (*self).close()
    }
}

#[cfg(target_os = "linux")]
pub(super) fn crash_database(home: Option<OsString>) -> io::Result<PathBuf> {
    let directory = home
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::other("Could not find the home directory for crash reports"))?
        .join(".bae-crashes");
    bae_gpui::private_directory::open(&directory)?;
    Ok(directory)
}

#[cfg(windows)]
#[expect(clippy::disallowed_methods, reason = "the crash database is outside the library")]
pub(super) fn crash_database(local_app_data: Option<OsString>) -> io::Result<PathBuf> {
    let directory = local_app_data
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| {
            io::Error::other("Could not find the local app data directory for crash reports")
        })?
        .join("bae-crashes");
    // Local AppData supplies the user's private access control list.
    std::fs::create_dir_all(&directory)?;
    Ok(directory)
}
