//! The library's stores over reads a test controls, as an open library's service makes them.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeDownloadCounts, BridgeDownloadProgress, BridgeError,
    BridgeFastValueChange, BridgeMediaControlPlayback, BridgePlaybackTimeline,
    BridgePlaybackValueState, BridgePlaybackValues, BridgePreviewState, BridgeQueueStatus,
    BridgeRemotePlayback, BridgeRepeatMode, BridgeTrackBuffered, BridgeTrackBufferedChange,
    BridgeTrackSpan, BridgeTransfersFastValueChange, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    fixed_value, CastStore, CommonSources, CommonSubscriptions, ConfigStore, PlaybackSources,
    PlaybackStore, SyncActivityStore, SyncSources, SyncStatusStore, TransferSources,
};
use bae_gpui_bae_kit_store::{
    DownloadStore, FastStream, LatestStream, OutboxStore, SubscriptionEnd, UnansweredCount,
};
use bae_gpui_fake_core::{fake_config, fake_seed, fake_up_next, FakeStream, FakeSync, OwedAnswers};
use gpui::{App, AppContext, Entity};

/// The stores the reads write into, which a test reads.
#[derive(Clone)]
pub struct Stores {
    pub config: ConfigStore,
    pub sync_status: SyncStatusStore,
    pub sync_activity: SyncActivityStore,
    pub outbox: Entity<OutboxStore>,
    pub download: Entity<DownloadStore>,
    pub playback: Entity<PlaybackStore>,
    pub cast: CastStore,
}

/// What core feeds of `track`: the shares of it that are here, or that it has none.
pub fn held_parts(track: &str, spans: Option<&[(f64, f64)]>) -> Vec<BridgeTrackBufferedChange> {
    let value = spans.map(|spans| BridgeTrackBuffered {
        ranges: spans.iter().map(|&(start, end)| BridgeTrackSpan { start, end }).collect(),
    });
    vec![BridgeTrackBufferedChange { key: track.into(), value }]
}

pub struct Followed {
    pub stores: Stores,
    /// The feed of the tracks' parts that are here, which a test answers.
    pub buffered: Arc<FakeStream<BridgeTrackBufferedChange>>,
    /// Keeps the reads running.
    subscriptions: Entity<CommonSubscriptions>,
}

impl Followed {
    pub fn stop(&self, cx: &mut App) -> Vec<SubscriptionEnd> {
        self.subscriptions.update(cx, |subscriptions, _| subscriptions.stop())
    }
}

/// Fails the test on a read that a test did not mean to fail.
pub fn no_failure(operation: &'static str, error: &BridgeError, _: &mut App) {
    panic!("{operation} failed ({error})");
}

/// Sources of a library that plays nothing.
pub fn stopped_sources() -> PlaybackSources {
    PlaybackSources {
        values: fixed_value(BridgePlaybackValues {
            state: BridgePlaybackValueState::Stopped,
            volume: 1.,
            is_muted: false,
            remote: BridgeRemotePlayback::Local,
            failure: None,
        }),
        queue_status: fixed_value(BridgeQueueStatus {
            context: None,
            shuffled: false,
            repeat_mode: BridgeRepeatMode::Off,
            has_next: false,
            has_previous: false,
            is_empty: true,
        }),
        up_next: fixed_value(fake_up_next(Vec::new())),
        preview: fixed_value(BridgePreviewState::Idle),
        media_control: fixed_value(BridgeMediaControlPlayback::Library {
            state: BridgePlaybackValueState::Stopped,
        }),
        timeline: fixed_value(BridgePlaybackTimeline { library: None, preview: None }),
        receivers: fixed_value(Vec::new()),
        picker_empty: fixed_value(true),
    }
}

/// The reads of a library that plays `playback` and moves no files, with sync's reads from `sync`.
pub fn idle_sources<A: FastStream<Change = BridgeFastValueChange>>(
    playback: PlaybackSources,
    sync: SyncSources<A>,
    line: &OwedAnswers,
) -> CommonSources<A, FakeStream<BridgeTransfersFastValueChange>> {
    let seed = fake_seed();
    CommonSources {
        playback,
        config: fixed_value(fake_config("followed")),
        saving: fixed_value(seed.saving),
        recorded_storage: fixed_value(seed.recorded_storage),
        transfers: TransferSources {
            uploads_paused: fixed_value(false),
            download_counts: fixed_value(BridgeDownloadCounts {
                total: BridgeDownloadProgress { queued: 0, active: 0, waiting: 0, failed: 0 },
                has_entries: false,
                has_failures: false,
                wait: None,
                paused: false,
            }),
            upload_releases: FakeStream::new(line, "feed_outbox_transfers"),
            upload_total: FakeStream::new(line, "feed_outbox_transfers.total"),
            download_releases: FakeStream::new(line, "feed_download_transfers"),
        },
        sync,
    }
}

/// The stores of a library that reads `sources`, whose config store starts from the fake's.
pub fn follow_library<
    A: FastStream<Change = BridgeFastValueChange>,
    T: FastStream<Change = BridgeTransfersFastValueChange>,
>(
    sources: CommonSources<A, T>,
    line: &OwedAnswers,
    unanswered: &UnansweredCount,
    on_read_error: impl Fn(&'static str, &BridgeError, &mut App) + 'static,
    log: impl Fn(&'static str, &BridgeError) + 'static,
    cx: &mut App,
) -> Followed {
    let buffered = FakeStream::new(line, "feed_track_buffered");
    let (track_buffered, buffered_feed) = LatestStream::track_buffered(
        buffered.clone(),
        |error, _| panic!("the buffered feed failed ({error})"),
        cx,
    );
    let playback = cx.new(|cx| {
        PlaybackStore::new(
            track_buffered,
            unanswered.clone(),
            |error| panic!("an upcoming read did not close ({error})"),
            cx,
        )
    });
    let seed = fake_seed();
    let stores = Stores {
        config: ConfigStore::new(fake_config("followed"), seed.saving, seed.recorded_storage, cx),
        sync_status: SyncStatusStore::new(cx),
        sync_activity: SyncActivityStore::new(cx),
        outbox: cx.new(|_| OutboxStore::new(seed.uploads_paused)),
        download: cx.new(|_| DownloadStore::default()),
        playback,
        cast: CastStore::new(cx),
    };
    let subscriptions = cx.new(|cx| {
        CommonSubscriptions::start(
            sources,
            buffered_feed,
            stores.config.clone(),
            stores.sync_status.clone(),
            stores.sync_activity.clone(),
            stores.outbox.clone(),
            stores.download.clone(),
            stores.playback.clone(),
            stores.cast.clone(),
            BugReports::new(Arc::new(RecordingBugReporter::default())),
            unanswered,
            on_read_error,
            log,
            cx,
        )
    });
    Followed { stores, buffered, subscriptions }
}

/// The stores of a library that plays `playback`, whose sync is new and whose other reads are
/// idle.
pub fn follow_playback(
    playback: PlaybackSources,
    line: &OwedAnswers,
    unanswered: &UnansweredCount,
    on_read_error: impl Fn(&'static str, &BridgeError, &mut App) + 'static,
    cx: &mut App,
) -> Followed {
    let sync = FakeSync::open(line).sync_sources();
    follow_library(
        idle_sources(playback, sync, line),
        line,
        unanswered,
        on_read_error,
        |operation, error| panic!("{operation} failed ({error})"),
        cx,
    )
}
