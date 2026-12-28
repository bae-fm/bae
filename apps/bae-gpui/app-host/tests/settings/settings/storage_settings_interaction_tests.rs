use bae_gpui_app_host::component_window::enabled;
use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, BridgeCacheLimit, BridgeCacheLimitChoice, BridgeDeviceStorage,
    BridgeError, BridgeErrorCategory, BridgeStorageKind, BridgeStoragePart,
};
use bae_gpui_fake_core::{FakeLibrary, RecordedCall};
use bae_gpui_services::settings_navigation::SettingsPage;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::Settings;
use crate::test_strings::english;

/// What this computer keeps, with the data a reset left when `before_reset`.
fn kept(before_reset: bool) -> BridgeDeviceStorage {
    let limit =
        |choice, gigabytes: u64| BridgeCacheLimit { choice, bytes: gigabytes * 1_000_000_000 };
    let part = |kind, bytes| BridgeStoragePart { kind, bytes };
    let mut parts = vec![
        part(BridgeStorageKind::Pinned, 6_100_000_000),
        part(BridgeStorageKind::Cache, 1_800_000_000),
    ];
    let old = before_reset.then_some(3_000_000_000);
    parts.extend(old.map(|bytes| part(BridgeStorageKind::BeforeReset, bytes)));
    let limits =
        vec![limit(BridgeCacheLimitChoice::Gb20, 20), limit(BridgeCacheLimitChoice::Gb50, 50)];
    BridgeDeviceStorage {
        total: parts.iter().map(|part| part.bytes).sum(),
        parts,
        cache: 1_800_000_000,
        can_clear_cache: true,
        cache_limit: limits[0],
        cache_limits: limits,
        before_reset: old,
    }
}

/// The Storage pane over a computer that keeps [`kept`].
async fn storage(before_reset: bool) -> Settings {
    let library = FakeLibrary::new("library-1");
    library.publish_device_storage(Ok(kept(before_reset)));
    let mut settings = Settings::open(library).await;
    settings.show_page("settings-pane-4");
    settings
}

/// Opens the question of *Delete…*.
fn ask_to_delete(settings: &mut Settings) {
    settings.window.click("settings-delete-old-library");
    settings.app.settle().expect("the question opens");
}

#[gpui::test]
async fn clear_cache_clears_the_cache(_cx: &mut TestAppContext) {
    let mut settings = storage(false).await;
    assert!(settings.texts().contains(&"1.8 GB".to_string()));

    let budget = WorkBudget::discrete("clear_cache_clears_the_cache")
        .allow_draws(3, "The click's press and release, then the measurement without the cache");
    let calls = settings.calls_of(budget, |window| window.click("settings-clear-cache"));
    assert_eq!(calls, [RecordedCall::new("clear_cache", "")]);
    assert!(!enabled(&mut settings.window, "Clear cache"));
    assert!(!settings.texts().contains(&"1.8 GB".to_string()));
    settings.read_aloud();
    assert_eq!(settings.window.alert_message(), None);
    settings.finish();
}

#[gpui::test]
async fn choosing_a_cache_limit_sets_it(_cx: &mut TestAppContext) {
    let mut settings = storage(false).await;
    settings.mark_choice("settings-cache-limit", "down");

    let budget = WorkBudget::discrete("choosing_a_cache_limit_sets_it");
    let calls = settings.calls_of(budget, |window| window.shortcut("enter"));
    assert_eq!(calls, [RecordedCall::new("set_cache_limit", "Gb50")]);
    assert_eq!(settings.chosen("Keep up to"), "50 GB");
    settings.finish();
}

#[gpui::test]
async fn turning_off_ask_before_unpinning_saves_it(_cx: &mut TestAppContext) {
    let mut settings = storage(false).await;

    let budget = WorkBudget::discrete("turning_off_ask_before_unpinning_saves_it")
        .allow_draws(3, "The click's press and release, then core's answer");
    let calls = settings.calls_of(budget, |window| window.click("settings-ask-before-unpinning"));
    assert_eq!(calls, [RecordedCall::new("set_ask_before_unpinning", "false")]);
    assert!(!settings.switched_on("Ask before unpinning"));
    settings.finish();
}

#[gpui::test]
async fn delete_asks_first(_cx: &mut TestAppContext) {
    let mut settings = storage(true).await;

    let budget = WorkBudget::discrete("delete_asks_first");
    let calls = settings.calls_of(budget, |window| window.click("settings-delete-old-library"));
    assert_eq!(calls, []);
    settings.node("AlertDialog", "Delete the old library?");
    assert_eq!(
        settings.window.alert_message().as_deref(),
        Some(
            "bae will delete 3 GB from this computer. You cannot get this data back. Your library \
             stays as it is."
        )
    );
    settings.finish();
}

#[gpui::test]
async fn cancel_keeps_the_old_library(_cx: &mut TestAppContext) {
    let mut settings = storage(true).await;
    ask_to_delete(&mut settings);

    let budget = WorkBudget::discrete("cancel_keeps_the_old_library");
    let calls = settings.calls_of(budget, |window| window.click("alert-answer-1"));
    assert_eq!(calls, []);
    assert!(settings.texts().contains(&"Old library".to_string()));
    settings.read_aloud();
    assert_eq!(settings.window.alert_message(), None);
    settings.finish();
}

#[gpui::test]
async fn confirming_deletes_the_old_library(_cx: &mut TestAppContext) {
    let mut settings = storage(true).await;
    ask_to_delete(&mut settings);

    let budget = WorkBudget::discrete("confirming_deletes_the_old_library").allow_draws(
        4,
        "The click's press and release, the measurement without the data, then the deletion's \
             end",
    );
    let calls = settings.calls_of(budget, |window| window.click("alert-answer-0"));
    assert_eq!(calls, [RecordedCall::new("delete_data_from_before_reset", "")]);
    assert!(!settings.texts().contains(&"Old library".to_string()));
    settings.read_aloud();
    assert_eq!(settings.window.alert_message(), None);
    settings.finish();
}

/// While the deletion runs the row stays, with a ring in place of *Delete…*:
/// once the measurement no longer has the old library, which bae takes off it
/// as the deletion starts, and after the person leaves the pane and comes back.
#[gpui::test]
async fn the_row_stays_while_the_deletion_runs(_cx: &mut TestAppContext) {
    let mut settings = storage(true).await;
    ask_to_delete(&mut settings);
    settings.app.host.line.hold("delete_data_from_before_reset");
    settings.window.click("alert-answer-0");
    settings.app.host.libraries[0].publish_device_storage(Ok(kept(false)));
    settings.app.settle().expect("the measurement without the old library shows");
    let row_stays = |settings: &mut Settings| {
        assert!(settings.texts().contains(&"Old library".to_string()));
        assert!(settings.window.visual.debug_bounds("settings-delete-old-library").is_none());
    };
    row_stays(&mut settings);

    settings.show_page("settings-pane-0");
    settings.show_page("settings-pane-4");
    row_stays(&mut settings);

    settings.app.host.line.release("delete_data_from_before_reset");
    settings.app.settle().expect("the deletion ends");
    assert!(!settings.texts().contains(&"Old library".to_string()));
    settings.finish();
}

/// The question stays while another window shows another pane, and its answer
/// still deletes.
#[gpui::test]
async fn confirming_deletes_after_another_window_selects_a_pane(_cx: &mut TestAppContext) {
    let mut settings = storage(true).await;
    ask_to_delete(&mut settings);
    settings.app.select_settings_page(SettingsPage::SaveAs);
    settings.app.settle().expect("the other pane opens");

    let budget = WorkBudget::discrete("confirming_deletes_after_another_window_selects_a_pane");
    let calls = settings.calls_of(budget, |window| window.click("alert-answer-0"));
    assert_eq!(calls, [RecordedCall::new("delete_data_from_before_reset", "")]);
    let texts = settings.texts();
    // The pane list and the pane's heading both say it.
    assert_eq!(texts.iter().filter(|text| *text == "Save as").count(), 2, "{texts:?}");
    assert!(!texts.contains(&"Clear cache".to_string()), "{texts:?}");
    settings.read_aloud();
    assert_eq!(settings.window.alert_message(), None);
    settings.finish();
}

#[gpui::test]
async fn retry_reads_the_storage_again(_cx: &mut TestAppContext) {
    let mut settings = storage(false).await;
    let failure =
        BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "The storage cannot be read.");
    let line = failure.localized_line(&english()).expect("a busy read says why");
    settings.app.host.libraries[0].fail_device_storage(failure);
    settings.app.settle().expect("the failed measurement shows");
    assert!(!settings.texts().contains(&"Clear cache".to_string()));
    assert!(settings.texts().contains(&line));

    let budget = WorkBudget::discrete("retry_reads_the_storage_again").allow_draws(
        4,
        "GPUI draws the press, the release, the answer and the focused button's leaving",
    );
    let calls = settings.calls_of(budget, |window| window.click("storage-failed-retry"));
    // The failed read ends as the new one starts.
    let retried = ["subscribe_device_storage", "subscribe_device_storage.cancel"];
    assert_eq!(calls, retried.map(|name| RecordedCall::new(name, "")));
    let texts = settings.texts();
    for shown in ["Clear cache", "6.1 GB", "1.8 GB", "20 GB"] {
        assert!(texts.contains(&shown.to_string()), "{shown} is missing: {texts:?}");
    }
    assert!(!texts.contains(&line), "{texts:?}");
    settings.finish();
}
