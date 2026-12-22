use std::sync::Arc;

use bae_gpui_bae_kit::{BridgeError, BridgeOpenError};
use gpui::BackgroundExecutor;

use crate::{Library, LibraryHost, LibrarySessionHandle};

#[derive(Debug)]
pub enum LibraryOpenFailure {
    Failed(BridgeOpenError),
    SeedFailed { error: BridgeError, close_error: Option<Box<BridgeError>> },
    Superseded { close_error: Option<Box<BridgeError>> },
}

pub struct LibrarySessionOpener {
    background: BackgroundExecutor,
    sort_language: String,
}

impl LibrarySessionOpener {
    pub fn new(background: BackgroundExecutor, sort_language: String) -> Self {
        Self { background, sort_language }
    }

    pub async fn open_by_id<H: LibraryHost>(
        &self,
        host: Arc<H>,
        library_id: String,
        opening: Arc<H::Opening>,
        is_current: impl Fn() -> bool,
    ) -> Result<Library<H::Handle>, LibraryOpenFailure> {
        self.finish_open(
            host.open_library(library_id, false, opening, &self.background),
            is_current,
        )
        .await
    }

    /// Start with a current request. The caller keeps the request running through cleanup after superseding it.
    pub async fn open_with<H: LibrarySessionHandle>(
        &self,
        make_handle: impl FnOnce() -> Result<Arc<H>, BridgeOpenError> + Send + 'static,
        is_current: impl Fn() -> bool,
    ) -> Result<Library<H>, LibraryOpenFailure> {
        self.finish_open(self.background.spawn(async move { make_handle() }), is_current).await
    }

    async fn finish_open<H: LibrarySessionHandle>(
        &self,
        opening: impl std::future::Future<Output = Result<Arc<H>, BridgeOpenError>>,
        is_current: impl Fn() -> bool,
    ) -> Result<Library<H>, LibraryOpenFailure> {
        let handle = match opening.await {
            Ok(handle) => handle,
            Err(error) => return Err(LibraryOpenFailure::Failed(error)),
        };
        if !is_current() {
            let close_error =
                Library::close_handle(handle, &self.background, None).await.err().map(Box::new);
            return Err(LibraryOpenFailure::Superseded { close_error });
        }
        let seeded = Library::read(&handle, &self.background, self.sort_language.clone()).await;
        match seeded {
            Ok(library) if is_current() => Ok(library),
            result => {
                let close_error =
                    Library::close_handle(handle, &self.background, None).await.err().map(Box::new);
                match result {
                    Err(error) => Err(LibraryOpenFailure::SeedFailed { error, close_error }),
                    Ok(_) => Err(LibraryOpenFailure::Superseded { close_error }),
                }
            }
        }
    }
}
