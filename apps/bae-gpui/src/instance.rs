//! Election and local open requests for the desktop player.

mod protocol;
#[cfg(test)]
mod tests;
#[cfg(unix)]
mod unix;
#[cfg(windows)]
mod windows;

use std::ffi::OsString;
use std::fs::{File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{mpsc, Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant};

use coven::{FileLock, LockMode};
use protocol::{Frame, Reply};
#[cfg(unix)]
use unix::{account_home, Listener, Scope, Stop};
#[cfg(windows)]
use windows::{account_home, Listener, Scope, Stop};

#[cfg(any(target_os = "linux", target_os = "windows"))]
pub(crate) fn update_account_home() -> io::Result<PathBuf> {
    account_home()
}

#[cfg(windows)]
pub(crate) fn open_private_update_dir(
    path: &Path,
) -> io::Result<std::os::windows::io::OwnedHandle> {
    windows::open_update_directory(path)
}

const EXCHANGE_LIMIT: Duration = Duration::from_secs(2);
const QUEUE_CAPACITY: usize = 16;

/// The edition compiled into the executable.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Edition {
    Bae,
    Baeium,
}

impl Edition {
    pub fn name(self) -> &'static str {
        match self {
            Self::Bae => "bae",
            Self::Baeium => "baeium",
        }
    }

    /// The ID that the app gives the system. The Linux packages (release/BUILD.bazel) and the
    /// Windows installer (scripts/pack-windows-app.ps1) write the same one.
    pub fn app_id(self) -> &'static str {
        match self {
            Self::Bae => "fm.bae.desktop-gpui",
            Self::Baeium => "fm.bae.desktop-gpui.baeium",
        }
    }
}

/// A launch's external-open arguments and the directory relative paths use.
/// An empty argument list requests window activation.
#[derive(Debug, Eq, PartialEq)]
pub struct OpenRequest {
    pub directory: PathBuf,
    pub arguments: Vec<OsString>,
}

impl OpenRequest {
    /// The files and folders a launch names. No running player takes a dev reset, so
    /// `--dev-reset` and its profile are none of them.
    pub fn from_launch(directory: PathBuf, arguments: impl IntoIterator<Item = OsString>) -> Self {
        let (arguments, _dev_reset) = parse_launch(arguments);
        Self { directory, arguments }
    }
}

/// A launch's files and folders and, when it has `--dev-reset`, the profile that follows the
/// first one. No option follows `--`.
fn parse_launch(
    arguments: impl IntoIterator<Item = OsString>,
) -> (Vec<OsString>, Option<Option<OsString>>) {
    let mut arguments = arguments.into_iter().peekable();
    let mut options = true;
    let mut external = Vec::new();
    let mut dev_reset = None;
    while let Some(argument) = arguments.next() {
        if options && argument == "--" {
            options = false;
        } else if options && argument == "--dev-reset" {
            let profile = arguments.next_if(|next| !next.as_encoded_bytes().starts_with(b"--"));
            dev_reset.get_or_insert(profile);
        } else if !options || !argument.as_encoded_bytes().starts_with(b"--") {
            external.push(argument);
        }
    }
    (external, dev_reset)
}

/// The profile file a `--dev-reset <profile>` launch names. Fails when the launch names no
/// profile after it.
#[cfg(all(feature = "dev-reset", unix))]
pub fn dev_reset_profile(arguments: &[OsString]) -> io::Result<Option<String>> {
    let (_external, Some(profile)) = parse_launch(arguments.iter().cloned()) else {
        return Ok(None);
    };
    let profile = profile
        .and_then(|profile| profile.into_string().ok())
        .ok_or_else(|| io::Error::other("--dev-reset needs a profile path"))?;
    Ok(Some(profile))
}

#[derive(Debug, thiserror::Error)]
pub enum LaunchError {
    #[error("the running player is {0:?}")]
    OtherEdition(Edition),
    #[error("the player rejected the request: {0}")]
    Rejected(&'static str),
    #[error("the player may have accepted the request: {0}")]
    Uncertain(#[source] io::Error),
    #[error("could not hand the launch to the player: {0}")]
    Handoff(#[source] io::Error),
    #[error("could not set up the local player: {0}")]
    Setup(#[source] io::Error),
}

/// The elected launch holds the right to start the host. Other launches have
/// received confirmation that the elected copy queued their request.
pub enum Launch {
    Primary(Primary),
    Forwarded,
}

/// The local listener and lifetime lock, retained through library shutdown.
pub struct Primary {
    requests: async_channel::Receiver<OpenRequest>,
    listener_error: async_channel::Receiver<io::Error>,
    accepting: Arc<Mutex<bool>>,
    worker: Option<(Stop, JoinHandle<()>)>,
    _lifetime: FileLock,
}

impl Primary {
    /// Receive the first and later open requests in the order they entered.
    pub async fn next_request(&self) -> io::Result<OpenRequest> {
        match self.requests.recv().await {
            Ok(request) => Ok(request),
            Err(_) => Err(match self.listener_error.try_recv() {
                Ok(error) => error,
                Err(closed) => io::Error::other(closed),
            }),
        }
    }

    /// Whether later launches get in. A quit refuses them from its start, and a cancelled quit
    /// takes them again.
    pub fn set_accepting(&self, accepting: bool) {
        *self.accepting.lock().expect("the instance worker releases the queue lock") = accepting;
    }
}

impl Drop for Primary {
    fn drop(&mut self) {
        if let Some((stop, worker)) = self.worker.take() {
            drop(stop);
            if worker.join().is_err() {
                tracing::error!("local launch listener panicked");
            }
        }
    }
}

/// Elect the player for the current account's home directory.
pub fn launch(edition: Edition, request: OpenRequest) -> Result<Launch, LaunchError> {
    let home = account_home().map_err(LaunchError::Setup)?;
    launch_in(&home, edition, request, Instant::now() + EXCHANGE_LIMIT)
}

/// Elect the player in the smoke test's private home.
#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
pub fn launch_in_test_home(home: &Path, edition: Edition) -> Result<Launch, LaunchError> {
    let request = OpenRequest::from_launch(home.to_path_buf(), []);
    launch_in(home, edition, request, Instant::now() + EXCHANGE_LIMIT)
}

fn launch_in(
    home: &Path,
    edition: Edition,
    request: OpenRequest,
    deadline: Instant,
) -> Result<Launch, LaunchError> {
    let scope = Scope::open(home).map_err(LaunchError::Setup)?;
    let frame = Frame::encode(&request).map_err(LaunchError::Setup)?;
    let mut request = Some(request);

    let failure = match elect(&scope, edition, deadline, &mut request)? {
        Some(primary) => return Ok(Launch::Primary(primary)),
        None => match forward(&scope, edition, deadline, &frame) {
            Ok(()) => return Ok(Launch::Forwarded),
            Err(failure @ (LaunchError::Handoff(_) | LaunchError::Rejected(_))) => failure,
            Err(failure) => return Err(failure),
        },
    };

    tracing::warn!(%failure, "retrying local launch election");
    match elect(&scope, edition, deadline, &mut request) {
        Ok(Some(primary)) => Ok(Launch::Primary(primary)),
        Ok(None) if Instant::now() < deadline => {
            forward(&scope, edition, deadline, &frame)?;
            Ok(Launch::Forwarded)
        }
        Ok(None) => Err(failure),
        Err(LaunchError::Setup(error)) if error.kind() == io::ErrorKind::TimedOut => {
            tracing::debug!(%error, "local launch election reached its deadline");
            Err(failure)
        }
        Err(error) => Err(error),
    }
}

fn try_exclusive_lock(file: File) -> io::Result<Option<FileLock>> {
    match FileLock::try_lock(file, LockMode::Exclusive) {
        Ok(lock) => Ok(Some(lock)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

#[expect(
    clippy::disallowed_methods,
    reason = "the launch waits for the lock result or for the worker to drop its sender"
)]
fn wait_for_exclusive_lock(file: File, deadline: Instant) -> io::Result<FileLock> {
    if let Some(lock) = try_exclusive_lock(file.try_clone()?)? {
        return Ok(lock);
    }
    remaining(deadline)?;
    let (sender, receiver) = mpsc::sync_channel(1);
    let worker = thread::Builder::new().name("launch-election".into()).spawn(move || {
        let result = FileLock::lock(file, LockMode::Exclusive);
        if let Err(expired) = sender.send(result) {
            // The launch stopped waiting. Release the lock when the OS grants it.
            drop(expired);
        }
    })?;
    let result = match receiver.recv_timeout(remaining(deadline)?) {
        Ok(result) => result,
        Err(mpsc::RecvTimeoutError::Timeout) => Err(exchange_timeout()),
        Err(error) => Err(io::Error::other(error)),
    };
    drop(worker);
    result
}

#[expect(
    clippy::disallowed_methods,
    reason = "election starts before app diagnostics, and unwinding the listener closes the request queue"
)]
fn elect(
    scope: &Scope,
    edition: Edition,
    deadline: Instant,
    request: &mut Option<OpenRequest>,
) -> Result<Option<Primary>, LaunchError> {
    let _election = scope.election_lock(deadline).map_err(LaunchError::Setup)?;
    let Some(lifetime) = scope.lifetime_lock().map_err(LaunchError::Setup)? else {
        return Ok(None);
    };

    let (sender, requests) = async_channel::bounded(QUEUE_CAPACITY);
    sender
        .try_send(request.take().expect("election consumes the request when it wins"))
        .expect("the new request queue has room for the first launch");
    let accepting = Arc::new(Mutex::new(true));
    let (report_error, listener_error) = async_channel::bounded(1);
    let (listener, stop) = scope.listen().map_err(LaunchError::Setup)?;
    let worker = thread::Builder::new()
        .name("launch-listener".into())
        .spawn({
            let accepting = Arc::clone(&accepting);
            move || {
                if let Err(error) = serve(listener, edition, &sender, &accepting) {
                    tracing::error!(%error, "local launch listener stopped");
                    if let Err(undelivered) = report_error.try_send(error) {
                        tracing::debug!(error = %undelivered.into_inner(), "the app dropped the launch listener");
                    }
                }
            }
        })
        .map_err(LaunchError::Setup)?;
    Ok(Some(Primary {
        requests,
        listener_error,
        accepting,
        worker: Some((stop, worker)),
        _lifetime: lifetime,
    }))
}

fn serve(
    listener: Listener,
    edition: Edition,
    sender: &async_channel::Sender<OpenRequest>,
    accepting: &Mutex<bool>,
) -> io::Result<()> {
    loop {
        let Some(mut stream) = listener.accept()? else {
            return Ok(());
        };
        let request = protocol::greet(&mut stream, edition)
            .and_then(|()| Frame::read(&mut stream))
            .and_then(|frame| frame.decode());
        let result = match request {
            Ok(request) => queue_request(sender, accepting, request).write(&mut stream),
            Err(error) if error.kind() == io::ErrorKind::InvalidData => {
                tracing::warn!(%error, "invalid local launch request");
                Reply::Invalid.write(&mut stream)
            }
            Err(error) => Err(error),
        };
        #[cfg(windows)]
        let result = result.and_then(|()| stream.finish_reply());
        if let Err(error) = result {
            tracing::warn!(%error, "local launch exchange failed");
        }
    }
}

fn queue_request(
    sender: &async_channel::Sender<OpenRequest>,
    accepting: &Mutex<bool>,
    request: OpenRequest,
) -> Reply {
    let accepting = accepting.lock().expect("the app releases the queue lock");
    if !*accepting {
        return Reply::Closing;
    }
    match sender.try_send(request) {
        Ok(()) => Reply::Accepted,
        Err(async_channel::TrySendError::Full(_)) => {
            tracing::warn!("the local launch request queue is full");
            Reply::Full
        }
        Err(async_channel::TrySendError::Closed(_)) => {
            tracing::error!("the local launch request queue is closed");
            Reply::Closed
        }
    }
}

fn forward(
    scope: &Scope,
    edition: Edition,
    deadline: Instant,
    frame: &Frame,
) -> Result<(), LaunchError> {
    let mut stream = scope.connect(deadline).map_err(LaunchError::Handoff)?;
    let peer_edition = protocol::read_greeting(&mut stream).map_err(LaunchError::Handoff)?;
    if peer_edition != edition {
        return Err(LaunchError::OtherEdition(peer_edition));
    }
    frame.write(&mut stream).map_err(LaunchError::Handoff)?;
    match Reply::read(&mut stream).map_err(LaunchError::Uncertain)? {
        Reply::Accepted => Ok(()),
        Reply::Closing => Err(LaunchError::Rejected("the player is closing")),
        Reply::Full => Err(LaunchError::Rejected("the open request queue is full")),
        Reply::Closed => Err(LaunchError::Rejected("the open request queue is closed")),
        Reply::Invalid => Err(LaunchError::Rejected("the open request is invalid")),
    }
}

fn remaining(deadline: Instant) -> io::Result<Duration> {
    let duration = deadline.saturating_duration_since(Instant::now());
    if duration.is_zero() {
        return Err(exchange_timeout());
    }
    Ok(duration)
}

fn exchange_timeout() -> io::Error {
    io::Error::new(io::ErrorKind::TimedOut, "local launch exchange timed out")
}

fn permission(message: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::PermissionDenied, message)
}
