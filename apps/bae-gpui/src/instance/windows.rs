mod security;

use std::ffi::{OsStr, OsString};
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::os::windows::io::{AsRawHandle, OwnedHandle};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::Arc;
use std::time::Instant;

use coven::FileLock;
use sha2::{Digest, Sha256};
use windows_sys::Win32::{
    Foundation::{
        ERROR_ALREADY_EXISTS, ERROR_BROKEN_PIPE, ERROR_IO_PENDING, ERROR_NOT_FOUND, ERROR_NO_DATA,
        ERROR_OPERATION_ABORTED, ERROR_PIPE_BUSY, ERROR_PIPE_CONNECTED, ERROR_PIPE_NOT_CONNECTED,
        ERROR_SEM_TIMEOUT, GENERIC_READ, GENERIC_WRITE, HANDLE, WAIT_FAILED, WAIT_OBJECT_0,
        WAIT_TIMEOUT,
    },
    Storage::FileSystem::{
        CreateDirectoryW, CreateFileW, GetFileInformationByHandle, ReadFile, WriteFile,
        BY_HANDLE_FILE_INFORMATION, FILE_ATTRIBUTE_DIRECTORY, FILE_ATTRIBUTE_REPARSE_POINT,
        FILE_FLAG_BACKUP_SEMANTICS, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_FLAG_OPEN_REPARSE_POINT,
        FILE_FLAG_OVERLAPPED, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_ALWAYS, OPEN_EXISTING,
        PIPE_ACCESS_DUPLEX, READ_CONTROL, SECURITY_IDENTIFICATION, SECURITY_SQOS_PRESENT,
    },
    System::{
        Pipes::{
            ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe, GetNamedPipeClientProcessId,
            GetNamedPipeServerProcessId, WaitNamedPipeW, PIPE_REJECT_REMOTE_CLIENTS,
            PIPE_TYPE_BYTE,
        },
        Threading::{CreateEventW, SetEvent, WaitForMultipleObjects, INFINITE},
        IO::{CancelIoEx, GetOverlappedResult, OVERLAPPED},
    },
    UI::{Shell::GetUserProfileDirectoryW, WindowsAndMessaging::AllowSetForegroundWindow},
};

use self::security::{
    authenticate, current_sid, current_token, verify_private, wide, PrivateAccess,
};
use crate::windows_handle::owned;

use super::{
    exchange_timeout, permission, remaining, try_exclusive_lock, wait_for_exclusive_lock,
    EXCHANGE_LIMIT,
};

pub(super) fn account_home() -> io::Result<PathBuf> {
    let token = current_token()?;
    let mut path = vec![0; 32_768];
    let mut length = path.len() as u32;
    // The token and output buffer remain valid for the synchronous call.
    if unsafe { GetUserProfileDirectoryW(token.as_raw_handle(), path.as_mut_ptr(), &mut length) }
        == 0
    {
        return Err(io::Error::last_os_error());
    }
    let length =
        path.iter().position(|unit| *unit == 0).filter(|length| *length != 0).ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "invalid Windows profile path")
        })?;
    Ok(PathBuf::from(OsString::from_wide(&path[..length])))
}

pub(super) fn open_update_directory(path: &Path) -> io::Result<OwnedHandle> {
    open_private_directory(path, &current_sid()?, true)
}

fn open_private_directory(path: &Path, sid: &str, inherit: bool) -> io::Result<OwnedHandle> {
    let path_name = wide(path.as_os_str())?;
    let access = PrivateAccess::directory(sid, inherit)?;
    // Both inputs are live and the security attributes make the directory private.
    if unsafe { CreateDirectoryW(path_name.as_ptr(), &access.attributes()) } == 0 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(ERROR_ALREADY_EXISTS as i32) {
            return Err(error);
        }
    }
    // Opening the directory without delete sharing pins it while we use it.
    let directory = owned(unsafe {
        CreateFileW(
            path_name.as_ptr(),
            READ_CONTROL,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            null(),
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
            null_mut(),
        )
    })?;
    let info = file_information(&directory)?;
    if info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY == 0
        || info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
    {
        return Err(permission("the private directory must be a real directory"));
    }
    verify_private(&directory, sid)?;
    Ok(directory)
}

pub(super) struct Scope {
    path: PathBuf,
    _directory: OwnedHandle,
    sid: String,
    pipe: Vec<u16>,
}

impl Scope {
    #[expect(clippy::disallowed_methods, reason = "the instance directory is outside the library")]
    pub(super) fn open(home: &Path) -> io::Result<Self> {
        let home = fs::canonicalize(home)?;
        let sid = current_sid()?;
        let path = home.join(".bae-instance");
        let directory = open_private_directory(&path, &sid, false)?;

        // The digest keeps the name within Windows' 256-character pipe limit.
        // The security descriptor and the peer token checks enforce access.
        let mut digest = Sha256::new();
        for unit in home.as_os_str().encode_wide() {
            digest.update(unit.to_le_bytes());
        }
        let name = format!(r"\\.\pipe\bae-instance-{sid}-{:x}", digest.finalize());
        let pipe = wide(OsStr::new(&name))?;
        Ok(Self { path, _directory: directory, sid, pipe })
    }

    fn lock_file(&self, name: &str) -> io::Result<File> {
        let path = wide(self.path.join(name).as_os_str())?;
        let access = PrivateAccess::new(&self.sid)?;
        // OPEN_ALWAYS retains the existing file. The flags prevent following reparse points.
        let handle = owned(unsafe {
            CreateFileW(
                path.as_ptr(),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                &access.attributes(),
                OPEN_ALWAYS,
                FILE_FLAG_OPEN_REPARSE_POINT,
                null_mut(),
            )
        })?;
        let info = file_information(&handle)?;
        if info.dwFileAttributes & (FILE_ATTRIBUTE_DIRECTORY | FILE_ATTRIBUTE_REPARSE_POINT) != 0
            || info.nNumberOfLinks != 1
        {
            return Err(permission("the local launch lock must be a regular file with one name"));
        }
        verify_private(&handle, &self.sid)?;
        Ok(File::from(handle))
    }

    pub(super) fn election_lock(&self, deadline: Instant) -> io::Result<FileLock> {
        wait_for_exclusive_lock(self.lock_file("election.lock")?, deadline)
    }

    pub(super) fn lifetime_lock(&self) -> io::Result<Option<FileLock>> {
        try_exclusive_lock(self.lock_file("player.lock")?)
    }

    pub(super) fn listen(&self) -> io::Result<(Listener, Stop)> {
        let stop = Arc::new(event()?);
        let access = PrivateAccess::new(&self.sid)?;
        // Both inputs stay live until Win32 copies the name and access descriptor.
        let pipe = owned(unsafe {
            CreateNamedPipeW(
                self.pipe.as_ptr(),
                PIPE_ACCESS_DUPLEX | FILE_FLAG_FIRST_PIPE_INSTANCE | FILE_FLAG_OVERLAPPED,
                PIPE_TYPE_BYTE | PIPE_REJECT_REMOTE_CLIENTS,
                1,
                4096,
                4096,
                EXCHANGE_LIMIT.as_millis() as u32,
                &access.attributes(),
            )
        })?;
        Ok((
            Listener { pipe: Arc::new(pipe), stop: Arc::clone(&stop), sid: self.sid.clone() },
            Stop(stop),
        ))
    }

    pub(super) fn connect(&self, deadline: Instant) -> io::Result<Stream> {
        let pipe = loop {
            remaining(deadline)?;
            // The name is NUL-terminated. Identification-level QoS limits impersonation.
            let handle = owned(unsafe {
                CreateFileW(
                    self.pipe.as_ptr(),
                    GENERIC_READ | GENERIC_WRITE,
                    0,
                    null(),
                    OPEN_EXISTING,
                    FILE_FLAG_OVERLAPPED | SECURITY_SQOS_PRESENT | SECURITY_IDENTIFICATION,
                    null_mut(),
                )
            });
            match handle {
                Ok(pipe) => break pipe,
                Err(error) if error.raw_os_error() == Some(ERROR_PIPE_BUSY as i32) => {
                    // Windows signals when the previous client releases the pipe.
                    if unsafe { WaitNamedPipeW(self.pipe.as_ptr(), wait_time(deadline)?) } == 0 {
                        let error = io::Error::last_os_error();
                        return Err(if error.raw_os_error() == Some(ERROR_SEM_TIMEOUT as i32) {
                            exchange_timeout()
                        } else {
                            error
                        });
                    }
                }
                Err(error) => return Err(error),
            }
        };
        let mut server = 0;
        // The handle is the connected client end and the PID output is live.
        if unsafe { GetNamedPipeServerProcessId(pipe.as_raw_handle(), &mut server) } == 0 {
            return Err(io::Error::last_os_error());
        }
        let _process = authenticate(server, &self.sid)?;
        // Windows grants this only when the launcher already has foreground permission.
        if unsafe { AllowSetForegroundWindow(server) } == 0 {
            tracing::debug!(error = %io::Error::last_os_error(), "Windows refused foreground permission for the running player");
        }
        Ok(Stream { pipe: Arc::new(pipe), deadline, server: false })
    }
}

fn file_information(file: &OwnedHandle) -> io::Result<BY_HANDLE_FILE_INFORMATION> {
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // Win32 fills the record while the file handle remains live.
    if unsafe { GetFileInformationByHandle(file.as_raw_handle(), &mut info) } == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(info)
}

pub(super) struct Stop(Arc<OwnedHandle>);

impl Drop for Stop {
    fn drop(&mut self) {
        // The listener shares this event and closes it after the worker stops.
        if unsafe { SetEvent(self.0.as_raw_handle()) } == 0 {
            tracing::error!(error = %io::Error::last_os_error(), "could not stop the local launch listener");
        }
    }
}

pub(super) struct Listener {
    pipe: Arc<OwnedHandle>,
    stop: Arc<OwnedHandle>,
    sid: String,
}

impl Listener {
    pub(super) fn accept(&self) -> io::Result<Option<Stream>> {
        let handle = self.pipe.as_raw_handle();
        loop {
            match overlapped(handle, INFINITE, Some(&self.stop), |overlap| {
                // The pipe and the OVERLAPPED record remain live until completion.
                if unsafe { ConnectNamedPipe(handle, overlap) } != 0 {
                    return Ok(());
                }
                let error = io::Error::last_os_error();
                if error.raw_os_error() == Some(ERROR_PIPE_CONNECTED as i32) {
                    return Ok(());
                }
                Err(error)
            }) {
                Ok(Some(_)) => {}
                Ok(None) => return Ok(None),
                Err(error) if error.raw_os_error() == Some(ERROR_NO_DATA as i32) => {
                    tracing::debug!(%error, "local launch client disconnected before acceptance");
                    disconnect(handle);
                    continue;
                }
                Err(error) => return Err(error),
            }
            let stream = Stream {
                pipe: Arc::clone(&self.pipe),
                deadline: Instant::now() + EXCHANGE_LIMIT,
                server: true,
            };
            match self.authenticate_client(handle) {
                Ok(()) => return Ok(Some(stream)),
                Err(error) => tracing::warn!(%error, "refused local launch peer"),
            }
        }
    }

    fn authenticate_client(&self, handle: HANDLE) -> io::Result<()> {
        let mut pid = 0;
        // The handle is the connected server end and the PID output is live.
        if unsafe { GetNamedPipeClientProcessId(handle, &mut pid) } == 0 {
            return Err(io::Error::last_os_error());
        }
        authenticate(pid, &self.sid)?;
        Ok(())
    }
}

pub(super) struct Stream {
    pipe: Arc<OwnedHandle>,
    deadline: Instant,
    server: bool,
}

impl Stream {
    pub(super) fn finish_reply(&mut self) -> io::Result<()> {
        // DisconnectNamedPipe discards unread bytes. The client closes its
        // handle after reading the reply, which also bounds how long we wait.
        let mut unexpected = [0];
        if self.read(&mut unexpected)? != 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "data followed the launch request",
            ));
        }
        Ok(())
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        if self.server {
            disconnect(self.pipe.as_raw_handle());
        }
    }
}

impl Read for Stream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let handle = self.pipe.as_raw_handle();
        let length = buffer.len().min(u32::MAX as usize) as u32;
        let result = overlapped(handle, wait_time(self.deadline)?, None, |overlap| {
            // The operation borrows the buffer and its OVERLAPPED until completion.
            check(unsafe { ReadFile(handle, buffer.as_mut_ptr(), length, null_mut(), overlap) })
        });
        match result {
            Err(error) if closed_pipe(&error) => Ok(0),
            result => result.map(|count| count.expect("a pipe read uses no stop event") as usize),
        }
    }
}

impl Write for Stream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        let handle = self.pipe.as_raw_handle();
        let length = buffer.len().min(u32::MAX as usize) as u32;
        overlapped(handle, wait_time(self.deadline)?, None, |overlap| {
            // The operation borrows the buffer and its OVERLAPPED until completion.
            check(unsafe { WriteFile(handle, buffer.as_ptr(), length, null_mut(), overlap) })
        })
        .map(|count| count.expect("a pipe write uses no stop event") as usize)
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

fn disconnect(pipe: HANDLE) {
    // The handle owns the server end and remains valid for the call.
    if unsafe { DisconnectNamedPipe(pipe) } == 0 {
        let error = io::Error::last_os_error();
        if !closed_pipe(&error) {
            tracing::warn!(%error, "could not disconnect the local launch pipe");
        }
    }
}

fn closed_pipe(error: &io::Error) -> bool {
    matches!(
        error.raw_os_error().map(|code| code as u32),
        Some(ERROR_BROKEN_PIPE | ERROR_PIPE_NOT_CONNECTED | ERROR_NO_DATA)
    )
}

fn check(status: i32) -> io::Result<()> {
    if status == 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(())
}

fn event() -> io::Result<OwnedHandle> {
    // An unnamed, non-inherited event starts unsignaled and remains set until closed.
    owned(unsafe { CreateEventW(null(), 1, 0, null()) })
}

fn wait_time(deadline: Instant) -> io::Result<u32> {
    let nanos = remaining(deadline)?.as_nanos();
    Ok(nanos.div_ceil(1_000_000).min(u128::from(INFINITE - 1)) as u32)
}

fn overlapped(
    pipe: HANDLE,
    timeout: u32,
    stop: Option<&OwnedHandle>,
    start: impl FnOnce(*mut OVERLAPPED) -> io::Result<()>,
) -> io::Result<Option<u32>> {
    let ready = event()?;
    let mut overlap = OVERLAPPED { hEvent: ready.as_raw_handle(), ..OVERLAPPED::default() };
    match start(&mut overlap) {
        Ok(()) => return Ok(Some(overlap.InternalHigh as u32)),
        Err(error) if error.raw_os_error() == Some(ERROR_IO_PENDING as i32) => {}
        Err(error) => return Err(error),
    }
    let handles = [ready.as_raw_handle(), stop.map_or(null_mut(), AsRawHandle::as_raw_handle)];
    let count = if stop.is_some() { 2 } else { 1 };
    // The events and the array of their handles remain live for the wait.
    let wait = unsafe { WaitForMultipleObjects(count, handles.as_ptr(), 0, timeout) };
    if wait == WAIT_OBJECT_0 {
        return completed(pipe, &overlap).map(Some);
    }
    let failure = match wait {
        WAIT_TIMEOUT => Some(exchange_timeout()),
        WAIT_FAILED => Some(io::Error::last_os_error()),
        status if status == WAIT_OBJECT_0 + 1 => None,
        _ => Some(io::Error::other("unexpected result waiting on the local launch pipe")),
    };
    // Even after cancellation the kernel may touch both records until completion.
    if unsafe { CancelIoEx(pipe, &overlap) } == 0 {
        let error = io::Error::last_os_error();
        if error.raw_os_error() != Some(ERROR_NOT_FOUND as i32) {
            tracing::warn!(%error, "could not cancel local launch pipe I/O");
        }
    }
    match completed(pipe, &overlap) {
        Ok(count) => Ok(Some(count)),
        Err(error) if error.raw_os_error() == Some(ERROR_OPERATION_ABORTED as i32) => {
            failure.map_or(Ok(None), Err)
        }
        Err(error) => Err(error),
    }
}

fn completed(pipe: HANDLE, overlap: &OVERLAPPED) -> io::Result<u32> {
    let mut bytes = 0;
    // Await completion before the caller releases the OVERLAPPED or its I/O buffer.
    check(unsafe { GetOverlappedResult(pipe, overlap, &mut bytes, 1) })?;
    Ok(bytes)
}
