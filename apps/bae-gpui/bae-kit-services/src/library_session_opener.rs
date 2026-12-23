use std::{future::Future, sync::Arc};

use bae_gpui_bae_kit::{
    strings::{DesktopTimeZone, PlaybackTimeZone},
    BridgeConfig, BridgeError, BridgeOpenError,
};
use gpui::{App, AsyncApp, BackgroundExecutor, Task};

use crate::{HostWiring, LibraryHost, LibrarySessionHandle, LibrarySessionSeed, LibrarySettings};

/// How an open ended.
#[derive(Debug)]
pub enum Outcome<S> {
    Opened(S),
    KeychainLocked,
    Superseded,
    /// Why the open failed. `cleanup` is why closing the handle that the open had acquired failed
    /// as well.
    Failed {
        error: BridgeOpenError,
        cleanup: Option<BridgeError>,
    },
}

/// An open library and what was read from it, which its service is made from.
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

type MakeService<H, S> = Box<dyn Fn(LibrarySession<H>, &mut App) -> S>;

/// Opens a library, reads what its session starts with and makes the session's service.
pub struct LibrarySessionOpener<H: LibrarySessionHandle, S> {
    background: BackgroundExecutor,
    sort_language: String,
    make_service: MakeService<H, S>,
}

impl<H: LibrarySessionHandle, S> LibrarySessionOpener<H, S> {
    pub fn new(
        background: BackgroundExecutor,
        sort_language: String,
        make_service: impl Fn(LibrarySession<H>, &mut App) -> S + 'static,
    ) -> Self {
        Self { background, sort_language, make_service: Box::new(make_service) }
    }

    /// Open the library `library_id`, the open's steps written into `opening`'s stream. The caller
    /// keeps the request running through cleanup after superseding it.
    pub async fn open_by_id<W: LibraryHost<Handle = H>>(
        &self,
        wiring: &HostWiring<W>,
        library_id: String,
        opening: Arc<W::Opening>,
        is_current: impl Fn() -> bool,
        cx: &mut AsyncApp,
    ) -> Outcome<S> {
        self.finish_open(
            wiring.open_handle(library_id, false, opening, &self.background),
            is_current,
            cx,
        )
        .await
    }

    /// Start with a current request. The caller keeps the request running through cleanup after
    /// superseding it.
    pub async fn open_with(
        &self,
        make_handle: impl FnOnce() -> Result<Arc<H>, BridgeOpenError> + Send + 'static,
        is_current: impl Fn() -> bool,
        cx: &mut AsyncApp,
    ) -> Outcome<S> {
        self.finish_open(self.background.spawn(async move { make_handle() }), is_current, cx).await
    }

    async fn finish_open(
        &self,
        opening: impl Future<Output = Result<Arc<H>, BridgeOpenError>>,
        is_current: impl Fn() -> bool,
        cx: &mut AsyncApp,
    ) -> Outcome<S> {
        let handle = match opening.await {
            Ok(handle) => handle,
            // Core fails every open, by id or of what a create, restore or reset returned, this
            // way while the keychain is locked.
            Err(BridgeOpenError::KeychainLocked { error }) => {
                tracing::warn!(%error, "The keychain is locked");
                return Outcome::KeychainLocked;
            }
            Err(error) => return Outcome::Failed { error, cleanup: None },
        };
        if !is_current() {
            self.close_superseded(handle).await;
            return Outcome::Superseded;
        }
        match self.read(handle.clone()).await {
            Ok(session) if is_current() => {
                Outcome::Opened(cx.update(|cx| (self.make_service)(session, cx)))
            }
            Ok(_) => {
                self.close_superseded(handle).await;
                Outcome::Superseded
            }
            Err(error) => {
                tracing::error!(%error, "Could not read the library's initial settings");
                let cleanup = close_library(handle, &self.background, None).await.err();
                Outcome::Failed { error: BridgeOpenError::Failed { error }, cleanup }
            }
        }
    }

    async fn read(&self, handle: Arc<H>) -> Result<LibrarySession<H>, BridgeError> {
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

    async fn close_superseded(&self, handle: Arc<H>) {
        if let Err(error) = close_library(handle, &self.background, None).await {
            tracing::error!(%error, "Could not close the superseded library");
        }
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
