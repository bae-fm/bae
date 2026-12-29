use std::{
    ffi::{c_char, c_int, CString},
    io,
    path::Path,
    time::Duration,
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
    u64,
) -> c_int;
type Capture = unsafe extern "C" fn(
    *const c_char,
    *const c_char,
    *const *const c_char,
    *const *const c_char,
    usize,
    *const usize,
    usize,
) -> c_int;
type Close = unsafe extern "C" fn(u64) -> c_int;

pub(crate) const LIBRARY: &str =
    if cfg!(windows) { "bae_crash_capture.dll" } else { "libbae_crash_capture.so" };
const HANDLER: &str = if cfg!(windows) { "crashpad_handler.exe" } else { "crashpad_handler" };

pub(crate) struct Session {
    // Windows retains Crashpad's exception filter after close. Keep the
    // successfully initialized library mapped until the process exits.
    capture: Capture,
    pub(crate) close: Close,
    timeout_ms: u64,
}

impl Session {
    /// Start capture. A close of the session waits at most `timeout` for the queued
    /// reports to be sent, and then at most `timeout` again for the sender to stop.
    #[expect(clippy::disallowed_methods, reason = "the handler is an installed executable")]
    pub(crate) fn start(
        database: &Path,
        dsn: &str,
        version: &str,
        commit: &str,
        timeout: Duration,
    ) -> io::Result<Self> {
        let timeout_ms = u64::try_from(timeout.as_millis()).map_err(io::Error::other)?;
        let executable = std::env::current_exe()?;
        let installed = executable
            .parent()
            .ok_or_else(|| io::Error::other("The executable has no installation directory"))?;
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

        // SAFETY: Bazel places the capture library beside the release and test
        // executables. Load it by absolute path.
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
                timeout_ms,
            )
        };
        if result != 0 {
            return Err(io::Error::other(format!(
                "Sentry Native initialization returned {result}"
            )));
        }
        std::mem::forget(library);
        Ok(Self { capture, close, timeout_ms })
    }

    /// Send a bug report. `fields` are the names and values of what it says of its
    /// error, and `addresses` are the frames of its stack, innermost first.
    pub(crate) fn capture(
        &mut self,
        operation: &str,
        detail: &str,
        fields: &[(&str, &str)],
        addresses: &[usize],
    ) -> io::Result<()> {
        let operation = CString::new(operation)?;
        let detail = CString::new(detail)?;
        let names = c_strings(fields.iter().map(|(name, _)| *name))?;
        let values = c_strings(fields.iter().map(|(_, value)| *value))?;
        let name_pointers: Vec<_> = names.iter().map(|name| name.as_ptr()).collect();
        let value_pointers: Vec<_> = values.iter().map(|value| value.as_ptr()).collect();
        // SAFETY: The strings, the arrays of them and the addresses live through the
        // call, and the SDK takes copies. Both arrays have `fields.len()` strings.
        let result = unsafe {
            (self.capture)(
                operation.as_ptr(),
                detail.as_ptr(),
                name_pointers.as_ptr(),
                value_pointers.as_ptr(),
                fields.len(),
                addresses.as_ptr(),
                addresses.len(),
            )
        };
        if result == 0 {
            Ok(())
        } else {
            Err(io::Error::other("Sentry Native rejected the bug report"))
        }
    }

    pub(crate) fn close(self) -> io::Result<()> {
        // SAFETY: Consuming the session prevents calls after close.
        if unsafe { (self.close)(self.timeout_ms) } == 0 {
            Ok(())
        } else {
            Err(io::Error::other("Sentry Native could not flush its reports before shutdown"))
        }
    }
}

fn c_strings<'a>(texts: impl Iterator<Item = &'a str>) -> io::Result<Vec<CString>> {
    texts.map(|text| CString::new(text).map_err(io::Error::from)).collect()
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
