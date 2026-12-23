use std::sync::Arc;

use bae_gpui_bae_kit::{
    strings::{DesktopTimeZone, PlaybackTimeZone},
    BridgeConfig, BridgeError, BridgeOpenError,
};
use gpui::{BackgroundExecutor, Task};

use crate::{LibraryHost, LibrarySessionHandle, LibrarySessionSeed, LibrarySettings};

#[derive(Debug)]
pub enum LibraryOpenFailure {
    Failed(BridgeOpenError),
    SeedFailed { error: BridgeError, close_error: Option<Box<BridgeError>> },
    Superseded { close_error: Option<Box<BridgeError>> },
}

/// An open library and what was read from it before the app publishes its session.
pub struct LibrarySession<H> {
    pub handle: Arc<H>,
    pub seed: LibrarySessionSeed,
    pub config: BridgeConfig,
    /// The language the library sorts in.
    pub sort_language: String,
    /// The zone the library's plays are dated in.
    pub playback_zone: PlaybackTimeZone,
    /// Why the device's zone could not be read, which leaves `playback_zone` empty.
    pub playback_zone_error: Option<BridgeError>,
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
    ) -> Result<LibrarySession<H::Handle>, LibraryOpenFailure> {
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
    ) -> Result<LibrarySession<H>, LibraryOpenFailure> {
        self.finish_open(self.background.spawn(async move { make_handle() }), is_current).await
    }

    async fn finish_open<H: LibrarySessionHandle>(
        &self,
        opening: impl std::future::Future<Output = Result<Arc<H>, BridgeOpenError>>,
        is_current: impl Fn() -> bool,
    ) -> Result<LibrarySession<H>, LibraryOpenFailure> {
        let handle = match opening.await {
            Ok(handle) => handle,
            Err(error) => return Err(LibraryOpenFailure::Failed(error)),
        };
        if !is_current() {
            let close_error =
                close_library(handle, &self.background, None).await.err().map(Box::new);
            return Err(LibraryOpenFailure::Superseded { close_error });
        }
        match self.read(handle.clone()).await {
            Ok(session) if is_current() => Ok(session),
            result => {
                let close_error =
                    close_library(handle, &self.background, None).await.err().map(Box::new);
                match result {
                    Err(error) => Err(LibraryOpenFailure::SeedFailed { error, close_error }),
                    Ok(_) => Err(LibraryOpenFailure::Superseded { close_error }),
                }
            }
        }
    }

    async fn read<H: LibrarySessionHandle>(
        &self,
        handle: Arc<H>,
    ) -> Result<LibrarySession<H>, BridgeError> {
        let uploads_paused = handle.get_uploads_paused().await?;
        let settings = handle.settings();
        let seed = LibrarySessionSeed::read(uploads_paused, settings.clone()).await?;
        let config = settings.clone().get_config().await?;
        settings.set_sort_language(self.sort_language.clone()).await?;
        let playback_zone = PlaybackTimeZone::default();
        let playback_zone_error = match read_device_zone(&self.background).await {
            Ok(zone) => {
                playback_zone.set(Some(zone));
                None
            }
            Err(error) => Some(error),
        };
        handle.install_playback_time_zone(playback_zone.clone())?;
        Ok(LibrarySession {
            handle,
            seed,
            config,
            sort_language: self.sort_language.clone(),
            playback_zone,
            playback_zone_error,
        })
    }
}

/// Closes the library off the foreground, since its shutdown blocks. The handle closes even on
/// failure.
pub async fn close_library<H: LibrarySessionHandle>(
    handle: Arc<H>,
    background: &BackgroundExecutor,
    closing: Option<Arc<H::Closing>>,
) -> Result<(), BridgeError> {
    background.spawn(async move { handle.close_library(closing) }).await
}

pub fn read_device_zone(
    background: &BackgroundExecutor,
) -> Task<Result<DesktopTimeZone, BridgeError>> {
    background.spawn(async { DesktopTimeZone::try_system().map_err(BridgeError::config) })
}
