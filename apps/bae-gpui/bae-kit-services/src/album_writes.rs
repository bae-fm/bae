use std::future::Future;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{AppHandle, BridgeError, BridgeRatingTarget, BridgeStars};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::Context;

pub trait AlbumWrites {
    fn set_rating(
        &self,
        target: BridgeRatingTarget,
        stars: Option<BridgeStars>,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static;

    fn set_hearted(
        &self,
        target: BridgeRatingTarget,
        hearted: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static;

    fn delete_album(&self, id: String) -> impl Future<Output = Result<(), BridgeError>> + 'static;

    /// The write answers true when the release's album went with it.
    fn delete_release(
        &self,
        id: String,
    ) -> impl Future<Output = Result<bool, BridgeError>> + 'static;

    fn set_primary_release(
        &self,
        album: String,
        release: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static;
}

impl AlbumWrites for AppHandle {
    fn set_rating(
        &self,
        target: BridgeRatingTarget,
        stars: Option<BridgeStars>,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        self.settings().set_rating(target, stars)
    }

    fn set_hearted(
        &self,
        target: BridgeRatingTarget,
        hearted: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        self.settings().set_hearted(target, hearted)
    }

    fn delete_album(&self, id: String) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        self.albums().delete_album(id)
    }

    fn delete_release(
        &self,
        id: String,
    ) -> impl Future<Output = Result<bool, BridgeError>> + 'static {
        self.albums().delete_release(id)
    }

    fn set_primary_release(
        &self,
        album: String,
        release: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        self.albums().set_primary_release(album, release)
    }
}

/// Heart feedback lasts until the write for that album or track completes.
#[derive(Default)]
pub struct PendingHeart {
    choices: Vec<(BridgeRatingTarget, bool)>,
}

impl PendingHeart {
    pub fn choice(&self, target: &BridgeRatingTarget) -> Option<bool> {
        self.choices.iter().find(|(key, _)| key == target).map(|(_, value)| *value)
    }

    pub fn choose(
        &mut self,
        target: BridgeRatingTarget,
        hearted: bool,
        writes: &impl AlbumWrites,
        count: &UnansweredCount,
        report: impl FnOnce(BridgeError, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        if self.choice(&target).is_some() {
            return;
        }
        self.choices.push((target.clone(), hearted));
        cx.notify();
        let mut command = count.command();
        let write = writes.set_hearted(target.clone(), hearted);
        cx.spawn(async move |owner, cx| {
            let result = command.run(write).await;
            owner.update_unless_released(cx, |store, cx| {
                store.choices.retain(|(key, _)| *key != target);
                if let Err(error) = result {
                    if !matches!(error, BridgeError::Cancelled | BridgeError::ShuttingDown) {
                        report(error, cx);
                    }
                }
                cx.notify();
            });
            drop(command);
        })
        .detach();
    }
}
