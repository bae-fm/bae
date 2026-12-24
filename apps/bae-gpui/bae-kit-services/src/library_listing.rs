use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeAskedLibraryListing, BridgeError, BridgeLibraryListing, BridgeLibraryStanding,
    CancellableTaskSlot,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{Context, Entity, Subscription, Task};

use crate::{answer_command, CommandAnswer, LibraryHost, LibraryRemovalHost, LibraryRemovals};

#[derive(Clone)]
pub enum LibraryListing {
    Loading,
    Listed(BridgeAskedLibraryListing),
    Failed(BridgeError),
}

/// What a failed read does to a list that is showing.
#[derive(Clone, Copy)]
enum FailedRead {
    Shows,
    KeepsList,
}

/// The libraries on this computer while a screen shows them. With none showing them, the list is
/// not kept, so a screen shows no rows from before.
pub struct WelcomeListings {
    /// The screens that show the list.
    showing: usize,
    state: LibraryListing,
    /// The library each read asks about, whose failed open a screen places.
    asked: Option<String>,
    read: CancellableTaskSlot,
    removal_listener: Option<Subscription>,
}

impl Default for WelcomeListings {
    fn default() -> Self {
        Self {
            showing: 0,
            state: LibraryListing::Loading,
            asked: None,
            read: CancellableTaskSlot::default(),
            removal_listener: None,
        }
    }
}

impl WelcomeListings {
    pub fn state(&self) -> &LibraryListing {
        &self.state
    }

    /// Show the list, whose reads say whether it has the library `asked` names.
    pub fn activate<H: LibraryRemovalHost>(
        &mut self,
        asked: Option<String>,
        host: Arc<H>,
        removals: &Entity<LibraryRemovals<H>>,
        unanswered: &UnansweredCount,
        cx: &mut Context<Self>,
    ) {
        self.asked = asked;
        self.show(host, removals, unanswered, cx);
    }

    /// Show the list to what asks about no library, such as a menu, and leave the one asked about.
    pub fn show<H: LibraryRemovalHost>(
        &mut self,
        host: Arc<H>,
        removals: &Entity<LibraryRemovals<H>>,
        unanswered: &UnansweredCount,
        cx: &mut Context<Self>,
    ) {
        self.showing += 1;
        self.refresh(host.clone(), unanswered, cx).detach();
        let count = unanswered.clone();
        self.removal_listener = Some(cx.subscribe(removals, move |list, _, _, cx| {
            list.refresh(host.clone(), &count, cx).detach();
        }));
    }

    /// Read the libraries again. The task ends when the read does, with what the read answered:
    /// none when a newer read or a deactivation cancelled it, or when the call ended cancelled or
    /// by the app's shutdown.
    pub fn refresh(
        &mut self,
        host: Arc<impl LibraryHost>,
        unanswered: &UnansweredCount,
        cx: &mut Context<Self>,
    ) -> Task<Option<Result<BridgeLibraryListing, BridgeError>>> {
        self.read_again(FailedRead::Shows, host, unanswered, cx)
    }

    /// [`Self::refresh`] for a read that nobody asked for: when the read fails, a list that is
    /// showing stays if it answers about the library asked for.
    pub fn reload(
        &mut self,
        host: Arc<impl LibraryHost>,
        unanswered: &UnansweredCount,
        cx: &mut Context<Self>,
    ) -> Task<Option<Result<BridgeLibraryListing, BridgeError>>> {
        self.read_again(FailedRead::KeepsList, host, unanswered, cx)
    }

    fn read_again(
        &mut self,
        failed: FailedRead,
        host: Arc<impl LibraryHost>,
        unanswered: &UnansweredCount,
        cx: &mut Context<Self>,
    ) -> Task<Option<Result<BridgeLibraryListing, BridgeError>>> {
        if matches!(self.state, LibraryListing::Failed(_)) {
            self.state = LibraryListing::Loading;
            cx.notify();
        }
        let query = host.list_libraries(self.asked.clone());
        // The read holds the sender, so the channel closes when the read is dropped.
        let (reading, answered) = async_channel::bounded(1);
        self.read.replace(|| {
            answer_command(unanswered, query, cx, move |list, answer, cx| {
                let answer = match answer {
                    CommandAnswer::Returned(listing) => Ok(listing),
                    CommandAnswer::Failed(error) => Err(error),
                };
                match (&answer, failed, &list.state) {
                    (Ok(listing), ..) => list.state = LibraryListing::Listed(listing.clone()),
                    (Err(_), FailedRead::KeepsList, LibraryListing::Listed(kept))
                        if kept.asked.as_ref().map(|asked| &asked.id) == list.asked.as_ref() => {}
                    (Err(error), ..) => list.state = LibraryListing::Failed(error.clone()),
                }
                cx.notify();
                // A caller that dropped the task waits for no answer.
                drop(reading.try_send(answer.map(|answer| answer.listing)));
            })
        });
        // A channel that closes with nothing sent is a read that ended with no answer.
        cx.foreground_executor().spawn(async move { answered.recv().await.ok() })
    }

    /// A screen that showed the list is gone. A screen that replaced it may show it already.
    pub fn deactivate(&mut self) {
        self.showing -= 1;
        if self.showing == 0 {
            self.removal_listener.take();
            self.read.cancel();
            self.state = LibraryListing::Loading;
        }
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
