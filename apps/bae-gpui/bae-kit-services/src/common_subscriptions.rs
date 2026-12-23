use std::{rc::Rc, sync::Arc};

use bae_bridge_playback::{
    BridgeListedCastReceiver, BridgeMediaControlPlayback, BridgePlayback, BridgePlaybackTimeline,
    BridgePlaybackValues, BridgePreviewState, BridgeQueueEntry, BridgeQueueStatus,
    BridgeTrackBuffered,
};
use bae_gpui_bae_kit::{
    diagnostics::report_bug, AppHandle, BridgeConfig, BridgeDownloadCounts,
    BridgeDownloadTransferProgress, BridgeError, BridgeFastValueChange, BridgeOutboxFeeds,
    BridgeQueueWait, BridgeRecordedStorage, BridgeReleaseUploadTransfer, BridgeSaving,
    BridgeTransfersFastValueChange, BridgeUploadTransfer, BugReporter, TransfersFastValueStream,
};
use bae_gpui_bae_kit_store::{
    Delivery, DownloadStore, FastStream, LatestFeed, OutboxStore, PulledValues, ScreenSubscription,
    SubscriptionEnd, UnansweredCount,
};
use gpui::{App, Context, Entity};

use crate::{
    bridge_list_queries::values, playback_value_handler::PlaybackValueHandler,
    sync_subscriptions::SyncSubscriptions, CastStore, ConfigStore, LibrarySessionHandle,
    LibrarySettings, PlaybackStore, SyncActivityStore, SyncSources, SyncStatusStore,
};

/// The playback reads the open library's handle gives.
pub struct PlaybackSources {
    pub values: Arc<PulledValues<BridgePlaybackValues>>,
    pub queue_status: Arc<PulledValues<BridgeQueueStatus>>,
    pub up_next: Arc<PulledValues<Vec<BridgeQueueEntry>>>,
    pub preview: Arc<PulledValues<BridgePreviewState>>,
    pub media_control: Arc<PulledValues<BridgeMediaControlPlayback>>,
    pub timeline: Arc<PulledValues<BridgePlaybackTimeline>>,
    pub receivers: Arc<PulledValues<Vec<BridgeListedCastReceiver>>>,
    pub picker_empty: Arc<PulledValues<bool>>,
}

impl PlaybackSources {
    pub(crate) fn live(playback: Arc<BridgePlayback>) -> Self {
        Self {
            values: values!(playback.subscribe_playback_values(), std::convert::identity),
            queue_status: values!(playback.subscribe_queue_status(), std::convert::identity),
            up_next: values!(playback.subscribe_up_next(), std::convert::identity),
            preview: values!(playback.subscribe_preview(), std::convert::identity),
            media_control: values!(playback.subscribe_media_control(), std::convert::identity),
            timeline: values!(playback.subscribe_playback_timeline(), std::convert::identity),
            receivers: values!(playback.subscribe_cast_receivers(), std::convert::identity),
            picker_empty: values!(
                playback.subscribe_cast_picker_lists_nothing(),
                std::convert::identity
            ),
        }
    }
}

/// The transfer queues' reads and feeds the open library's handle gives.
pub struct TransferSources<F: FastStream<Change = BridgeTransfersFastValueChange>> {
    pub uploads_paused: Arc<PulledValues<bool>>,
    pub download_counts: Arc<PulledValues<BridgeDownloadCounts>>,
    pub upload_releases: Arc<F>,
    pub upload_total: Arc<F>,
    pub download_releases: Arc<F>,
}

impl TransferSources<TransfersFastValueStream> {
    pub(crate) fn live(handle: &AppHandle) -> Self {
        let sync = handle.sync();
        let transfers = handle.transfers();
        let BridgeOutboxFeeds::Streams { releases, total } = transfers.feed_outbox_transfers();
        Self {
            uploads_paused: values!(sync.subscribe_uploads_paused(), std::convert::identity),
            download_counts: values!(transfers.subscribe_download_counts(), std::convert::identity),
            upload_releases: releases,
            upload_total: total,
            download_releases: transfers.feed_download_transfers(),
        }
    }
}

/// What [`CommonSubscriptions`] reads of the open library, beside the buffered feed, whose stream
/// the playback store has from its start.
pub struct CommonSources<
    A: FastStream<Change = BridgeFastValueChange>,
    T: FastStream<Change = BridgeTransfersFastValueChange>,
> {
    pub playback: PlaybackSources,
    pub config: Arc<PulledValues<BridgeConfig>>,
    pub saving: Arc<PulledValues<BridgeSaving>>,
    pub recorded_storage: Arc<PulledValues<BridgeRecordedStorage>>,
    pub transfers: TransferSources<T>,
    pub sync: SyncSources<A>,
}

impl<
        A: FastStream<Change = BridgeFastValueChange>,
        T: FastStream<Change = BridgeTransfersFastValueChange>,
    > CommonSources<A, T>
{
    pub fn new(
        handle: &impl LibrarySessionHandle<ActivityBars = A, Transfers = T>,
        settings: &impl LibrarySettings,
    ) -> Self {
        Self {
            playback: handle.playback_sources(),
            config: settings.subscribe_config(),
            saving: settings.subscribe_saving(),
            recorded_storage: settings.subscribe_recorded_storage(),
            transfers: handle.transfer_sources(),
            sync: handle.sync_sources(),
        }
    }
}

/// The fast streams' feeds, which stop with the subscriptions.
struct Feeds {
    _track_buffered: LatestFeed<BridgeTrackBuffered>,
    _activity_bars: LatestFeed<f64>,
    _release_uploads: LatestFeed<BridgeReleaseUploadTransfer>,
    _upload_total: LatestFeed<BridgeUploadTransfer>,
    _download_releases: LatestFeed<BridgeDownloadTransferProgress>,
}

pub(crate) type ReadError = dyn Fn(&'static str, &BridgeError, &mut App);
pub(crate) type CancelError = dyn Fn(&'static str, &BridgeError);

/// The reads that last as long as the open library, which write into its stores.
pub struct CommonSubscriptions {
    playback_values: PlaybackValueHandler,
    config_store: ConfigStore,
    outbox_store: Entity<OutboxStore>,
    download_store: Entity<DownloadStore>,
    playback_store: Entity<PlaybackStore>,
    cast_store: CastStore,
    reads: Vec<ScreenSubscription>,
    sync: SyncSubscriptions,
    feeds: Option<Feeds>,
}

impl CommonSubscriptions {
    /// Start each read and feed. `on_read_error` hears each failed answer that the window shows,
    /// and `log` each failed cancellation and each failed sync read, which a store shows, both
    /// with what was being read.
    pub fn start<
        A: FastStream<Change = BridgeFastValueChange>,
        T: FastStream<Change = BridgeTransfersFastValueChange>,
    >(
        sources: CommonSources<A, T>,
        track_buffered: LatestFeed<BridgeTrackBuffered>,
        config_store: ConfigStore,
        sync_status_store: SyncStatusStore,
        sync_activity_store: SyncActivityStore,
        outbox_store: Entity<OutboxStore>,
        download_store: Entity<DownloadStore>,
        playback_store: Entity<PlaybackStore>,
        cast_store: CastStore,
        reporter: Arc<dyn BugReporter>,
        unanswered: &UnansweredCount,
        on_read_error: impl Fn(&'static str, &BridgeError, &mut App) + 'static,
        log: impl Fn(&'static str, &BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let on_read_error: Rc<ReadError> = Rc::new(on_read_error);
        let log: Rc<CancelError> = Rc::new(log);
        let failures = (on_read_error, log.clone());
        let CommonSources { playback, config, saving, recorded_storage, transfers, sync } = sources;
        let mut reads = vec![
            read(
                playback.values,
                unanswered,
                "Read playback",
                &failures,
                cx,
                |this, answer, cx| match answer {
                    Ok(values) => this.playback_values.apply(values, cx),
                    Err(error) => this
                        .playback_store
                        .update(cx, |store, cx| store.fail_values_read(error, cx)),
                },
            ),
            read(
                playback.timeline,
                unanswered,
                "Read playback timing",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(timeline) = answer {
                        this.playback_store
                            .update(cx, |store, cx| store.apply_timeline(timeline, cx));
                    }
                },
            ),
            read(
                playback.receivers,
                unanswered,
                "Read cast receivers",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(receivers) = answer {
                        this.cast_store.set_receivers(receivers, cx);
                    }
                },
            ),
            read(
                playback.picker_empty,
                unanswered,
                "Read cast availability",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(lists_nothing) = answer {
                        this.cast_store.set_lists_nothing(lists_nothing, cx);
                    }
                },
            ),
            read(
                playback.queue_status,
                unanswered,
                "Read queue status",
                &failures,
                cx,
                |this, answer, cx| match answer {
                    Ok(status) => this.playback_values.apply_queue_status(status, cx),
                    Err(error) => this
                        .playback_store
                        .update(cx, |store, cx| store.fail_queue_status_read(error, cx)),
                },
            ),
            read(
                playback.media_control,
                unanswered,
                "Read media controls",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(media) = answer {
                        this.playback_store
                            .update(cx, |store, cx| store.apply_media_control(media, cx));
                    }
                },
            ),
            read(
                playback.up_next,
                unanswered,
                "Read Up Next",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(entries) = answer {
                        this.playback_values.apply_up_next(entries, cx);
                    }
                },
            ),
            read(
                playback.preview,
                unanswered,
                "Read file preview",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(preview) = answer {
                        this.playback_store
                            .update(cx, |store, cx| store.apply_preview(preview, cx));
                    }
                },
            ),
        ];
        reads.extend([
            read(config, unanswered, "Read settings", &failures, cx, |this, answer, cx| {
                if let Ok(config) = answer {
                    this.config_store.apply_config_snapshot(config, cx);
                }
            }),
            read(saving, unanswered, "Read saving settings", &failures, cx, |this, answer, cx| {
                if let Ok(saving) = answer {
                    this.config_store.apply_saving_snapshot(saving, cx);
                }
            }),
            read(
                recorded_storage,
                unanswered,
                "Read recorded storage",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(recorded) = answer {
                        this.config_store.apply_recorded_storage_snapshot(recorded, cx);
                    }
                },
            ),
            read(
                transfers.uploads_paused,
                unanswered,
                "Read the upload pause",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(paused) = answer {
                        this.outbox_store
                            .update(cx, |store, cx| store.apply_uploads_paused(paused, cx));
                    }
                },
            ),
            read(
                transfers.download_counts,
                unanswered,
                "Read download counts",
                &failures,
                cx,
                |this, answer, cx| {
                    if let Ok(counts) = answer {
                        let paused = counts.wait == Some(BridgeQueueWait::Paused);
                        this.download_store
                            .update(cx, |store, cx| store.apply_downloads_paused(paused, cx));
                    }
                },
            ),
        ]);
        let activity_bars = sync_activity_store.feed_bars(sync.bars.clone(), reporter.clone(), cx);
        let upload_failed = failures.0.clone();
        let (release_uploads, upload_total) = outbox_store.read(cx).feed_transfers(
            transfers.upload_releases,
            transfers.upload_total,
            reporter.clone(),
            move |error, cx| upload_failed("Read upload progress", &error, cx),
            cx,
        );
        let download_releases = download_store.read(cx).release_progress().fed(
            transfers.download_releases,
            reporter.clone(),
            download_feed_bug(reporter),
            cx,
        );
        let sync = SyncSubscriptions::start(
            sync,
            sync_status_store,
            sync_activity_store,
            unanswered,
            log,
            cx,
        );
        Self {
            playback_values: PlaybackValueHandler::new(playback_store.clone(), cast_store.clone()),
            config_store,
            outbox_store,
            download_store,
            playback_store,
            cast_store,
            reads,
            sync,
            feeds: Some(Feeds {
                _track_buffered: track_buffered,
                _activity_bars: activity_bars,
                _release_uploads: release_uploads,
                _upload_total: upload_total,
                _download_releases: download_releases,
            }),
        }
    }

    /// Stop each read and feed. The ends are of the reads, which closing the library waits for.
    pub fn stop(&mut self) -> Vec<SubscriptionEnd> {
        drop(self.feeds.take());
        self.reads.iter_mut().map(ScreenSubscription::stop).chain(self.sync.stop()).collect()
    }
}

/// The download feed has no failed reads, so a pulled failure of it is the bridge's bug.
fn download_feed_bug(reporter: Arc<dyn BugReporter>) -> impl FnMut(BridgeError, &mut App) {
    move |error, _| {
        let detail = format!("The download feed answered {error:?}");
        report_bug(reporter.as_ref(), "Read download progress", &detail, &detail);
    }
}

pub(crate) fn read<V: PartialEq + 'static, T: 'static>(
    source: Arc<PulledValues<V>>,
    unanswered: &UnansweredCount,
    operation: &'static str,
    (on_read_error, on_cancel_error): &(Rc<ReadError>, Rc<CancelError>),
    cx: &Context<T>,
    mut apply: impl FnMut(&mut T, Result<V, BridgeError>, &mut Context<T>) + 'static,
) -> ScreenSubscription {
    let on_read_error = on_read_error.clone();
    let on_cancel_error = on_cancel_error.clone();
    let mut read = ScreenSubscription::default();
    read.start_with_context(
        source,
        unanswered,
        cx,
        move |owner, answer, cx| {
            if let Err(error) = &answer {
                on_read_error(operation, error, cx);
            }
            apply(owner, answer, cx);
            // The stores tell their observers; this entity shows nothing.
            Delivery::Unchanged
        },
        |_| {},
        move |error| on_cancel_error(operation, &error),
    );
    read
}
