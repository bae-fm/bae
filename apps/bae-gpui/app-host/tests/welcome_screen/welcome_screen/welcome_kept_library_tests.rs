//! The welcome window over a library that a computer keeps (spec §6.5), while that computer does
//! not answer, and the removal of such a library.

use bae_gpui_bae_kit::{BridgeBeforeRemoval, BridgeBootstrapState, BridgeBootstrapStatus};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_fixtures::{
    settings::kept_library::COMPUTER,
    welcome_screen::{
        computer_not_reached, libraries_with_a_damaged_one_kept_here, libraries_with_one_kept_here,
        libraries_with_one_kept_on_another_computer, new_computer, INVITE_CODE, RESTORE_CODE,
    },
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::welcome_interaction_tests::choose_line;
use crate::FakeApp;

const NOT_REACHED: &str = "The computer that keeps this library does not answer";
const KEEPS_TRYING: &str = "bae keeps trying.";
const CONFIRMATION: &str = "412 778";
/// Why a window draws as a setup runs and does not reach the computer.
const TRIED: &str = "the press, the release, the setup that runs, its answer and the field's keys";

async fn welcome(host: FakeBridgeHost) -> FakeApp {
    let app = FakeApp::open(host).await;
    app.settle().unwrap();
    app
}

fn shows(app: &mut FakeApp, words: &str) -> bool {
    app.window.painted_texts().iter().any(|(painted, _)| painted.contains(words))
}

fn has(app: &mut FakeApp, id: &'static str) -> bool {
    app.window.visual.debug_bounds(id).is_some()
}

fn press(app: &mut FakeApp, id: &'static str) {
    app.window.click(id);
    app.settle().unwrap();
}

/// Clicks `id` and holds the window to `draws` draws, which `reason` explains.
fn press_within(
    app: &mut FakeApp,
    id: &'static str,
    interaction: &'static str,
    draws: usize,
    reason: &'static str,
) {
    let budget = WorkBudget::discrete(interaction).allow_draws(draws, reason);
    app.interaction(budget, |window| window.click(id));
}

/// Types `code` on Enter code and continues.
async fn enter(host: FakeBridgeHost, code: &str) -> FakeApp {
    let mut app = welcome(host).await;
    press(&mut app, "welcome-enter-code");
    app.window.type_text(code);
    app.settle().unwrap();
    press(&mut app, "welcome-code-continue");
    app
}

fn waits(app: &mut FakeApp, unanswered: bool) {
    let status = BridgeBootstrapStatus::WaitingForApproval { confirmation: CONFIRMATION.into() };
    let state = BridgeBootstrapState { status, cancellable: false, unanswered };
    app.host.bootstrap.state(state);
    app.settle().unwrap();
}

#[gpui::test]
async fn the_number_stays_while_the_computer_does_not_answer(_cx: &mut TestAppContext) {
    let host = new_computer();
    host.line.hold("join_with_invite");
    host.bootstrap.answer(Err(computer_not_reached()));
    let mut app = enter(host, INVITE_CODE).await;
    app.window.type_text("Ines");
    app.settle().unwrap();
    press(&mut app, "welcome-join-confirm");
    waits(&mut app, false);
    assert!(shows(&mut app, CONFIRMATION));
    assert!(!shows(&mut app, NOT_REACHED));

    waits(&mut app, true);
    assert!(shows(&mut app, CONFIRMATION));
    assert!(shows(&mut app, NOT_REACHED));
    assert!(shows(&mut app, KEEPS_TRYING));

    waits(&mut app, false);
    assert!(shows(&mut app, CONFIRMATION));
    assert!(!shows(&mut app, NOT_REACHED));
    app.host.line.release("join_with_invite");
    app.settle().unwrap();
    assert!(!shows(&mut app, CONFIRMATION));
    assert!(shows(&mut app, NOT_REACHED));
    assert!(has(&mut app, "welcome-code-try-again"));
    app.finish();
}

#[gpui::test]
async fn try_again_runs_the_restore_again(_cx: &mut TestAppContext) {
    let host = new_computer();
    host.bootstrap.answer(Err(computer_not_reached()));
    host.bootstrap.answer(Err(computer_not_reached()));
    let mut app = enter(host, RESTORE_CODE).await;
    assert!(shows(&mut app, NOT_REACHED));
    assert!(!shows(&mut app, KEEPS_TRYING));
    assert!(!has(&mut app, "welcome-code-continue"));
    assert_eq!(app.host.line.call_count("restore_from_code"), 1);

    press_within(&mut app, "welcome-code-try-again", "try_the_restore_again", 5, TRIED);
    assert_eq!(app.host.line.call_count("restore_from_code"), 2);
    assert!(shows(&mut app, NOT_REACHED));

    // Another code starts over.
    app.window.type_text("A");
    app.settle().unwrap();
    assert!(!shows(&mut app, NOT_REACHED));
    assert!(has(&mut app, "welcome-code-continue"));
    app.finish();
}

#[gpui::test]
async fn try_again_joins_under_the_name_already_typed(_cx: &mut TestAppContext) {
    let host = new_computer();
    host.bootstrap.answer(Err(computer_not_reached()));
    host.bootstrap.answer(Err(computer_not_reached()));
    let mut app = enter(host, INVITE_CODE).await;
    app.window.type_text("Ines");
    app.settle().unwrap();
    press_within(&mut app, "welcome-join-confirm", "join_with_the_name", 5, TRIED);
    assert!(shows(&mut app, NOT_REACHED));

    press_within(&mut app, "welcome-code-try-again", "try_the_join_again", 5, TRIED);
    let joins = app.host.line.arguments("join_with_invite");
    assert_eq!(joins.len(), 2);
    assert_eq!(joins[0], joins[1]);
    assert!(joins[0].contains("Ines"), "{joins:?}");
    app.finish();
}

/// Ask from the first library's menu to end it, by the line `title`.
fn ask_to_end(app: &mut FakeApp, title: &str) {
    press(app, "library-more-home-music");
    choose_line(&mut app.window, title);
    app.settle().unwrap();
}

/// Deletes the first library of `host`, which this computer keeps, with core's `call`.
async fn deleting_the_kept_library(host: FakeBridgeHost, call: &str) {
    let mut app = welcome(host).await;
    ask_to_end(&mut app, "Delete…");
    app.window.activate_accessibility();
    app.settle().unwrap();
    let message = app.window.alert_message().expect("the question shows");
    assert!(message.starts_with("Sync will end for your other devices"), "{message}");
    assert!(app.host.line.arguments(call).is_empty());

    let closes = "the press, the release, the alert as it closes, and the list without the library";
    press_within(&mut app, "alert-answer-0", "delete_the_kept_library", 5, closes);
    assert_eq!(app.host.line.arguments(call), ["home-music"]);
    assert!(!has(&mut app, "library-more-home-music"));
    app.finish();
}

mod deleting_the_kept_library_says_that_sync_ends {
    use super::*;

    #[gpui::test]
    async fn for_a_library_that_opens(_cx: &mut TestAppContext) {
        deleting_the_kept_library(libraries_with_one_kept_here(), "remove_closed_library").await;
    }

    #[gpui::test]
    async fn for_a_damaged_library(_cx: &mut TestAppContext) {
        let host = libraries_with_a_damaged_one_kept_here();
        deleting_the_kept_library(host, "remove_unopenable_library").await;
    }
}

async fn removing_while_the_computer_is_away(holds_unsent: bool) {
    let host = libraries_with_one_kept_on_another_computer();
    let before = BridgeBeforeRemoval { holds_unsent, computer_away: Some(COMPUTER.into()) };
    host.removals.answer_before(Ok(before));
    let mut app = welcome(host).await;
    ask_to_end(&mut app, "Remove…");
    app.window.activate_accessibility();
    app.settle().unwrap();
    let message = app.window.alert_message().expect("the question shows");
    assert!(message.contains("Ana’s Mac does not answer."), "{message}");
    assert_eq!(message.contains("Unsent changes will be lost."), holds_unsent, "{message}");
    app.finish();
}

#[gpui::test]
async fn remove_says_that_the_computer_does_not_answer(_cx: &mut TestAppContext) {
    removing_while_the_computer_is_away(false).await;
}

#[gpui::test]
async fn remove_says_what_would_be_lost_beside_it(_cx: &mut TestAppContext) {
    removing_while_the_computer_is_away(true).await;
}
