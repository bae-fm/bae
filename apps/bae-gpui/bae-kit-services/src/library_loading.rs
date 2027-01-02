use std::{rc::Rc, sync::Arc};

use bae_bridge::{
    BridgeLibraryLoading, BridgeLibraryOpening, BridgeLibrarySetup, StartWorkSubscription,
};
use bae_gpui_bae_kit::{BridgeCancellation, BridgeError, BridgeStartWork};
use bae_gpui_bae_kit_store::{pulled, PulledValues, ScreenSubscription, UnansweredCount};
use gpui::{App, AppContext, Entity};

use crate::{
    HostWiring, LibraryBootstrap, LibraryBootstrapHost, LibraryOpenProgress, LibraryOpening,
    LibrarySetupObject,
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

/// One start of the app, or one open of a library, as the app follows it: which work core says
/// runs, and the steps of that work. Make one for each call.
pub struct LibraryLoading<H: LibraryBootstrapHost> {
    loading: Arc<H::Loading>,
    cancellation: Arc<BridgeCancellation>,
    open_progress: Rc<LibraryOpenProgress>,
    finishing: Entity<LibraryBootstrap<H>>,
}

impl<H: LibraryBootstrapHost> LibraryLoading<H> {
    /// `cancellation` stops the call, and `report_error` hears of steps that can't be read.
    pub fn new(
        wiring: &HostWiring<H>,
        cancellation: Arc<BridgeCancellation>,
        report_error: fn(BridgeError),
        cx: &mut App,
    ) -> Self {
        let loading = wiring.host().clone().loading();
        let open_progress = Rc::new(LibraryOpenProgress::new(
            loading.opening().as_ref(),
            wiring.reporter().clone(),
            move |error, _| report_error(error),
            cx,
        ));
        let finishing = cx.new(|cx| {
            let reporter = wiring.reporter().clone();
            let control = cancellation.clone();
            LibraryBootstrap::following(loading.setup(), control, reporter, report_error, cx)
        });
        Self { loading, cancellation, open_progress, finishing }
    }

    /// What the call is handed: what it writes its work and steps into, and what stops it.
    pub(crate) fn handed(&self) -> (Arc<H::Loading>, Arc<BridgeCancellation>) {
        (self.loading.clone(), self.cancellation.clone())
    }

    /// The steps of the open.
    pub fn open_progress(&self) -> &Rc<LibraryOpenProgress> {
        &self.open_progress
    }

    /// Where finishing a reset or a restore stands, which runs until the call answers.
    pub fn finishing(&self) -> &Entity<LibraryBootstrap<H>> {
        &self.finishing
    }

    /// Follows the work that core says the call runs, which begins with `first`.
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
