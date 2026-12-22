use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{AppHandle, BridgeError};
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

    pub fn subscribe_members_view(&self) -> Arc<<H::Settings as LibrarySettings>::Members> {
        self.settings.subscribe_members_view()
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
