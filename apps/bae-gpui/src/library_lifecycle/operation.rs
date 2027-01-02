//! The library request that runs, and how a newer request and a quit end it.

use std::{cell::Cell, pin::pin, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{BridgeCancellation, BridgeStartWork};
use futures_util::future::{select, Either};
use gpui::Task;

pub(super) struct LibraryOperation {
    /// Held while no newer request has replaced this one.
    key: Rc<()>,
    /// Stops what `work` has core finish before it opens a library.
    cancellation: Arc<BridgeCancellation>,
    finishing: Rc<Finishing>,
    work: Task<()>,
}

impl LibraryOperation {
    pub(super) fn new(
        key: Rc<()>,
        cancellation: Arc<BridgeCancellation>,
        finishing: Rc<Finishing>,
        work: Task<()>,
    ) -> Self {
        Self { key, cancellation, finishing, work }
    }

    /// Ends the operation for a newer request, which waits for it.
    pub(super) fn supersede(self) -> Prior {
        drop(self.key);
        self.cancellation.cancel();
        Prior { work: self.work, left: None }
    }

    /// Ends the operation for a quit, which waits for it unless core finishes a reset or a
    /// restore: that stays for the next start. Core hears no cancel, which would give the restore
    /// up. The quit gets the cancellation, to send if bae stays open.
    pub(super) fn leave(self) -> (Prior, Arc<BridgeCancellation>) {
        drop(self.key);
        (Prior { work: self.work, left: Some(self.finishing) }, self.cancellation)
    }
}

/// The work of an operation that a newer request or a quit ended.
pub(super) struct Prior {
    work: Task<()>,
    /// What the operation has core finish, when a quit left it.
    left: Option<Rc<Finishing>>,
}

impl Prior {
    /// Waits until the work ends, or, for a quit, until core finishes a reset or a restore, and
    /// then gives the work that still runs.
    pub(super) async fn ended_or_finishing(mut self) -> Option<Task<()>> {
        let Some(finishing) = self.left else {
            self.work.await;
            return None;
        };
        let runs = match select(&mut self.work, pin!(finishing.runs())).await {
            Either::Left(_) => false,
            Either::Right(_) => true,
        };
        runs.then_some(self.work)
    }
}

/// Whether core finishes a reset or a restore for an operation now.
pub(super) struct Finishing {
    runs: Cell<bool>,
    changed: async_channel::Sender<()>,
    changes: async_channel::Receiver<()>,
}

impl Default for Finishing {
    fn default() -> Self {
        let (changed, changes) = async_channel::unbounded();
        Self { runs: Cell::new(false), changed, changes }
    }
}

impl Finishing {
    /// Core runs `work` from now.
    pub(super) fn hear(&self, work: &BridgeStartWork) {
        self.runs.set(match work {
            BridgeStartWork::FinishingReset { .. } | BridgeStartWork::FinishingRestore { .. } => {
                true
            }
            BridgeStartWork::FindingLibraries | BridgeStartWork::Opening => false,
        });
        // This value holds the channel's other end, which takes each message.
        self.changed.try_send(()).expect("the channel is open and has no limit");
    }

    /// Returns once core finishes a reset or a restore.
    async fn runs(&self) {
        while !self.runs.get() {
            self.changes.recv().await.expect("this value holds the sender");
        }
    }
}
