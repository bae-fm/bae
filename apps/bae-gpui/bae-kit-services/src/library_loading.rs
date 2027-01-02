use std::{rc::Rc, sync::Arc};

use bae_bridge::{
    BridgeLibraryLoading, BridgeLibraryOpening, BridgeLibrarySetup, StartWorkSubscription,
};
use bae_gpui_bae_kit::{diagnostics::BugReports, BridgeCancellation, BridgeError, BridgeStartWork};
use bae_gpui_bae_kit_store::{pulled, PulledValues, ScreenSubscription, UnansweredCount};
use gpui::{App, AppContext, Entity};

use crate::{
    HostWiring, LibraryBootstrap, LibraryBootstrapHost, LibraryOpenProgress, LibraryOpening,
    LibrarySetupObject, LibraryStartup, OpenAnswer,
};

/// What a call that opens a library is handed, which core writes its work and its steps into.
pub trait LibraryLoadingObject: Send + Sync + 'static {
    type Opening: LibraryOpening;
    type Setup: LibrarySetupObject;

    fn subscribe_work(&self) -> Arc<PulledValues<BridgeStartWork>>;
    /// The steps of the open.
    fn opening(&self) -> Arc<Self::Opening>;
    /// Where finishing a reset or a restore stands.
    fn setup(&self) -> Arc<Self::Setup>;
}

impl LibraryLoadingObject for BridgeLibraryLoading {
    type Opening = BridgeLibraryOpening;
    type Setup = BridgeLibrarySetup;

    fn subscribe_work(&self) -> Arc<PulledValues<BridgeStartWork>> {
        let work: Arc<StartWorkSubscription> = BridgeLibraryLoading::subscribe_work(self);
        pulled!(work)
    }

    fn opening(&self) -> Arc<BridgeLibraryOpening> {
        BridgeLibraryLoading::opening(self)
    }

    fn setup(&self) -> Arc<BridgeLibrarySetup> {
        BridgeLibraryLoading::setup(self)
    }
}

/// One call that starts the app or opens a library by its id. The window makes one for each call,
/// starts to follow what the call says with the `follow_` methods, then makes the call, which takes
/// this whole.
pub struct LibraryLoading<H: LibraryBootstrapHost> {
    host: Arc<H>,
    reporter: BugReports,
    /// What core writes the call's work and steps into.
    loading: Arc<H::Loading>,
    /// What stops the call.
    cancellation: Arc<BridgeCancellation>,
}

impl<H: LibraryBootstrapHost> LibraryLoading<H> {
    /// `cancellation` stops the call.
    pub fn new(wiring: &HostWiring<H>, cancellation: Arc<BridgeCancellation>) -> Self {
        Self {
            host: wiring.host().clone(),
            reporter: wiring.reporter().clone(),
            loading: wiring.host().clone().loading(),
            cancellation,
        }
    }

    /// Starts the app, as [`crate::LibraryHost::start_app`] says.
    pub(crate) async fn start_app(
        self,
        restore_playback: bool,
    ) -> Result<LibraryStartup<OpenAnswer<H::Handle>>, BridgeError> {
        self.host.start_app(restore_playback, self.loading, self.cancellation).await
    }

    /// Opens the library `library_id`, as [`crate::LibraryHost::open_library`] says.
    pub(crate) async fn open_library(
        self,
        library_id: String,
        restore_playback: bool,
    ) -> OpenAnswer<H::Handle> {
        self.host.open_library(library_id, restore_playback, self.loading, self.cancellation).await
    }

    /// Finishes the reset of `library_id`, as [`crate::LibraryHost::finish_reset_signed_in`] says.
    pub(crate) async fn finish_reset_signed_in(
        self,
        library_id: String,
        restore_playback: bool,
    ) -> OpenAnswer<H::Handle> {
        let Self { host, loading, cancellation, .. } = self;
        host.finish_reset_signed_in(library_id, restore_playback, loading, cancellation).await
    }

    /// The steps of the open. `report_error` hears of steps that can't be read.
    pub fn follow_opening(
        &self,
        report_error: fn(BridgeError),
        cx: &mut App,
    ) -> LibraryOpenProgress {
        LibraryOpenProgress::new(
            self.loading.opening().as_ref(),
            self.reporter.clone(),
            move |error, _| report_error(error),
            cx,
        )
    }

    /// Where finishing a reset or a restore stands, which runs until this is dropped.
    /// `report_error` hears of a state or steps that can't be read.
    pub fn follow_finishing(
        &self,
        report_error: fn(BridgeError),
        cx: &mut App,
    ) -> Entity<LibraryBootstrap<H>> {
        cx.new(|cx| {
            let (control, reporter) = (self.cancellation.clone(), self.reporter.clone());
            LibraryBootstrap::following(self.loading.setup(), control, reporter, report_error, cx)
        })
    }

    /// The work that core says the call runs, which begins with `first`.
    pub fn follow_work(
        &self,
        first: BridgeStartWork,
        report_error: fn(BridgeError),
        cx: &mut App,
    ) -> Entity<CallWork> {
        let source = self.loading.subscribe_work();
        cx.new(|cx| {
            let mut read = ScreenSubscription::default();
            // The work runs before a library opens, so no test counts it.
            let unanswered = UnansweredCount::default();
            let report_error = Rc::new(report_error);
            read.start_value(
                source,
                &unanswered,
                cx,
                |work: &mut CallWork| &mut work.now,
                report_error,
            );
            CallWork { now: first, _read: read }
        })
    }
}

/// The work that core runs for one call that opens a library, read until this is dropped. It
/// notifies as core goes on to another work.
pub struct CallWork {
    now: BridgeStartWork,
    _read: ScreenSubscription,
}

impl CallWork {
    pub fn now(&self) -> &BridgeStartWork {
        &self.now
    }
}

/// The finishing of a restore of this computer's copy of a library, which core runs as the app
/// opens the library and the code screen shows.
pub enum RestoreFinishing<H: LibraryBootstrapHost> {
    /// The open that finishes the restore runs.
    Running(Entity<LibraryBootstrap<H>>),
    /// The finishing stopped for this, which has nothing to say after a cancel.
    Stopped(BridgeError),
}

impl<H: LibraryBootstrapHost> Clone for RestoreFinishing<H> {
    fn clone(&self) -> Self {
        match self {
            Self::Running(finishing) => Self::Running(finishing.clone()),
            Self::Stopped(error) => Self::Stopped(error.clone()),
        }
    }
}
