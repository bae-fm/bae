use std::{io, sync::Arc};

use bae_bridge::{BridgeAppDir, BridgeDiagnostics, BridgeHost};
use bae_gpui_bae_kit::{BridgeError, BridgeOpenError, BugReporter};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{App, BackgroundExecutor};

use crate::{
    LibraryClosingSteps, LibraryHost, LibraryOpenProgress, LibrarySessionHandle, LibrarySetupSteps,
};

/// Builds the process-lifetime `BridgeHost` the app holds for its whole run.
pub enum BaeHost {}

impl BaeHost {
    /// Build the host around the telemetry sink and bae's directory. Building it opens the
    /// keychain every library's keys are kept in and starts its worker threads, so the app calls
    /// this off the thread that draws.
    pub fn start(
        diagnostics: Arc<BridgeDiagnostics>,
        app_dir: Arc<BridgeAppDir>,
    ) -> Result<Arc<BridgeHost>, HostStartError> {
        BridgeHost::new(diagnostics, app_dir).map_err(HostStartError::Host)
    }
}

#[derive(Clone)]
pub enum HostStartError {
    Directory(BridgeError),
    Host(BridgeError),
    Home(Arc<io::Error>),
}

/// What the app makes over the process's host that a bridge call can't stand in for: the steps of
/// an open, a close and a setup, which are made from the host, and a library's handle. A test
/// gives its own over a fake host.
pub struct HostWiring<H: LibraryHost> {
    pub(crate) host: Arc<H>,
    pub(crate) reporter: Arc<dyn BugReporter>,
    unanswered: UnansweredCount,
}

impl<H: LibraryHost> Clone for HostWiring<H> {
    fn clone(&self) -> Self {
        Self {
            host: self.host.clone(),
            reporter: self.reporter.clone(),
            unanswered: self.unanswered.clone(),
        }
    }
}

impl<H: LibraryHost> HostWiring<H> {
    pub fn new(host: Arc<H>, reporter: Arc<dyn BugReporter>, unanswered: UnansweredCount) -> Self {
        Self { host, reporter, unanswered }
    }

    pub fn host(&self) -> &Arc<H> {
        &self.host
    }

    pub fn reporter(&self) -> &Arc<dyn BugReporter> {
        &self.reporter
    }

    /// The count of first answers and commands of what is made over this host.
    pub fn unanswered(&self) -> &UnansweredCount {
        &self.unanswered
    }

    /// A new opening to hand one open, and the progress that follows its steps.
    pub fn open_progress(
        &self,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Arc<H::Opening>, LibraryOpenProgress) {
        let opening = self.host.clone().opening();
        let progress =
            LibraryOpenProgress::new(opening.as_ref(), self.reporter.clone(), on_error, cx);
        (opening, progress)
    }

    /// A new closing to hand one close, and the progress that follows its steps.
    pub fn closing_steps(
        &self,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Arc<<H::Handle as LibrarySessionHandle>::Closing>, LibraryClosingSteps) {
        let closing = self.host.clone().closing();
        let steps = LibraryClosingSteps::new(closing.as_ref(), self.reporter.clone(), on_error, cx);
        (closing, steps)
    }

    /// A new setup to hand one call, and the progress that follows its steps.
    pub fn setup_steps(
        &self,
        on_error: impl FnMut(BridgeError, &mut App) + 'static,
        cx: &App,
    ) -> (Arc<H::Setup>, LibrarySetupSteps) {
        let setup = self.host.clone().setup();
        let steps = LibrarySetupSteps::new(setup.as_ref(), self.reporter.clone(), on_error, cx);
        (setup, steps)
    }

    /// Opens the library `library_id`, writing the open's steps into the opening's stream.
    pub async fn open_handle(
        &self,
        library_id: String,
        restore_playback: bool,
        opening: Arc<H::Opening>,
        background: &BackgroundExecutor,
    ) -> Result<Arc<H::Handle>, BridgeOpenError> {
        self.host.clone().open_library(library_id, restore_playback, opening, background).await
    }
}
