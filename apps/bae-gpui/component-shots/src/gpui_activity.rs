use std::{rc::Rc, sync::Arc};

use bae_gpui::{activity_problems, ActivityParts, GpuiActivity};
use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeActivityBar, BridgeActivityLine, BridgeCloudProvider,
    BridgeDownloadQueueActivity, BridgeError, BridgeErrorCategory, BridgeFastValue,
    BridgeFastValueChange, BridgeMetadataActivity, BridgeMetadataWait, BridgeQueueWait,
    BridgeSyncIndicator, BridgeTransferBatch, BridgeTransferWait, BridgeUploadQueueActivity,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{LaunchProblems, SyncActivityRead, SyncActivityStore};
use bae_gpui_bae_kit_store::LatestFeed;
use bae_gpui_services::{
    network_names::NetworkNames, settings_navigation::SettingsNavigation,
    subsonic_store::SubsonicStore,
};
use bae_gpui_shots_harness::Scene;
use gpui::{AnyElement, App, AppContext, Entity, IntoElement, Task, Window};

use crate::{
    gpui_presentations::stack,
    gpui_transfer_queue_rate::{look, pauses, time_zone, Answered},
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 7] = [
    component("gpui.component.activity.up-to-date", |window, cx| {
        draw(|_, _| {}, UPLOADS_SHARE, window, cx)
    }),
    component("gpui.component.activity.transfers", |window, cx| draw(transfers, 0.43, window, cx)),
    component("gpui.component.activity.queues-held", |window, cx| {
        draw(queues_held, UPLOADS_SHARE, window, cx)
    }),
    component("gpui.component.activity.metadata", |window, cx| {
        draw(metadata, UPLOADS_SHARE, window, cx)
    }),
    component("gpui.component.activity.metadata-waits", |window, cx| {
        draw(metadata_waits, UPLOADS_SHARE, window, cx)
    }),
    component("gpui.component.activity.status-unknown", |window, cx| {
        draw(status_unknown, UPLOADS_SHARE, window, cx)
    }),
    component("gpui.component.activity.sync-needs-you", |window, cx| {
        draw(sync_needs_you, UPLOADS_SHARE, window, cx)
    }),
];

/// The share the board's component gives uploads where a row of the preview gives none.
const UPLOADS_SHARE: f64 = 0.4;

/// Writes the values a row of the preview shows into the activity store.
pub(super) type Show = fn(&SyncActivityStore, &mut App);

/// An activity store that reads what `show` writes, with the feed that fills its bars.
pub(super) struct Shown {
    pub(super) activity: SyncActivityStore,
    _bars: LatestFeed<f64>,
}

impl Shown {
    /// `show`'s values, with each of `shares` in its line's bar.
    pub(super) fn new(show: Show, shares: &[(BridgeActivityLine, f64)], cx: &mut App) -> Self {
        let activity = SyncActivityStore::new(cx);
        show(&activity, cx);
        let changes = shares
            .iter()
            .map(|&(line, fraction)| BridgeFastValueChange {
                key: number(line).into(),
                value: Some(BridgeFastValue::ActivityBar {
                    bar: BridgeActivityBar::Share { fraction },
                }),
            })
            .collect();
        let bars = activity.feed_bars(
            Answered::new(changes),
            BugReports::new(Arc::new(RecordingBugReporter::default())),
            |error| panic!("{error}"),
            cx,
        );
        Self { activity, _bars: bars }
    }

    /// The parts the Activity button and panel take, over this store.
    pub(super) fn parts(&self, window: &mut Window, cx: &mut App) -> ActivityParts {
        ActivityParts {
            activity: self.activity.clone(),
            subsonic: cx.new(|_| SubsonicStore::default()),
            launch: LaunchProblems::default(),
            library_load: cx.new(|_| None),
            read_names: Rc::new(|_, _| Task::ready(NetworkNames::default())),
            stack: stack(window, cx),
            navigation: cx.new(|_| SettingsNavigation::default()),
            open_settings: Rc::new(|_, _| {}),
            open_storage_manager: Rc::new(|_, _| {}),
            look: look(cx),
            time_zone: time_zone(cx),
        }
    }
}

/// The number of a line's bar, as the stream keys it.
fn number(line: BridgeActivityLine) -> &'static [u8] {
    match line {
        BridgeActivityLine::Uploads => b"0",
        BridgeActivityLine::Pins => b"1",
        BridgeActivityLine::MovingToThisDevice => b"2",
        BridgeActivityLine::SyncingChanges => b"3",
    }
}

pub(super) fn batch(done: u32, total: u32) -> BridgeTransferBatch {
    BridgeTransferBatch { done, total }
}

fn transfers(activity: &SyncActivityStore, cx: &mut App) {
    activity.apply_syncing(true, cx);
    let uploads = BridgeUploadQueueActivity { batch: batch(1, 2), wait: None, paused: false };
    activity.apply_uploads(Some(uploads), cx);
    let pins = BridgeDownloadQueueActivity { batch: batch(1, 3), wait: None, paused: false };
    activity.apply_pins(Some(pins), cx);
    let moving = BridgeDownloadQueueActivity { batch: batch(0, 1), wait: None, paused: false };
    activity.apply_moving_to_this_device(Some(moving), cx);
}

fn queues_held(activity: &SyncActivityStore, cx: &mut App) {
    let wait = Some(BridgeTransferWait::Metered);
    let uploads = BridgeUploadQueueActivity { batch: batch(1, 2), wait, paused: false };
    activity.apply_uploads(Some(uploads), cx);
    let held = |batch| BridgeDownloadQueueActivity {
        batch,
        wait: Some(BridgeQueueWait::Transfer { wait: BridgeTransferWait::Paused }),
        paused: true,
    };
    activity.apply_pins(Some(held(batch(1, 3))), cx);
    activity.apply_moving_to_this_device(Some(held(batch(0, 1))), cx);
}

fn metadata(activity: &SyncActivityStore, cx: &mut App) {
    let line = BridgeMetadataActivity { batch: batch(3, 12), share: 0.25, wait: None };
    activity.apply_metadata(Some(line), cx);
}

fn metadata_waits(activity: &SyncActivityStore, cx: &mut App) {
    let wait = Some(BridgeMetadataWait::MusicBrainzBusy);
    let line = BridgeMetadataActivity { batch: batch(3, 12), share: 0.25, wait };
    activity.apply_metadata(Some(line), cx);
}

fn status_unknown(activity: &SyncActivityStore, cx: &mut App) {
    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "the read failed");
    activity.fail(error, SyncActivityRead::Indicator, cx);
}

fn sync_needs_you(activity: &SyncActivityStore, cx: &mut App) {
    let category = BridgeErrorCategory::SignedOut { provider: BridgeCloudProvider::Dropbox };
    let failure = Some(BridgeError::diagnostic(category, "the token was revoked"));
    activity.apply_indicator(
        BridgeSyncIndicator {
            ring: None,
            held: false,
            metadata_waiting: false,
            failure,
            full_disk: None,
        },
        cx,
    );
    activity.apply_syncing(true, cx);
}

fn draw(show: Show, uploads_share: f64, window: &mut Window, cx: &mut App) -> AnyElement {
    let shown: Entity<(Shown, Entity<GpuiActivity>)> =
        window.use_keyed_state("activity", cx, |window, cx| {
            let shares = [
                (BridgeActivityLine::Uploads, uploads_share),
                (BridgeActivityLine::Pins, 0.3),
                (BridgeActivityLine::MovingToThisDevice, 0.2),
            ];
            let shown = Shown::new(show, &shares, cx);
            let parts = shown.parts(window, cx);
            let problems = activity_problems(&parts, cx);
            let pauses = pauses(cx);
            let panel =
                cx.new(|cx| GpuiActivity::new(parts, pauses, problems, Rc::new(|_, _| {}), cx));
            (shown, panel)
        });
    let panel = shown.read(cx).1.clone();
    preview(panel).into_any_element()
}
