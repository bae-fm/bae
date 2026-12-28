use std::time::Duration;

use bae_gpui_bae_kit::{
    BridgeActivityLine, BridgeError, BridgeErrorCategory, BridgeMetadataWait, BridgeNotRunningTone,
    BridgeOpenError, BridgeSubsonicNotRunning, BridgeSubsonicStatus, BridgeSubsonicView,
    BridgeSyncIndicator,
};
use bae_gpui_components::GpuiProgressTrack;
use bae_gpui_services::{load_error::LoadError, settings_navigation::SettingsPage};
use bae_gpui_storage_manager::QueuePauseButton;
use bae_gpui_work_budgets::{
    activity_bar_glide_at_120_hz, activity_bar_glide_at_60_hz, activity_push, WorkBudget,
};
use gpui::TestAppContext;

use super::{dns_failure, downloads, share, uploads, Activity, Asked};

fn load_failure() -> LoadError {
    let error = BridgeError::internal("the file could not be read");
    LoadError::open("library".to_owned(), BridgeOpenError::Failed { error })
        .expect("a diagnostic failure is reported")
}

#[gpui::test]
async fn a_dismissed_problem_stays_away_until_it_returns(_cx: &mut TestAppContext) {
    let mut activity = Activity::open(None).await;
    assert!(!activity.shows("activity-button"));

    activity.indicator(true, Some(dns_failure()));
    activity.open_panel();
    assert!(activity.shows("activity-problem-SyncFailure-dismiss"));
    activity.press("activity-problem-SyncFailure-dismiss");
    assert!(!activity.shows("activity-problem-SyncFailure-dismiss"));
    assert!(activity.words().contains(&"Everything is up to date.".to_owned()));

    // Another value of the same failure lists nothing again.
    activity.indicator(false, Some(dns_failure()));
    assert!(!activity.shows("activity-button"));
    assert!(!activity.shows("popover"));

    activity.indicator(false, None);
    activity.indicator(false, Some(dns_failure()));
    activity.open_panel();
    assert!(activity.shows("activity-problem-SyncFailure-dismiss"));
    activity.finish();
}

#[gpui::test]
async fn the_panel_leaves_with_the_button(_cx: &mut TestAppContext) {
    let mut activity = Activity::open(None).await;
    activity.indicator(true, None);
    activity.open_panel();
    assert!(activity.shows("popover"));
    activity.indicator(false, None);
    assert!(!activity.shows("popover"));
    assert!(!activity.shows("activity-button"));
    activity.finish();
}

#[gpui::test]
async fn metadata_that_waits_keeps_the_open_panel_and_its_button(_cx: &mut TestAppContext) {
    let mut activity = Activity::open(None).await;
    activity.metadata(None);
    activity.open_panel();
    assert!(activity.words().contains(&"3 of 12 people".to_owned()));
    assert!(activity.shows("activity-button-spinner"));

    activity.metadata(Some(BridgeMetadataWait::MusicBrainzBusy));
    let words = activity.words();
    assert!(words.contains(&"Downloading metadata".to_owned()), "{words:?}");
    assert!(words.contains(&"MusicBrainz is busy".to_owned()), "{words:?}");
    assert!(activity.shows("popover"));
    assert!(activity.shows("activity-button-pause"));
    assert!(!activity.shows("activity-button-spinner"));

    activity
        .layers
        .component
        .counted(WorkBudget::discrete("Close the panel"), |window| window.shortcut("escape"));
    assert!(!activity.shows("popover"));
    assert!(!activity.shows("activity-button"));
    activity.finish();
}

#[gpui::test]
async fn a_pause_sends_the_opposite_of_what_the_line_shows(_cx: &mut TestAppContext) {
    let mut activity = Activity::open(None).await;
    activity.indicator(true, None);
    activity.uploading();
    activity.open_panel();
    activity.press("pause-uploads");
    assert_eq!(activity.layers.component.calls("set_sync_paused"), ["true"]);

    activity.push("Deliver the paused Uploading line", |sync| {
        sync.uploading.owe(Ok(Some(uploads(true))))
    });
    assert!(activity.words().contains(&"Paused".to_owned()));
    activity.press("pause-uploads");
    assert_eq!(activity.layers.component.calls("set_sync_paused"), ["true", "false"]);

    activity.finish();
}

#[gpui::test]
async fn a_pin_or_move_line_pauses_downloads(_cx: &mut TestAppContext) {
    let mut activity = Activity::open(None).await;
    activity.library.answer_downloads(|answers| answers.pause = Some(Ok(())));
    activity.indicator(true, None);
    activity.push("Deliver the Pinning line", |sync| sync.pinning.owe(Ok(Some(downloads(false)))));
    activity.open_panel();
    activity.press("pause-downloads");
    assert_eq!(activity.layers.component.calls("set_downloads_paused"), ["true"]);

    activity.push("End the Pinning line", |sync| sync.pinning.owe(Ok(None)));
    activity
        .push("Deliver the paused Moving line", |sync| sync.moving.owe(Ok(Some(downloads(true)))));
    assert!(activity.words().contains(&"Paused".to_owned()));
    activity.press("pause-downloads");
    assert_eq!(activity.layers.component.calls("set_downloads_paused"), ["true", "false"]);

    activity.finish();
}

#[gpui::test]
async fn each_action_closes_the_panel_and_runs(_cx: &mut TestAppContext) {
    let mut activity = Activity::open(Some(load_failure())).await;
    activity.indicator(false, Some(dns_failure()));
    activity.uploading();

    activity.open_panel();
    activity.press("activity-sync-settings");
    assert!(!activity.shows("popover"));
    assert_eq!(activity.asked.take(), [Asked::Settings(SettingsPage::Library)]);

    activity.open_panel();
    activity.press("activity-storage-manager");
    assert!(!activity.shows("popover"));
    assert_eq!(activity.asked.take(), [Asked::StorageManager]);

    activity.open_panel();
    activity.press("activity-problem-LibraryLoad-open");
    assert!(!activity.shows("popover"));
    assert!(activity.shows("alert"));
    activity.finish();
}

#[gpui::test]
async fn a_step_of_a_bar_renders_its_leaf_alone(_cx: &mut TestAppContext) {
    let mut activity = Activity::open(None).await;
    activity.indicator(true, None);
    activity.uploading();
    activity.push("Deliver the Pinning line", |sync| sync.pinning.owe(Ok(Some(downloads(false)))));
    activity.open_panel();

    let sync = &activity.sync;
    let budget = activity_push("Deliver a bar's step").allow_renders(
        std::any::type_name::<QueuePauseButton>(),
        0,
        "No pause changed",
    );
    let work = activity.layers.component.app.counted(budget, |_| {
        sync.bars.owe(Ok(vec![share(BridgeActivityLine::Uploads, 0.25)]));
    });
    let bars: usize = work
        .values()
        .filter_map(|window| window.renders.get(std::any::type_name::<GpuiProgressTrack>()))
        .map(|instances| instances.len())
        .sum();
    assert_eq!(bars, 1, "one line's bar renders: {work:#?}");
    activity.finish();
}

#[gpui::test]
async fn two_steps_in_one_tick_take_one_draw(_cx: &mut TestAppContext) {
    let mut activity = Activity::open(None).await;
    activity.indicator(true, None);
    activity.uploading();
    activity.open_panel();
    activity.push("Deliver two steps at once", |sync| {
        sync.bars.owe(Ok(vec![
            share(BridgeActivityLine::Uploads, 0.25),
            share(BridgeActivityLine::Pins, 0.5),
        ]))
    });
    activity.finish();
}

/// A pushed step moves the bar from the value on the screen over a quarter second.
async fn check_glide(frame: Duration, budget: WorkBudget) {
    let mut activity = Activity::open(None).await;
    activity.indicator(true, None);
    activity.uploading();
    activity.open_panel();
    activity.push("Deliver the bar's first value", |sync| {
        sync.bars.owe(Ok(vec![share(BridgeActivityLine::Uploads, 0.25)]))
    });
    let app = &mut activity.layers.component.app;
    app.cx.update(|cx| cx.set_reduce_motion(false));
    app.settle().unwrap();
    app.take_work();
    activity.sync.bars.owe(Ok(vec![share(BridgeActivityLine::Uploads, 0.75)]));
    app.settle_frames(frame).unwrap();
    budget.check(&app.take_work()).unwrap();
    activity.finish();
}

#[gpui::test]
async fn activity_line_bar_glides_at_60_hz(_cx: &mut TestAppContext) {
    check_glide(Duration::from_nanos(16_666_667), activity_bar_glide_at_60_hz()).await;
}

#[gpui::test]
async fn activity_line_bar_glides_at_120_hz(_cx: &mut TestAppContext) {
    check_glide(Duration::from_nanos(8_333_334), activity_bar_glide_at_120_hz()).await;
}

#[gpui::test]
async fn a_screen_reader_reads_the_panel_in_order(_cx: &mut TestAppContext) {
    let mut activity = Activity::open(Some(load_failure())).await;
    activity.indicator(false, Some(dns_failure()));
    activity.uploading();
    activity.open_panel();
    activity.layers.component.input.activate_accessibility();
    activity.layers.component.app.settle().unwrap();

    let window = &mut activity.layers.component.input;
    let controls = window
        .read_aria()
        .into_iter()
        .filter(|aria| aria["role"] == "Button" || aria["role"] == "ProgressIndicator")
        .map(|aria| aria["label"].as_str().expect("a control has a name").to_owned())
        .collect::<Vec<_>>();
    assert_eq!(
        controls,
        [
            "Activity",
            "Could not open",
            "Dismiss",
            "Something went wrong.",
            "Dismiss",
            "Open sync settings",
            "Pause",
            "Uploading",
            "Open storage manager",
        ]
    );
    let stops = (0..6)
        .map(|_| {
            window.shortcut("tab");
            window.focused_aria()["label"].as_str().expect("a stop has a name").to_owned()
        })
        .collect::<Vec<_>>();
    assert_eq!(
        stops,
        [
            "Could not open",
            "Dismiss",
            "Something went wrong.",
            "Dismiss",
            "Open sync settings",
            "Pause",
        ]
    );
    activity.finish();
}

#[gpui::test]
async fn the_subsonic_problem_names_its_network(_cx: &mut TestAppContext) {
    let mut activity = Activity::open(None).await;
    let subsonic = activity.subsonic.clone();
    activity.layers.component.app.cx.update(|cx| {
        let view = BridgeSubsonicView {
            status: BridgeSubsonicStatus::NotRunning {
                causes: vec![BridgeSubsonicNotRunning::NetworkGone { interface: "wlan0".into() }],
                tone: BridgeNotRunningTone::Warning,
            },
            networks: Vec::new(),
            password_saved: true,
        };
        subsonic.update(cx, |store, cx| store.apply(view, cx));
    });
    activity.layers.component.app.settle().unwrap();

    open_panel_with_a_network(&mut activity);
    activity.press("activity-subsonic-settings");
    assert_eq!(activity.asked.take(), [Asked::Settings(SettingsPage::Subsonic)]);

    open_panel_with_a_network(&mut activity);
    activity.press("activity-problem-SubsonicNotRunning-open");
    // The alert keeps each line's last two words together.
    assert!(activity.words().contains(&"Home Wi-Fi is not\u{a0}connected".to_owned()));
    activity.finish();
}

#[gpui::test]
async fn a_full_disk_opens_its_line_and_causes(_cx: &mut TestAppContext) {
    let mut activity = Activity::open(None).await;
    let full = BridgeError::diagnostic(BridgeErrorCategory::DiskFull, "os error 28");
    activity.push("Deliver the full disk", |sync| {
        sync.indicator.owe(Ok(BridgeSyncIndicator {
            spins: false,
            held: false,
            metadata_waiting: false,
            failure: None,
            full_disk: Some(full),
        }))
    });
    activity.open_panel();
    assert!(activity.words().contains(&"bae could not save a change".to_owned()));

    activity.press("activity-problem-FullDisk-open");
    // The alert keeps each line's last two words together.
    let words = activity.words();
    let causes = "There is no space left. Free up some space.\nos error 28";
    assert!(words.iter().any(|words| words.replace('\u{a0}', " ") == causes), "{words:?}");
    activity.finish();
}

/// Open the panel, which shows once more when the network's name arrives.
fn open_panel_with_a_network(activity: &mut Activity) {
    activity.layers.input(
        "Open the panel",
        3,
        "GPUI draws the press, the release and the network's name",
        |window| window.click("activity-button"),
    );
}
