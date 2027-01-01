//! The desktop apps' composition root. It opens a library through
//! [`bae_app_base`], starts the MCP and Subsonic servers and the one of
//! a library that this computer keeps over it, and closes the servers before
//! the library. The apps reach it through the bridge
//! (`bae-bridge`).

// Laying out rmcp's HTTP service future over `BaeMcpServer` nests the tool
// dispatch's async state machines deeper than rustc's default query depth of
// 128; the test build of this crate is where that layout is first computed.
#![recursion_limit = "256"]

use std::sync::Arc;

use bae_app_base::{
    BootstrapError, ClosingStep, LibraryError, LibraryRemovalError, LibrarySource, OpenFailure,
    OpenLibrary, PlaybackOutput, ReceiverDiscovery,
};
use bae_diagnostics::Diagnostics;
use bae_util::task_failure::caught;

mod servers;

pub use bae_subsonic::{NotRunning, NotRunningTone, ServedAddress, SubsonicStatus, SubsonicView};
pub use bae_util::server::{ServerError, ServerStatus};
pub use servers::{DesktopConfigError, DesktopServices};

/// [`bae_app_base::bootstrap`], with the desktop's servers started over the
/// open library before `compose` takes it. The open fails, closing what it
/// opened, when the base's does; a server that can't run says so in its status
/// and leaves the library open. `has_relay` says whether the library's builder
/// has a relay.
pub fn bootstrap<T, F>(
    source: LibrarySource,
    app_dir: bae_app_dir::AppDir,
    position_update_interval_ms: u32,
    restore_playback: bool,
    playback_output: PlaybackOutput,
    discovery: ReceiverDiscovery,
    local_network: bae_own_computer::LocalNetwork,
    has_relay: bool,
    installation: &coven::Coven,
    diagnostics: Diagnostics,
    clock: coven::ClockRef,
    files: coven::FileBudget,
    ids: coven::IdSourceRef,
    compose: F,
) -> Result<T, OpenFailure>
where
    T: Send + 'static,
    F: FnOnce(DesktopLibrary, tokio::runtime::Runtime) -> Result<T, BootstrapError>
        + Send
        + 'static,
{
    let reporter = diagnostics.clone();
    let served_from = app_dir.clone();
    let announced_on = local_network.clone();
    bae_app_base::bootstrap(
        source,
        app_dir,
        position_update_interval_ms,
        restore_playback,
        playback_output,
        discovery,
        local_network,
        installation,
        diagnostics,
        clock,
        files,
        ids,
        move |library, runtime| {
            let desktop = DesktopLibrary::start(
                library,
                &served_from,
                announced_on,
                has_relay,
                &runtime,
                reporter,
            )?;
            compose(desktop, runtime)
        },
    )
}

/// The open library of a desktop app: the base's open library and the servers
/// over it. [`Self::close_reporting`] and [`Self::remove`] stop the servers
/// first.
#[derive(Clone)]
pub struct DesktopLibrary {
    library: OpenLibrary,
    servers: Arc<DesktopServices>,
}

impl DesktopLibrary {
    /// Start the servers over `library`, which is open on `runtime` and
    /// registered under `app_dir`. A library that this computer keeps is
    /// announced on `local_network`, and served through the relay as well where
    /// `has_relay` says that the library's builder has one. A server
    /// that can't run says so in its status. A bug that stops the start closes
    /// the library, which no one else holds to close.
    pub fn start(
        library: OpenLibrary,
        app_dir: &bae_app_dir::AppDir,
        local_network: bae_own_computer::LocalNetwork,
        has_relay: bool,
        runtime: &tokio::runtime::Runtime,
        diagnostics: Diagnostics,
    ) -> Result<Self, BootstrapError> {
        let started = runtime.block_on(caught(
            "start the desktop services",
            DesktopServices::start(
                &library,
                app_dir.serving_preferences(&library.store().store_id().to_string()),
                local_network,
                has_relay,
                runtime.handle().clone(),
                diagnostics.clone(),
            ),
        ));
        match started {
            Ok(servers) => Ok(Self { library, servers: Arc::new(servers) }),
            Err(failed) => {
                let failed = diagnostics.panicked(failed);
                if let Err(closing) = runtime.block_on(library.close()) {
                    diagnostics
                        .report_failure("close the library a failed open left open", &closing);
                }
                Err(BootstrapError::Internal(format!("desktop services failed to start: {failed}")))
            }
        }
    }

    /// The open library the servers run over.
    pub fn library(&self) -> &OpenLibrary {
        &self.library
    }

    /// The servers' settings and status.
    pub fn servers(&self) -> &Arc<DesktopServices> {
        &self.servers
    }

    /// Stop the servers, then close the library
    /// ([`OpenLibrary::close_reporting`]), telling `steps` as each step
    /// starts.
    pub async fn close_reporting(
        &self,
        steps: &(dyn Fn(ClosingStep) + Send + Sync),
    ) -> Result<(), LibraryError> {
        self.stop_servers(steps).await;
        self.library.close_reporting(steps).await
    }

    /// Stop the servers, then remove the library ([`OpenLibrary::remove`]),
    /// telling `steps` as each step starts.
    pub async fn remove(
        &self,
        coven: &coven::Coven,
        steps: &(dyn Fn(ClosingStep) + Send + Sync),
    ) -> Result<(), LibraryRemovalError> {
        self.stop_servers(steps).await;
        self.library.remove(coven, steps).await
    }

    async fn stop_servers(&self, steps: &(dyn Fn(ClosingStep) + Send + Sync)) {
        steps(ClosingStep::StoppingServers);
        self.servers.shutdown().await;
    }
}

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
