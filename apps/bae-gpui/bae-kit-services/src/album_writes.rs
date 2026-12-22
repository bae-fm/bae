use std::future::Future;

use bae_gpui_bae_kit::{
    AppHandle, BridgeAlbumHeadDetail, BridgeError, BridgeRatingTarget, BridgeStars,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::Context;

use super::Library;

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

    fn set_primary_release(
        &self,
        album: String,
        release: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static;
}

impl AlbumWrites for Library<AppHandle> {
    fn set_rating(
        &self,
        target: BridgeRatingTarget,
        stars: Option<BridgeStars>,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        self.settings.clone().set_rating(target, stars)
    }

    fn set_hearted(
        &self,
        target: BridgeRatingTarget,
        hearted: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        self.settings.clone().set_hearted(target, hearted)
    }

    fn delete_album(&self, id: String) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        self.handle.albums().delete_album(id)
    }

    fn set_primary_release(
        &self,
        album: String,
        release: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        self.handle.albums().set_primary_release(album, release)
    }
}

pub trait AlbumDisplayWrites {
    fn set_library_full_width(
        &self,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static;

    fn set_album_head_detail(
        &self,
        detail: BridgeAlbumHeadDetail,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static;
}

impl AlbumDisplayWrites for Library<AppHandle> {
    fn set_library_full_width(
        &self,
        enabled: bool,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        self.settings.clone().set_library_full_width(enabled)
    }

    fn set_album_head_detail(
        &self,
        detail: BridgeAlbumHeadDetail,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        let line = self.album_head_writes.clone();
        let settings = self.settings.clone();
        async move {
            let _turn = line.lock().await;
            settings.set_album_head_detail(detail).await
        }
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
        let pending = count.begin();
        let write = writes.set_hearted(target.clone(), hearted);
        cx.spawn(async move |owner, cx| {
            let result = write.await;
            drop(owner.update(cx, |store, cx| {
                store.choices.retain(|(key, _)| *key != target);
                if let Err(error) = result {
                    if !matches!(error, BridgeError::Cancelled | BridgeError::ShuttingDown) {
                        report(error, cx);
                    }
                }
                cx.notify();
            }));
            drop(pending);
        })
        .detach();
    }
}
