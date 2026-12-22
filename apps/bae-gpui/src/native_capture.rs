use std::{
    ffi::{c_char, c_int, CString},
    io,
    path::Path,
};

#[cfg(unix)]
type PathChar = c_char;
#[cfg(windows)]
type PathChar = u16;

type Init = unsafe extern "C" fn(
    *const c_char,
    *const c_char,
    *const c_char,
    *const c_char,
    *const PathChar,
    *const PathChar,
) -> c_int;
type Capture = unsafe extern "C" fn(*const c_char, *const c_char, *const c_char) -> c_int;
type Close = unsafe extern "C" fn() -> c_int;

const LIBRARY: &str =
    if cfg!(windows) { "bae_crash_capture.dll" } else { "libbae_crash_capture.so" };
const HANDLER: &str = if cfg!(windows) { "crashpad_handler.exe" } else { "crashpad_handler" };

pub(crate) struct Session {
    // Windows retains Crashpad's exception filter after close. Keep the
    // successfully initialized library mapped until the process exits.
    capture: Capture,
    close: Close,
}

impl Session {
    #[expect(clippy::disallowed_methods, reason = "the handler is an installed executable")]
    pub(crate) fn start(
        installed: &Path,
        database: &Path,
        dsn: &str,
        version: &str,
        commit: &str,
    ) -> io::Result<Self> {
        if !installed.is_absolute() || !database.is_absolute() {
            return Err(io::Error::other("Crash reporting requires absolute paths"));
        }
        let dsn = CString::new(dsn)?;
        let release = CString::new(format!("bae@{version}+{commit}"))?;
        let dist = CString::new(format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH))?;
        let commit = CString::new(commit)?;
        let handler = installed.join(HANDLER);
        if !handler.metadata()?.is_file() {
            return Err(io::Error::other("The installed crash handler is not a file"));
        }
        let handler = encode_path(&handler)?;
        let database = encode_path(database)?;

        // SAFETY: The release installs this library beside the executable.
        // The isolated test uses the same library from Bazel's runfiles.
        let library = unsafe { libloading::Library::new(installed.join(LIBRARY)) }
            .map_err(io::Error::other)?;
        // SAFETY: The symbols and signatures match the pinned build of sentry.c.
        let (init, capture, close) = unsafe {
            (
                *library.get::<Init>(b"bae_crash_init\0").map_err(io::Error::other)?,
                *library.get::<Capture>(b"bae_crash_event\0").map_err(io::Error::other)?,
                *library.get::<Close>(b"bae_crash_close\0").map_err(io::Error::other)?,
            )
        };
        // SAFETY: The pointers are NUL-terminated and valid until init returns.
        // The elected process starts one session and serializes its calls.
        let result = unsafe {
            init(
                dsn.as_ptr(),
                release.as_ptr(),
                dist.as_ptr(),
                commit.as_ptr(),
                database.as_ptr(),
                handler.as_ptr(),
            )
        };
        if result != 0 {
            return Err(io::Error::other(format!(
                "Sentry Native initialization returned {result}"
            )));
        }
        std::mem::forget(library);
        Ok(Self { capture, close })
    }

    pub(crate) fn capture(&mut self, operation: &str, detail: &str, stack: &str) -> io::Result<()> {
        let operation = CString::new(operation)?;
        let detail = CString::new(detail)?;
        let stack = CString::new(stack)?;
        // SAFETY: These strings live through the call and the SDK takes copies.
        let result = unsafe { (self.capture)(operation.as_ptr(), detail.as_ptr(), stack.as_ptr()) };
        if result == 0 {
            Ok(())
        } else {
            Err(io::Error::other("Sentry Native rejected the bug report"))
        }
    }

    pub(crate) fn close(self) -> io::Result<()> {
        // SAFETY: Consuming the session prevents calls after close.
        if unsafe { (self.close)() } == 0 {
            Ok(())
        } else {
            Err(io::Error::other("Sentry Native could not flush its reports before shutdown"))
        }
    }
}

#[cfg(unix)]
fn encode_path(path: &Path) -> io::Result<Vec<PathChar>> {
    use std::os::unix::ffi::OsStrExt;
    Ok(CString::new(path.as_os_str().as_bytes())?
        .into_bytes_with_nul()
        .into_iter()
        .map(|byte| byte as PathChar)
        .collect())
}

#[cfg(windows)]
fn encode_path(path: &Path) -> io::Result<Vec<PathChar>> {
    use std::os::windows::ffi::OsStrExt;
    let mut wide: Vec<_> = path.as_os_str().encode_wide().collect();
    if wide.contains(&0) {
        return Err(io::Error::other("A crash reporting path contains a NUL"));
    }
    wide.push(0);
    Ok(wide)
}
