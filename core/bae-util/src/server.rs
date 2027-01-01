//! The lifecycle of an embedded server the app switches on and off from
//! preferences: bind, serve, stop, restart when the config that identifies it
//! changes, and try again while another program holds its port, plus the
//! status the UI reads.
//!
//! `bae-mcp` and `bae-subsonic` both run one axum server this way. What differs
//! between them is the config fields a change must restart for (the *identity*)
//! and how each binds and builds its serve future — so those are the parameters
//! here.
//! The errors they report are shared. Everything else — the state machine, the
//! locking, the graceful-shutdown token, the task that records a mid-flight
//! server failure — lives once. A serve future that panics is a bug, which
//! the panic hook reports: the bug sink the server's owner hands the
//! controller hears of it, and the status moves to `Error` like any other
//! failure.

use std::fmt::Display;
use std::future::{Future, IntoFuture};
use std::pin::Pin;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{watch, Mutex};

use coven::task::{spawn_owned, BugSinkRef, OwnedTask};
use tokio_util::sync::CancellationToken;
use tracing::warn;

/// How long a server held off by a taken port waits before it tries the port
/// again.
pub const RETRY_EVERY: Duration = Duration::from_secs(1);

/// Why a server is not running. Every variant carries a human-readable
/// detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerError {
    /// The stored config cannot be served.
    InvalidConfig { detail: String },
    /// The server's own secret could not be read from the keychain: the MCP
    /// bearer token, the Subsonic password.
    CredentialUnavailable { detail: String },
    /// The port is held by another program.
    PortInUse { detail: String },
    /// The address could not be bound, for a reason other than its port being
    /// held.
    BindFailed { detail: String },
    /// The server stopped while running.
    ServerFailed { detail: String },
}

impl ServerError {
    /// Why `error` stopped the server binding `address`: its port is held by
    /// another program, or something else went wrong.
    pub fn from_bind(address: impl Display, error: &std::io::Error) -> Self {
        let detail = format!("failed to bind {address}: {error}");
        if error.kind() == std::io::ErrorKind::AddrInUse {
            Self::PortInUse { detail }
        } else {
            Self::BindFailed { detail }
        }
    }

    pub fn detail(&self) -> &str {
        match self {
            Self::InvalidConfig { detail }
            | Self::CredentialUnavailable { detail }
            | Self::PortInUse { detail }
            | Self::BindFailed { detail }
            | Self::ServerFailed { detail } => detail,
        }
    }
}

/// What the app reports for a server: off, reachable at a URL, or stopped with
/// the reason it failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ServerStatus {
    Disabled,
    Running { url: String },
    Error { error: ServerError },
}

/// One follower's watch on a server's status.
pub struct ServerWatch {
    status: watch::Receiver<ServerStatus>,
    /// The status [`Self::next`] gave last.
    told: Option<ServerStatus>,
}

impl ServerWatch {
    /// The status now, which a later [`Self::changed`] waits past.
    pub fn current(&mut self) -> ServerStatus {
        self.status.borrow_and_update().clone()
    }

    /// Wait until the server settles in another status; fails once the
    /// server is gone.
    pub async fn changed(&mut self) -> Result<(), watch::error::RecvError> {
        self.status.changed().await
    }

    /// The status now on the first call, then each time it is another than
    /// the one the last call gave; none once the server is gone.
    pub async fn next(&mut self) -> Option<ServerStatus> {
        loop {
            let status = self.current();
            if self.told.as_ref() != Some(&status) {
                self.told = Some(status.clone());
                return Some(status);
            }
            self.changed().await.ok()?;
        }
    }
}

enum ServerState<I> {
    Disabled,
    Running {
        /// The config the running server is bound to. A config that differs
        /// here must restart the server; one that matches is already applied.
        identity: I,
        url: String,
        cancellation: CancellationToken,
        task: OwnedTask,
    },
    Error {
        error: ServerError,
    },
}

impl<I> ServerState<I> {
    fn status(&self) -> ServerStatus {
        match self {
            Self::Disabled => ServerStatus::Disabled,
            Self::Running { url, .. } => ServerStatus::Running { url: url.clone() },
            Self::Error { error } => ServerStatus::Error { error: error.clone() },
        }
    }
}

/// What a server's settings ask of it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Wanted<I> {
    /// Not to run.
    Off,
    /// To run, and something stands in the way before anything is bound.
    Blocked(ServerError),
    /// To run on `I`, the config that identifies a running server: a different
    /// one restarts it.
    Serving(I),
}

/// A server bound to its port, ready to serve.
pub struct Listening {
    url: String,
    serving: Pin<Box<dyn Future<Output = std::io::Result<()>> + Send>>,
}

impl Listening {
    /// A server reached at `url`, which `serving` serves.
    pub fn new<S>(url: String, serving: S) -> Self
    where
        S: IntoFuture<Output = std::io::Result<()>>,
        S::IntoFuture: Send + 'static,
    {
        Self { url, serving: Box::pin(serving.into_future()) }
    }
}

/// How an owner's server binds what it is wanted on. The future it serves must
/// stop when the token is cancelled.
type Listen<I> = dyn Fn(I, CancellationToken) -> Pin<Box<dyn Future<Output = Result<Listening, ServerError>> + Send>>
    + Send
    + Sync;

/// Owns one server's running state, and the tries of a port another program
/// holds. Services embed this and add their own config handling around it: each
/// change to the server goes through [`Self::bring_in_line`], so no change
/// leaves the tries of an earlier one running.
#[derive(Clone)]
pub struct ServerController<I> {
    /// The service's name in log messages ("MCP", "Subsonic"), and the
    /// operation a panic of its serve future is reported as: the catch the
    /// serve future runs under.
    name: &'static str,
    listen: Arc<Listen<I>>,
    inner: Arc<Mutex<ServerState<I>>>,
    /// Held while one change or one try runs, so each is carried through
    /// before the next. Holds the task that tries a taken port again, while
    /// there is one.
    retry: Arc<Mutex<Option<OwnedTask>>>,
    /// Where a panic of the serve future or of a try goes: the owner's bug
    /// sink.
    bugs: BugSinkRef,
    /// The status as of the last state the server settled in, for whoever
    /// follows it. A restart's stop is not a state of its own: it is not
    /// published, only the state the restart ends in.
    published: Arc<watch::Sender<ServerStatus>>,
    /// Woken when a serve future's ending moves the state, for a test.
    #[cfg(test)]
    ended: Arc<tokio::sync::Notify>,
}

impl<I> ServerController<I>
where
    I: Clone + PartialEq + Send + 'static,
{
    pub fn new<Binding>(
        name: &'static str,
        bugs: BugSinkRef,
        listen: impl Fn(I, CancellationToken) -> Binding + Send + Sync + 'static,
    ) -> Self
    where
        Binding: Future<Output = Result<Listening, ServerError>> + Send + 'static,
    {
        Self {
            name,
            listen: Arc::new(move |identity, cancellation| {
                Box::pin(listen(identity, cancellation))
            }),
            inner: Arc::new(Mutex::new(ServerState::Disabled)),
            retry: Arc::default(),
            bugs,
            published: Arc::new(watch::Sender::new(ServerStatus::Disabled)),
            #[cfg(test)]
            ended: Arc::default(),
        }
    }

    pub async fn status(&self) -> ServerStatus {
        self.inner.lock().await.status()
    }

    /// A watch on the server's status: now, then each time it settles in
    /// another, which is a start, a stop, and a serve future failing on its own.
    pub fn follow(&self) -> ServerWatch {
        ServerWatch { status: self.published.subscribe(), told: None }
    }

    /// Bring the server in line with what `wanted` answers, and answer with the
    /// status that leaves. While another program holds the port the server is
    /// to bind, this runs again every [`RETRY_EVERY`], until the server binds
    /// the port or something else stands in its way. So `wanted` reads what it
    /// works from as it is at each run.
    ///
    /// The next change ends the tries of this one.
    pub async fn bring_in_line<Wants, Wanting>(&self, wanted: Wants) -> ServerStatus
    where
        Wants: Fn() -> Wanting + Send + 'static,
        Wanting: Future<Output = Wanted<I>> + Send + 'static,
    {
        let mut retry = self.retry.lock().await;
        self.apply(wanted().await).await;
        // The earlier task is waiting, for its next try or for this lock, so
        // ending it cuts no try short.
        if let Some(earlier) = retry.take() {
            earlier.abort();
        }
        let status = self.status().await;
        if port_taken(&status) {
            *retry = Some(self.try_taken_port_again(wanted));
        }
        status
    }

    /// Stop whatever is running or being tried, and report the server off.
    pub async fn shutdown(&self) {
        self.bring_in_line(|| std::future::ready(Wanted::Off)).await;
    }

    /// Run `wanted` and apply its answer every [`RETRY_EVERY`] until the port
    /// is no longer taken.
    fn try_taken_port_again<Wants, Wanting>(&self, wanted: Wants) -> OwnedTask
    where
        Wants: Fn() -> Wanting + Send + 'static,
        Wanting: Future<Output = Wanted<I>> + Send + 'static,
    {
        let server = self.clone();
        let panicked = self.clone();
        spawn_owned(
            "try a taken server port again",
            self.bugs.clone(),
            async move {
                loop {
                    tokio::time::sleep(RETRY_EVERY).await;
                    let _one_at_a_time = server.retry.lock().await;
                    server.apply(wanted().await).await;
                    if !port_taken(&server.status().await) {
                        return;
                    }
                }
            },
            // The panic hook reported it. Nothing tries the port again now, so
            // the status says why the server is not running instead of keeping
            // "port in use".
            move |bug| async move {
                let _one_at_a_time = panicked.retry.lock().await;
                panicked.record_error(ServerError::ServerFailed { detail: bug.to_string() }).await;
            },
        )
    }

    async fn apply(&self, wanted: Wanted<I>) {
        match wanted {
            Wanted::Off => self.disable().await,
            Wanted::Blocked(error) => self.record_error(error).await,
            Wanted::Serving(identity) => self.serve_on(identity).await,
        }
    }

    /// Leave a server already bound to `identity` alone; otherwise stop what is
    /// running, and bind and serve `identity`.
    async fn serve_on(&self, identity: I) {
        if let ServerState::Running { identity: running, .. } = &*self.inner.lock().await {
            if *running == identity {
                return;
            }
        }

        self.stop().await;
        let cancellation = CancellationToken::new();
        match (self.listen)(identity.clone(), cancellation.clone()).await {
            Ok(listening) => self.start(identity, cancellation, listening).await,
            Err(error) => self.record_error(error).await,
        }
    }

    /// Stop what is running and settle the server as off.
    async fn disable(&self) {
        self.stop().await;
        *self.inner.lock().await = ServerState::Disabled;
        publish(&self.published, ServerStatus::Disabled);
    }

    /// Stop what is running without saying so: the caller settles the server
    /// in the state it moves to. A server that runs nothing keeps its state,
    /// so its status holds while it is tried again.
    async fn stop(&self) {
        let task = {
            let mut state = self.inner.lock().await;
            match std::mem::replace(&mut *state, ServerState::Disabled) {
                ServerState::Running { cancellation, task, .. } => {
                    cancellation.cancel();
                    Some(task)
                }
                not_running => {
                    *state = not_running;
                    None
                }
            }
        };
        if let Some(task) = task {
            task.ended().await;
        }
    }

    /// Record a failure to start: nothing runs, and the status carries why.
    async fn record_error(&self, error: ServerError) {
        self.stop().await;
        let mut state = self.inner.lock().await;
        *state = ServerState::Error { error: error.clone() };
        publish(&self.published, ServerStatus::Error { error });
    }

    /// Spawn the serve future and mark the server running.
    ///
    /// `cancellation` is the token the serve future stops on, which
    /// [`Self::stop`] cancels before it waits for the task. A serve future that
    /// ends with an error, or panics, moves the server into `Error` as
    /// [`ServerError::ServerFailed`], unless a different server has since taken
    /// its place; a panic goes to the owner's bug sink first.
    async fn start(&self, identity: I, cancellation: CancellationToken, listening: Listening) {
        let Listening { url, serving } = listening;
        // Held from before the task exists until `Running` is stored: a serve
        // future that fails at once records its stop through the same lock, so
        // the stop lands after `Running` and replaces it, never the reverse.
        // Nothing awaits while it is held.
        let mut state = self.inner.lock().await;

        let name = self.name;
        let stopped = Stopped {
            state: self.inner.clone(),
            published: self.published.clone(),
            identity: identity.clone(),
            #[cfg(test)]
            ended: self.ended.clone(),
        };
        let panicked = stopped.clone();
        let task = spawn_owned(
            name,
            self.bugs.clone(),
            async move {
                if let Err(e) = serving.await {
                    let error = ServerError::ServerFailed {
                        detail: format!("{name} server stopped with error: {e}"),
                    };
                    warn!("{}", error.detail());
                    stopped.record(error).await;
                }
            },
            move |bug| async move {
                panicked
                    .record(ServerError::ServerFailed {
                        detail: format!("{name} server stopped: {bug}"),
                    })
                    .await;
            },
        );

        let status = ServerStatus::Running { url: url.clone() };
        *state = ServerState::Running { identity, url, cancellation, task };
        publish(&self.published, status);
    }
}

/// Whether another program holds the port the server is to bind.
fn port_taken(status: &ServerStatus) -> bool {
    matches!(status, ServerStatus::Error { error: ServerError::PortInUse { .. } })
}

/// Make `status` the one followers see, waking them only if it differs.
fn publish(published: &watch::Sender<ServerStatus>, status: ServerStatus) {
    published.send_if_modified(|current| {
        let changed = *current != status;
        if changed {
            *current = status;
        }
        changed
    });
}

/// How a serve future that stopped records it: the controller's state, and
/// the config the server was started for.
struct Stopped<I> {
    state: Arc<Mutex<ServerState<I>>>,
    published: Arc<watch::Sender<ServerStatus>>,
    identity: I,
    /// Woken once the state is moved, for a test.
    #[cfg(test)]
    ended: Arc<tokio::sync::Notify>,
}

impl<I: Clone> Clone for Stopped<I> {
    fn clone(&self) -> Self {
        Self {
            state: self.state.clone(),
            published: self.published.clone(),
            identity: self.identity.clone(),
            #[cfg(test)]
            ended: self.ended.clone(),
        }
    }
}

impl<I: PartialEq> Stopped<I> {
    /// Move the controller into `Error` with `error`, unless a different
    /// server has since taken this one's place.
    async fn record(self, error: ServerError) {
        let mut state = self.state.lock().await;
        if let ServerState::Running { identity: running, .. } = &*state {
            if *running == self.identity {
                *state = ServerState::Error { error: error.clone() };
                publish(&self.published, ServerStatus::Error { error });
            }
        }
        #[cfg(test)]
        self.ended.notify_waiters();
    }
}

#[cfg(test)]
#[path = "server_tests.rs"]
mod tests;
