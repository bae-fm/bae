use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeError, BridgeReleaseStorageAction, LibraryHome};
use bae_gpui_bae_kit_services::{UnpinAnswer, UnpinAsk, UnpinStep};
use bae_gpui_fake_core::RecordedCall;
use bae_gpui_storage_manager::{unpin_confirmation, PendingUnpin};
use gpui::{App, AppContext, TestAppContext, Window};

use crate::storage_action_stage::Actions;
use crate::test_strings::english;

const UNPINNING: &[&str] = &["set_ask_before_unpinning", "unpin_releases"];

fn unpinned(releases: &str) -> RecordedCall {
    RecordedCall::new("unpin_releases", releases)
}

#[gpui::test]
async fn asks_only_while_the_setting_is_on(_cx: &mut TestAppContext) {
    let mut actions = Actions::open(|_, _| {}).await;
    actions.library.answer_downloads(|answers| answers.unpin = Some(Ok(())));
    actions.run(BridgeReleaseStorageAction::Unpin, "a", "Low Tide Hours");
    assert!(actions.calls(UNPINNING).is_empty());
    actions.stage.input("Cancel", |window| window.click("alert-answer-1"));
    assert!(actions.calls(UNPINNING).is_empty());

    let config = actions.config.clone();
    actions.stage.app.cx.update(|cx| {
        config.update(cx, |config, _| config.ask_before_unpinning = false);
    });
    actions.run(BridgeReleaseStorageAction::Unpin, "a", "Low Tide Hours");
    assert_eq!(actions.calls(UNPINNING), [unpinned(r#"["a"]"#)]);
    actions.finish();
}

#[gpui::test]
async fn ticked_box_turns_the_setting_off_and_then_unpins(_cx: &mut TestAppContext) {
    let mut actions = Actions::open(|_, _| {}).await;
    actions.library.answer_downloads(|answers| answers.unpin = Some(Ok(())));
    let selected = actions.selected(&["a", "b"], BridgeReleaseStorageAction::Unpin);
    actions.run_on(BridgeReleaseStorageAction::Unpin, selected.targets());
    actions.stage.input("Tick the box", |window| window.click("alert-suppression"));
    actions.stage.input("Unpin", |window| window.click("alert-answer-0"));
    assert_eq!(
        actions.calls(UNPINNING),
        [RecordedCall::new("set_ask_before_unpinning", "false"), unpinned(r#"["a", "b"]"#)]
    );
    drop(selected);
    actions.finish();
}

#[gpui::test]
async fn failed_setting_stops_the_unpin(_cx: &mut TestAppContext) {
    let mut actions = Actions::open(|library, _| {
        library.config_edit = Err(BridgeError::config("The setting was not saved"));
    })
    .await;
    actions.run(BridgeReleaseStorageAction::Unpin, "a", "Low Tide Hours");
    actions.stage.input("Tick the box", |window| window.click("alert-suppression"));
    actions.stage.input("Unpin", |window| window.click("alert-answer-0"));
    assert!(actions.calls(&["unpin_releases"]).is_empty());
    assert_eq!(actions.error().as_deref(), Some("Something went wrong with your settings."));
    actions.finish();
}

#[gpui::test]
async fn alert_has_its_names_and_starts_on_unpin(_cx: &mut TestAppContext) {
    let mut actions = Actions::open(|_, _| {}).await;
    actions.library.answer_downloads(|answers| answers.unpin = Some(Ok(())));
    actions.stage.input.activate_accessibility();
    actions.run(BridgeReleaseStorageAction::Unpin, "a", "Low Tide Hours");
    let message = actions.stage.input.alert_message().expect("the alert is open");
    assert!(message.starts_with("bae will remove its files from this computer now."));
    let tree = actions.stage.input.tree().to_string();
    for name in ["Unpin Low Tide Hours?", "Unpin", "Cancel", "Do not show this again"] {
        assert!(tree.contains(name), "{name}");
    }
    // Space presses the focused button, which is Unpin.
    actions.stage.input("Press Space", |window| window.press_space());
    assert_eq!(actions.calls(UNPINNING), [unpinned(r#"["a"]"#)]);
    actions.finish();
}

#[gpui::test]
fn alert_wording(cx: &mut TestAppContext) {
    let strings = cx.update(|cx| english().into_entity(cx));
    let mut alert = |pending: PendingUnpin, home: LibraryHome| {
        cx.update(|cx| {
            let home = cx.new(|_| home);
            let alert = unpin_confirmation(
                &pending,
                &home,
                &strings,
                Rc::new(|_, _: &mut Window, _: &mut App| {}),
                cx,
            );
            (alert.title.to_string(), alert.message.expect("a message").to_string())
        })
    };
    let release = || PendingUnpin::Release { title: "Low Tide Hours".into() };
    let one = alert(release(), LibraryHome::Cloud);
    assert_eq!(one.0, "Unpin Low Tide Hours?");
    let several = alert(PendingUnpin::Releases { count: 3 }, LibraryHome::Cloud);
    assert_eq!(several.0, "Unpin 3 releases?");
    assert_ne!(one.1, several.1);

    let kept_on = || LibraryHome::Computer("Ana’s Mac".into());
    let one = alert(release(), kept_on());
    assert!(one.1.contains("The release stays on Ana’s Mac"), "{}", one.1);
    let several = alert(PendingUnpin::Releases { count: 3 }, kept_on());
    assert!(several.1.contains("The releases stay on Ana’s Mac"), "{}", several.1);
}

#[test]
fn setting_off_unpins_at_once() {
    assert_eq!(UnpinAsk::WITHOUT_ASKING, [UnpinStep::Unpin]);
}

#[test]
fn unpin_sends_the_unpin() {
    assert_eq!(
        UnpinAsk::steps(UnpinAnswer::Confirm { dont_show_again: false }),
        [UnpinStep::Unpin]
    );
}

#[test]
fn cancel_sends_nothing() {
    assert!(UnpinAsk::steps(UnpinAnswer::Cancel).is_empty());
}
