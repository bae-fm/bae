use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{AppHandle, ArtworkAnalyzerCallback, BridgeError};
use gpui::BackgroundExecutor;

use crate::{LibrarySessionHandle, LibrarySessionSeed, LibrarySettings};

pub struct Library<H: LibrarySessionHandle> {
    handle: Arc<H>,
    settings: Arc<H::Settings>,
}

impl<H: LibrarySessionHandle> Library<H> {
    pub(crate) async fn read(handle: &Arc<H>) -> Result<Self, BridgeError> {
        let uploads_paused = handle.get_uploads_paused().await?;
        let settings = handle.settings();
        LibrarySessionSeed::read(uploads_paused, settings.clone()).await?;
        settings.clone().get_config().await?;
        Ok(Self { handle: handle.clone(), settings })
    }

    pub fn register_artwork_analyzer(&self, analyzer: Box<dyn ArtworkAnalyzerCallback>) {
        self.handle.register_artwork_analyzer(analyzer);
    }

    pub fn subscribe_members_view(&self) -> Arc<<H::Settings as LibrarySettings>::Members> {
        self.settings.subscribe_members_view()
    }

    pub fn save_playback(&self) -> impl Future<Output = Result<(), BridgeError>> + use<H> {
        let handle = self.handle.clone();
        async move { handle.save_playback().await }
    }

    pub async fn close(
        self,
        background: &BackgroundExecutor,
        closing: Option<Arc<H::Closing>>,
    ) -> Result<(), BridgeError> {
        Self::close_handle(self.handle, background, closing).await
    }

    pub(crate) async fn close_handle(
        handle: Arc<H>,
        background: &BackgroundExecutor,
        closing: Option<Arc<H::Closing>>,
    ) -> Result<(), BridgeError> {
        background.spawn(async move { handle.close_library(closing) }).await
    }
}

impl Library<AppHandle> {
    pub fn rename_profile(
        &self,
        name: String,
    ) -> impl Future<Output = Result<(), BridgeError>> + use<> {
        self.settings.clone().rename_profile(name)
    }
}

#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
impl Library<AppHandle> {
    pub fn work_counts(&self) -> (u64, u64) {
        (
            bae_gpui_bae_kit::core_work_count(self.handle.clone()),
            bae_gpui_bae_kit::undelivered_live_query_changes(self.handle.clone()),
        )
    }
}
