use std::ffi::{CStr, OsStr};
use std::fs::{self, DirBuilder, File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
#[cfg(target_os = "linux")]
use std::mem;
use std::mem::MaybeUninit;
use std::os::fd::AsRawFd;
#[cfg(target_os = "linux")]
use std::os::fd::FromRawFd;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{DirBuilderExt, FileTypeExt, MetadataExt, OpenOptionsExt};
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::{Path, PathBuf};
use std::ptr;
use std::thread;
use std::time::{Duration, Instant};

use super::{remaining, EXCHANGE_LIMIT};

const DIRECTORY: &str = ".bae-instance";
const SOCKET: &str = "launch.sock";

pub(super) struct Scope {
    #[cfg(target_os = "linux")]
    directory: File,
    #[cfg(not(target_os = "linux"))]
    path: PathBuf,
    owner: libc::uid_t,
}

impl Scope {
    #[expect(clippy::disallowed_methods, reason = "the instance directory is outside the library")]
    pub(super) fn open(home: &Path) -> io::Result<Self> {
        let path = home.join(DIRECTORY);
        match DirBuilder::new().mode(0o700).create(&path) {
            Ok(()) => {}
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
            Err(error) => return Err(error),
        }
        let directory = OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW)
            .open(&path)?;
        let owner = effective_uid();
        let metadata = directory.metadata()?;
        if metadata.uid() != owner || metadata.mode() & 0o7777 != 0o700 {
            return Err(permission(
                "the local launch directory must be private and owned by this user",
            ));
        }
        Ok(Self {
            #[cfg(target_os = "linux")]
            directory,
            #[cfg(not(target_os = "linux"))]
            path,
            owner,
        })
    }

    #[cfg(target_os = "linux")]
    fn path(&self, name: &str) -> PathBuf {
        // The descriptor refers to the checked directory and keeps the socket
        // address within sun_path even when the home path is long.
        PathBuf::from(format!("/proc/self/fd/{}", self.directory.as_raw_fd())).join(name)
    }

    #[cfg(not(target_os = "linux"))]
    fn path(&self, name: &str) -> PathBuf {
        self.path.join(name)
    }

    #[expect(clippy::disallowed_methods, reason = "the process lock files are outside the library")]
    fn lock_file(&self, name: &str) -> io::Result<File> {
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
            .open(self.path(name))?;
        let metadata = file.metadata()?;
        if !metadata.is_file()
            || metadata.uid() != self.owner
            || metadata.mode() & 0o7777 != 0o600
            || metadata.nlink() != 1
        {
            return Err(permission(
                "the local launch lock must be a private file owned by this user",
            ));
        }
        Ok(file)
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the desktop instance lock runs on Linux and macOS"
    )]
    pub(super) fn election_lock(&self, deadline: Instant) -> io::Result<File> {
        let file = self.lock_file("election.lock")?;
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(file),
                Err(TryLockError::WouldBlock) => {
                    thread::sleep(remaining(deadline)?.min(Duration::from_millis(5)));
                }
                Err(TryLockError::Error(error)) => return Err(error),
            }
        }
    }

    #[expect(
        clippy::disallowed_methods,
        reason = "the desktop instance lock runs on Linux and macOS"
    )]
    pub(super) fn lifetime_lock(&self) -> io::Result<Option<File>> {
        let file = self.lock_file("player.lock")?;
        match file.try_lock() {
            Ok(()) => Ok(Some(file)),
            Err(TryLockError::WouldBlock) => Ok(None),
            Err(TryLockError::Error(error)) => Err(error),
        }
    }

    #[expect(clippy::disallowed_methods, reason = "the launch socket is outside the library")]
    pub(super) fn listen(&self) -> io::Result<(Listener, Stop)> {
        let path = self.path(SOCKET);
        match fs::symlink_metadata(&path) {
            Ok(metadata) if metadata.file_type().is_socket() && metadata.uid() == self.owner => {
                fs::remove_file(&path)?;
            }
            Ok(_) => return Err(permission("the local launch endpoint is not this user's socket")),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
        let (stop, stopped) = UnixStream::pair()?;
        let socket = UnixListener::bind(path)?;
        socket.set_nonblocking(true)?;
        Ok((Listener { socket, stopped, owner: self.owner }, Stop { _signal: stop }))
    }

    pub(super) fn connect(&self, deadline: Instant) -> io::Result<Stream> {
        remaining(deadline)?;
        let stream = connect(&self.path(SOCKET))?;
        authenticate(&stream, self.owner)?;
        Ok(Stream { stream, deadline })
    }
}

pub(super) struct Stop {
    _signal: UnixStream,
}

pub(super) struct Listener {
    socket: UnixListener,
    stopped: UnixStream,
    owner: libc::uid_t,
}

impl Listener {
    pub(super) fn accept(&self) -> io::Result<Option<Stream>> {
        loop {
            let mut ready = [
                libc::pollfd { fd: self.stopped.as_raw_fd(), events: libc::POLLIN, revents: 0 },
                libc::pollfd { fd: self.socket.as_raw_fd(), events: libc::POLLIN, revents: 0 },
            ];
            // poll borrows the two initialized descriptors until it returns.
            if unsafe { libc::poll(ready.as_mut_ptr(), ready.len() as libc::nfds_t, -1) } < 0 {
                let error = io::Error::last_os_error();
                if error.kind() == io::ErrorKind::Interrupted {
                    continue;
                }
                return Err(error);
            }
            if ready[0].revents != 0 {
                return Ok(None);
            }
            let (stream, _) = match self.socket.accept() {
                Ok(connection) => connection,
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
                    ) =>
                {
                    continue
                }
                Err(error) => return Err(error),
            };
            if let Err(error) = authenticate(&stream, self.owner) {
                tracing::warn!(%error, "refused local launch peer");
                continue;
            }
            return Ok(Some(Stream { stream, deadline: Instant::now() + EXCHANGE_LIMIT }));
        }
    }
}

pub(super) struct Stream {
    stream: UnixStream,
    deadline: Instant,
}

impl Read for Stream {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        self.stream.set_read_timeout(Some(remaining(self.deadline)?))?;
        self.stream.read(buffer)
    }
}

impl Write for Stream {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        self.stream.set_write_timeout(Some(remaining(self.deadline)?))?;
        self.stream.write(buffer)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.stream.flush()
    }
}

#[cfg(target_os = "linux")]
fn connect(path: &Path) -> io::Result<UnixStream> {
    // socket returns ownership of the descriptor on success.
    let fd = unsafe {
        libc::socket(libc::AF_UNIX, libc::SOCK_STREAM | libc::SOCK_NONBLOCK | libc::SOCK_CLOEXEC, 0)
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // The descriptor is new and owned by this call.
    let stream = unsafe { UnixStream::from_raw_fd(fd) };
    // A zeroed sockaddr_un has a valid empty C pathname and initialized padding.
    let mut address: libc::sockaddr_un = unsafe { mem::zeroed() };
    address.sun_family = libc::AF_UNIX as libc::sa_family_t;
    let path = path.as_os_str().as_bytes();
    if path.len() >= address.sun_path.len() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "local launch socket path is too long",
        ));
    }
    for (slot, byte) in address.sun_path.iter_mut().zip(path) {
        *slot = *byte as libc::c_char;
    }
    let length = mem::offset_of!(libc::sockaddr_un, sun_path) + path.len() + 1;
    // The initialized sockaddr_un remains valid through connect.
    if unsafe { libc::connect(fd, ptr::from_ref(&address).cast(), length as libc::socklen_t) } < 0 {
        return Err(io::Error::last_os_error());
    }
    stream.set_nonblocking(false)?;
    Ok(stream)
}

#[cfg(not(target_os = "linux"))]
fn connect(path: &Path) -> io::Result<UnixStream> {
    UnixStream::connect(path)
}

fn authenticate(stream: &UnixStream, owner: libc::uid_t) -> io::Result<()> {
    if peer_uid(stream)? != owner {
        return Err(permission("the local launch peer belongs to another user"));
    }
    Ok(())
}

#[cfg(target_os = "linux")]
fn peer_uid(stream: &UnixStream) -> io::Result<libc::uid_t> {
    let mut credentials = MaybeUninit::<libc::ucred>::uninit();
    let expected = mem::size_of::<libc::ucred>() as libc::socklen_t;
    let mut length = expected;
    // getsockopt writes up to length bytes to the credential buffer.
    if unsafe {
        libc::getsockopt(
            stream.as_raw_fd(),
            libc::SOL_SOCKET,
            libc::SO_PEERCRED,
            credentials.as_mut_ptr().cast(),
            &mut length,
        )
    } < 0
    {
        return Err(io::Error::last_os_error());
    }
    if length != expected {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the local launch peer has incomplete credentials",
        ));
    }
    // The successful call initialized the full credential record.
    Ok(unsafe { credentials.assume_init() }.uid)
}

#[cfg(not(target_os = "linux"))]
fn peer_uid(stream: &UnixStream) -> io::Result<libc::uid_t> {
    let mut uid = 0;
    let mut gid = 0;
    // getpeereid borrows the socket and both initialized output values.
    if unsafe { libc::getpeereid(stream.as_raw_fd(), &mut uid, &mut gid) } != 0 {
        return Err(io::Error::last_os_error());
    }
    Ok(uid)
}

fn permission(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, message)
}

fn effective_uid() -> libc::uid_t {
    // geteuid has no pointer arguments and cannot fail.
    unsafe { libc::geteuid() }
}

pub(super) fn account_home() -> io::Result<PathBuf> {
    let uid = effective_uid();
    let mut bytes = vec![0; 4096];
    loop {
        let mut record = MaybeUninit::<libc::passwd>::uninit();
        let mut result = ptr::null_mut();
        // getpwuid_r borrows the record and buffer and points result into them on success.
        let status = unsafe {
            libc::getpwuid_r(uid, record.as_mut_ptr(), bytes.as_mut_ptr(), bytes.len(), &mut result)
        };
        match status {
            0 if result.is_null() => {
                return Err(io::Error::new(
                    io::ErrorKind::NotFound,
                    "the user has no account record",
                ))
            }
            0 => {
                // pw_dir is a NUL-terminated string in the live lookup buffer.
                let home = unsafe { CStr::from_ptr((*result).pw_dir) };
                let home = PathBuf::from(OsStr::from_bytes(home.to_bytes()));
                if !home.is_absolute() {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "the account has no absolute home directory",
                    ));
                }
                return Ok(home);
            }
            libc::ERANGE if bytes.len() < 1 << 20 => bytes.resize(bytes.len() * 2, 0),
            status => return Err(io::Error::from_raw_os_error(status)),
        }
    }
}
