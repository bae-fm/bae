use std::{env, io, path::PathBuf};

use bae_gpui::diagnostics::{self, BugEvent, CrashBuild, CrashCapture};

use crate::native_capture::Session;

pub(super) fn start_capture() -> io::Result<Option<Box<dyn CrashCapture>>> {
    let build = CrashBuild::stamped(
        option_env!("BAE_SENTRY_DSN"),
        option_env!("BAE_VERSION"),
        option_env!("BAE_GIT_COMMIT"),
    )?;
    let database = crash_database()?;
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
fn crash_database() -> io::Result<PathBuf> {
    let directory = env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|path| path.is_absolute())
        .ok_or_else(|| io::Error::other("Could not find the home directory for crash reports"))?
        .join(".bae-crashes");
    bae_gpui::private_directory::open(&directory)?;
    Ok(directory)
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
    std::fs::create_dir_all(&directory)?;
    Ok(directory)
}
