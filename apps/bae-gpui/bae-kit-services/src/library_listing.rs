use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeError, BridgeLibraryListing, BridgeLibraryStanding};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{Context, Entity, Subscription};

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
        self.refresh(host.clone(), unanswered, cx);
        let count = unanswered.clone();
        self.removal_listener = Some(cx.subscribe(removals, move |list, _, _, cx| {
            list.refresh(host.clone(), &count, cx);
        }));
    }

    pub fn refresh(
        &mut self,
        host: Arc<impl LibraryHost>,
        unanswered: &UnansweredCount,
        cx: &mut Context<Self>,
    ) {
        if matches!(self.state, LibraryListing::Failed(_)) {
            self.state = LibraryListing::Loading;
            cx.notify();
        }
        let query = host.list_libraries();
        self.read.replace(|| {
            answer_command(unanswered, query, cx, |list, answer, cx| {
                list.state = match answer {
                    CommandAnswer::Returned(list) => LibraryListing::Listed(list),
                    CommandAnswer::Failed(error) => LibraryListing::Failed(error),
                };
                cx.notify();
            })
        });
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
