use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeError, BridgeLibraryListing, BridgeLibraryStanding};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{Context, Entity, Subscription, Task};

use crate::{
    answer_command, CancellableTaskSlot, CommandAnswer, LibraryHost, LibraryRemovalHost,
    LibraryRemovals,
};

pub enum LibraryListing {
    Loading,
    Listed(BridgeLibraryListing),
    Failed(BridgeError),
}

pub struct WelcomeListings {
    state: LibraryListing,
    read: CancellableTaskSlot,
    removal_listener: Option<Subscription>,
}

impl Default for WelcomeListings {
    fn default() -> Self {
        Self {
            state: LibraryListing::Loading,
            read: CancellableTaskSlot::default(),
            removal_listener: None,
        }
    }
}

impl WelcomeListings {
    pub fn state(&self) -> &LibraryListing {
        &self.state
    }

    pub fn activate<H: LibraryRemovalHost>(
        &mut self,
        host: Arc<H>,
        removals: &Entity<LibraryRemovals<H>>,
        unanswered: &UnansweredCount,
        cx: &mut Context<Self>,
    ) {
        self.refresh(host.clone(), unanswered, cx).detach();
        let count = unanswered.clone();
        self.removal_listener = Some(cx.subscribe(removals, move |list, _, _, cx| {
            list.refresh(host.clone(), &count, cx).detach();
        }));
    }

    /// Read the libraries again. The task ends when the read does: once it has answered, or once
    /// a newer read or a deactivation has cancelled it.
    pub fn refresh(
        &mut self,
        host: Arc<impl LibraryHost>,
        unanswered: &UnansweredCount,
        cx: &mut Context<Self>,
    ) -> Task<()> {
        if matches!(self.state, LibraryListing::Failed(_)) {
            self.state = LibraryListing::Loading;
            cx.notify();
        }
        let query = host.list_libraries();
        // The read holds the sender, so the channel closes when the read is dropped.
        let (reading, ended) = async_channel::bounded::<()>(1);
        self.read.replace(|| {
            answer_command(unanswered, query, cx, |list, answer, cx| {
                let _reading = reading;
                list.state = match answer {
                    CommandAnswer::Returned(list) => LibraryListing::Listed(list),
                    CommandAnswer::Failed(error) => LibraryListing::Failed(error),
                };
                cx.notify();
            })
        });
        cx.foreground_executor().spawn(async move {
            // Nothing is sent: the channel closes when the read ends.
            ended.recv().await.ok();
        })
    }

    pub fn deactivate(&mut self) {
        self.removal_listener.take();
        self.read.cancel();
    }
}

#[derive(Default)]
pub struct LibraryStandingRead {
    answer: Option<Result<BridgeLibraryStanding, BridgeError>>,
    read: CancellableTaskSlot,
}

impl LibraryStandingRead {
    pub fn answer(&self) -> Option<&Result<BridgeLibraryStanding, BridgeError>> {
        self.answer.as_ref()
    }

    pub fn show(
        &mut self,
        host: Arc<impl LibraryHost>,
        id: String,
        unanswered: &UnansweredCount,
        cx: &mut Context<Self>,
    ) {
        self.answer = None;
        self.read.replace(|| {
            answer_command(unanswered, host.library_standing(id), cx, |read, answer, cx| {
                read.answer = Some(match answer {
                    CommandAnswer::Returned(standing) => Ok(standing),
                    CommandAnswer::Failed(error) => Err(error),
                });
                cx.notify();
            })
        });
        cx.notify();
    }

    pub fn deactivate(&mut self) {
        self.answer = None;
        self.read.cancel();
    }
}
