//! The services and stores of one open library, which the app's own `AppService` contains.

use std::{future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports,
    strings::{MessageBugs, Strings},
    BridgeError, BridgePlaybackValueState,
};
use bae_gpui_bae_kit_store::{
    DownloadStore, LatestStream, OutboxStore, SubscriptionEnd, UnansweredCount,
};
use gpui::{App, AppContext, BackgroundExecutor, Entity, Task};

use crate::{
    close_library,
    media_session::{MediaError, MediaEvent, MediaOccurrences, MediaPublication, MediaSession},
    CastStart, CastStore, CommonSources, CommonSubscriptions, ConfigStore, DeviceTimeZone,
    ImageCore, ImageStore, Library, LibraryProjectionStore, LibrarySession, LibrarySessionHandle,
    MembershipStore, PlaybackSettings, PlaybackStore, ReadDeviceZone, SyncActivityStore,
    SyncStatusStore,
};

type Log = dyn Fn(&'static str, &BridgeError);

/// The services and stores of one open library that BaeKit's `AppService` has. The app's own
/// `AppService` contains it, since Rust has no class inheritance. Each open library has its own, so
/// switching libraries makes new stores.
pub struct AppService<H: LibrarySessionHandle> {
    handle: Arc<H>,
    library: Rc<Library<H>>,
    images: ImageStore<H>,
    device_time_zone: Entity<DeviceTimeZone>,
    zone_refresh: Option<Task<()>>,
    read_device_zone: ReadDeviceZone,
    playback_store: Entity<PlaybackStore>,
    config_store: ConfigStore,
    sync_status_store: SyncStatusStore,
    cast_store: CastStore,
    /// What sync and the transfers are doing, which the Activity button and panel show.
    sync_activity_store: SyncActivityStore,
    /// The cast the person started last, while it connects, whichever place started it.
    cast_start: Entity<CastStart>,
    membership_store: Entity<MembershipStore<H::MembershipReads>>,
    outbox_store: Entity<OutboxStore>,
    download_store: Entity<DownloadStore>,
    common_subscriptions: Entity<CommonSubscriptions>,
    library_projection_store: Entity<LibraryProjectionStore>,
    /// The system's media controls while this library has them.
    media_control_service: Option<Entity<MediaSession>>,
    log: Rc<Log>,
}

/// What plays in the open library and how playback is set, as its playback store has them now.
#[derive(Clone)]
pub struct PlaybackReadings {
    store: Entity<PlaybackStore>,
}

impl PlaybackReadings {
    /// What plays now.
    pub fn now_playing<'a>(&self, cx: &'a App) -> &'a BridgePlaybackValueState {
        self.store.read(cx).now_playing().read(cx)
    }

    /// The volume, mute and repeat mode; `None` until core has said them.
    pub fn settings(&self, cx: &App) -> Option<PlaybackSettings> {
        self.store.read(cx).settings(cx)
    }
}

impl<H: LibrarySessionHandle> AppService<H> {
    /// Make the services and stores of the opened library over its `library`, tell core the
    /// device's time zone and start the reads that last as long as the library. A failure the
    /// person should see goes to `report`, one that only needs a log to `log`, and a bug to
    /// `reporter` and `bugs`. `images` reads the library's pictures, which the app also shows.
    pub fn new(
        session: LibrarySession<H>,
        library: Rc<Library<H>>,
        images: ImageStore<H>,
        strings: Entity<Strings>,
        bugs: MessageBugs,
        reporter: BugReports,
        unanswered: UnansweredCount,
        report: impl Fn(&'static str, &BridgeError, &mut App) + Clone + 'static,
        log: impl Fn(&'static str, &BridgeError) + 'static,
        cx: &mut App,
    ) -> Self {
        let LibrarySession {
            handle,
            seed,
            config,
            sort_language: _,
            device_time_zone,
            device_time_zone_error,
            read_device_zone,
        } = session;
        let log: Rc<Log> = Rc::new(log);
        if let Some(error) = device_time_zone_error {
            log("Read the playback time zone", &error);
        }
        if let Err(error) = handle.tell_device_time_zone(device_time_zone.clone()) {
            report("Tell core the playback time zone", &error, cx);
        }
        // Core and the screens share the zone this device is in.
        let device_time_zone = cx.new(|_| device_time_zone);
        let buffered_log = log.clone();
        let (track_buffered, buffered_feed) = LatestStream::track_buffered(
            handle.feed_track_buffered(),
            move |error, _| buffered_log("Read buffered playback ranges", &error),
            cx,
        );
        let upcoming_log = log.clone();
        let playback_store = cx.new(|cx| {
            PlaybackStore::new(
                track_buffered,
                unanswered.clone(),
                move |error| upcoming_log("Cancel an upcoming queue read", &error),
                cx,
            )
        });
        let config_store = ConfigStore::new(config, seed.saving, seed.recorded_storage, cx);
        let sync_status_store = SyncStatusStore::new(cx);
        let sync_activity_store = SyncActivityStore::new(cx);
        let outbox_store = cx.new(|_| OutboxStore::new(seed.uploads_paused));
        let download_store = cx.new(|_| DownloadStore::default());
        let cast_store = CastStore::new(cx);
        let settings = handle.settings();
        let common_log = log.clone();
        let common_subscriptions = cx.new(|cx| {
            CommonSubscriptions::start(
                CommonSources::new(handle.as_ref(), settings.as_ref()),
                buffered_feed,
                config_store.clone(),
                sync_status_store.clone(),
                sync_activity_store.clone(),
                outbox_store.clone(),
                download_store.clone(),
                playback_store.clone(),
                cast_store.clone(),
                reporter.clone(),
                &unanswered,
                report.clone(),
                move |operation, error| common_log(operation, error),
                cx,
            )
        });
        let membership_log = log.clone();
        let membership_store = cx.new(|cx| {
            let mut store = MembershipStore::new(
                handle.membership_reads(),
                &unanswered,
                reporter.clone(),
                move |error| membership_log("Follow library membership", error),
                cx,
            );
            store.start(cx);
            store
        });
        let projection_log = log.clone();
        let library_projection_store = cx.new(|cx| {
            let initial = Rc::new(Strings::new(strings.read(cx).locales().clone(), bugs.clone()));
            cx.observe(&strings, move |projection: &mut LibraryProjectionStore, strings, cx| {
                let locale = strings.read(cx).locales().clone();
                projection.install_strings(Rc::new(Strings::new(locale, bugs.clone())), cx);
            })
            .detach();
            LibraryProjectionStore::new(
                unanswered.clone(),
                initial,
                reporter.clone(),
                move |error| projection_log("Cancel a library read", &error),
                cx,
            )
        });
        let cast_start = cx.new(|_| {
            CastStart::new(library.cast(), unanswered.clone(), move |error, cx| {
                report("Cast to a receiver", &error, cx)
            })
        });
        Self {
            handle,
            library,
            images,
            device_time_zone,
            zone_refresh: None,
            read_device_zone,
            playback_store,
            config_store,
            sync_status_store,
            cast_store,
            sync_activity_store,
            cast_start,
            membership_store,
            outbox_store,
            download_store,
            common_subscriptions,
            library_projection_store,
            media_control_service: None,
            log,
        }
    }

    pub fn handle(&self) -> &Arc<H> {
        &self.handle
    }

    pub fn library_id<'a>(&self, cx: &'a App) -> &'a str {
        &self.config_store.config().read(cx).library_id
    }

    /// The library's operations, through which a test changes the open library.
    #[cfg(feature = "test-utils")]
    pub fn library(&self) -> &Library<H> {
        &self.library
    }

    pub fn playback_readings(&self) -> PlaybackReadings {
        PlaybackReadings { store: self.playback_store.clone() }
    }

    /// The device's zone as it is now and as it changes, empty while it could not be read.
    pub fn device_time_zone(&self) -> &Entity<DeviceTimeZone> {
        &self.device_time_zone
    }

    pub fn config_store(&self) -> &ConfigStore {
        &self.config_store
    }

    pub fn sync_status_store(&self) -> &SyncStatusStore {
        &self.sync_status_store
    }

    pub fn sync_activity_store(&self) -> &SyncActivityStore {
        &self.sync_activity_store
    }

    pub fn playback_store(&self) -> &Entity<PlaybackStore> {
        &self.playback_store
    }

    pub fn library_projection_store(&self) -> &Entity<LibraryProjectionStore> {
        &self.library_projection_store
    }

    pub fn cast_store(&self) -> &CastStore {
        &self.cast_store
    }

    /// The cast the person started last, which every place that lists receivers shows.
    pub fn cast_start(&self) -> &Entity<CastStart> {
        &self.cast_start
    }

    pub fn outbox_store(&self) -> &Entity<OutboxStore> {
        &self.outbox_store
    }

    pub fn download_store(&self) -> &Entity<DownloadStore> {
        &self.download_store
    }

    pub fn membership_store(&self) -> &Entity<MembershipStore<H::MembershipReads>> {
        &self.membership_store
    }

    /// Read the device's time zone again, which may have changed since the library opened.
    pub fn refresh_device_time_zone(&mut self, cx: &App) {
        let zone = self.device_time_zone.clone();
        let log = self.log.clone();
        let refresh = (self.read_device_zone)(cx.background_executor());
        self.zone_refresh = Some(cx.spawn(async move |cx| {
            let next = match refresh.await {
                Ok(next) => Some(next),
                Err(error) => {
                    log("Refresh the playback time zone", &error);
                    None
                }
            };
            zone.update(cx, |zone, cx| zone.change(next, cx));
        }));
    }

    /// Show what plays on the system's media controls, whose commands come over `events`.
    pub fn activate_media_controls(
        &mut self,
        occurrences: MediaOccurrences,
        events: async_channel::Receiver<MediaEvent>,
        publish: impl FnMut(MediaPublication, &mut App) + 'static,
        raise: impl Fn(&mut App) + 'static,
        report: impl Fn(MediaError, &mut App) + 'static,
        cx: &mut App,
    ) where
        H: ImageCore,
    {
        self.media_control_service = Some(MediaSession::follow(
            &self.playback_store,
            self.images.clone(),
            self.library.playback(),
            self.library.preview_audio(),
            occurrences,
            events,
            publish,
            raise,
            report,
            cx,
        ));
    }

    /// Clear the system's media controls of this library, which follows nothing after.
    pub fn deactivate_media_controls(&mut self, cx: &mut App) {
        if let Some(service) = self.media_control_service.take() {
            service.update(cx, |service, cx| service.close(cx));
        }
    }

    /// Stop the reads that last as long as the library, wait for each cancelled one and close the
    /// store, writing each step to `closing` when the app shows the close. The library is closed
    /// whether or not this fails.
    pub fn close(
        self,
        background: BackgroundExecutor,
        closing: Option<Arc<H::Closing>>,
        cx: &mut App,
    ) -> impl Future<Output = Result<(), BridgeError>> + use<H> {
        drop(self.images);
        drop(self.library);
        let projection_ends =
            self.library_projection_store.update(cx, LibraryProjectionStore::close);
        drop(self.zone_refresh);
        self.cast_start.update(cx, CastStart::close);
        let common_ends =
            self.common_subscriptions.update(cx, |subscriptions, _| subscriptions.stop());
        let upcoming_ends = self.playback_store.update(cx, PlaybackStore::close_upcoming);
        let membership_ends: Vec<SubscriptionEnd> =
            self.membership_store.update(cx, |membership, _| membership.stop());
        async move {
            for read in membership_ends
                .into_iter()
                .chain(projection_ends)
                .chain(common_ends)
                .chain(upcoming_ends)
            {
                read.wait().await;
            }
            close_library(self.handle, &background, closing).await
        }
    }
}
