//! A copy that core finds behind another installation of its device resets at once.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeCloudProvider, BridgeCopyReset, BridgeCopyResetNotice, BridgeCountLabel, BridgeError,
    BridgeErrorCategory, BridgeMessage, BridgeMessageArg, BridgeOpenError, BridgeStoredAt,
};
use bae_gpui_bae_kit_services::BootstrapOutcome;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use bae_gpui_services::load_error::LoadStep;
use bae_gpui_work_budgets as budgets;
use gpui::TestAppContext;

use crate::FakeApp;

const INTRO: &str = "Another installation of this device had newer changes, so bae reset this \
                     device’s copy from the cloud.";

/// bae over one library, whose reset makes the same library again.
async fn launched() -> FakeApp {
    launched_over(FakeLibrary::new("library-1")).await
}

/// [`launched`] over `library`.
async fn launched_over(library: FakeLibrary) -> FakeApp {
    let host = FakeBridgeHost::with_library(library);
    let library = Arc::new(host.prepared(Arc::new(FakeLibrary::new("library-1"))));
    host.bootstrap.answer(Ok(BootstrapOutcome::Prepared { library, warning: None }));
    let app = FakeApp::open(host).await;
    app.settle().expect("the library opens");
    app
}

fn decide(app: &FakeApp, decision: Result<BridgeCopyReset, BridgeError>) {
    app.host.opened_settings().sync().decide_copy_reset(decision);
}

/// Core's decision for a copy of a library in the cloud that had sent neither two edits nor one
/// file.
fn behind_with_unsent_work() -> BridgeCopyReset {
    let intro = BridgeMessage::plain("core.sync.copy_reset.notice");
    behind_with_unsent_work_from(BridgeStoredAt::Cloud, intro)
}

/// [`behind_with_unsent_work`] for a library stored at `from`, whose notice starts with `intro`.
fn behind_with_unsent_work_from(from: BridgeStoredAt, intro: BridgeMessage) -> BridgeCopyReset {
    let count = |key: &str, count| BridgeCountLabel { key: key.into(), count };
    BridgeCopyReset {
        from,
        notice: Some(BridgeCopyResetNotice {
            intro,
            counts: vec![
                count("core.sync.copy_reset.edits", 2),
                count("core.sync.copy_reset.files", 1),
            ],
        }),
    }
}

/// What the app asks of core about the open library and its reset.
fn session_calls(app: &FakeApp) -> Vec<String> {
    let calls = app.host.line.calls().into_iter().map(|call| call.name);
    calls.filter(|name| matches!(name.as_str(), "close_library" | "confirm_reset")).collect()
}

fn says(app: &mut FakeApp, sentence: &str) -> bool {
    app.window.painted_words().join(" ").contains(sentence)
}

#[gpui::test]
async fn a_behind_copy_resets_without_asking_and_says_what_it_did_not_keep(
    _cx: &mut TestAppContext,
) {
    let mut app = launched().await;

    app.counted(budgets::reset_behind_copy(), |app| decide(app, Ok(behind_with_unsent_work())));

    assert_eq!(session_calls(&app), ["close_library", "confirm_reset"]);
    app.assert_library_shows();
    assert!(says(&mut app, INTRO));
    assert!(says(&mut app, "bae did not keep 2 edits that had not synced."));
    assert!(says(&mut app, "bae did not keep 1 file that had not uploaded."));
    app.finish();
}

/// Reset a behind copy of a library stored at `from`, whose notice starts with `intro`: it names
/// `place`.
async fn notice_names(from: BridgeStoredAt, intro: BridgeMessage, place: &str) {
    let mut app = launched().await;
    let decision = behind_with_unsent_work_from(from, intro);

    app.counted(budgets::reset_behind_copy(), |app| decide(app, Ok(decision)));

    assert!(says(&mut app, &format!("so bae reset this device’s copy from {place}.")));
    app.finish();
}

mod the_notice_names_where_a_kept_library_is_kept {
    use super::*;

    #[gpui::test]
    async fn on_another_computer(_cx: &mut TestAppContext) {
        let intro = BridgeMessage {
            key: "core.sync.copy_reset.notice_from_computer".into(),
            args: vec![BridgeMessageArg::new("computer", "Ana’s Mac".into())],
        };
        let from = BridgeStoredAt::Computer { name: "Ana’s Mac".into() };
        notice_names(from, intro, "Ana’s Mac").await;
    }

    #[gpui::test]
    async fn on_this_computer(_cx: &mut TestAppContext) {
        let intro = BridgeMessage::plain("core.sync.copy_reset.notice_from_shared_copy");
        notice_names(BridgeStoredAt::ThisComputer, intro, "the shared copy").await;
    }
}

#[gpui::test]
async fn the_retry_of_a_failed_reset_says_what_it_did_not_keep(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::device_with_a_library();
    host.bootstrap.answer(Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "offline")));
    let library = Arc::new(host.prepared(Arc::new(FakeLibrary::new("library-1"))));
    host.bootstrap.answer(Ok(BootstrapOutcome::Prepared { library, warning: None }));
    let mut app = FakeApp::open(host).await;
    app.settle().expect("the library opens");

    app.counted(budgets::failed_reset_behind_copy(), |app| {
        decide(app, Ok(behind_with_unsent_work()))
    });
    assert!(!says(&mut app, INTRO), "a failed reset has reset nothing");

    app.counted(budgets::reset_behind_copy(), |app| app.window.click("reset-retry"));

    app.assert_library_shows();
    assert!(says(&mut app, INTRO));
    app.finish();
}

/// The Mac shows the failed reset on its welcome screen, and this app on the reset screen.
#[gpui::test]
async fn signing_in_again_on_the_welcome_resets(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::device_with_a_library();
    let provider = BridgeCloudProvider::Dropbox;
    host.bootstrap.answer(Err(BridgeError::diagnostic(
        BridgeErrorCategory::SignedOut { provider },
        "Dropbox refused the saved sign-in",
    )));
    let library = Arc::new(host.prepared(Arc::new(FakeLibrary::new("library-1"))));
    host.bootstrap.answer(Ok(BootstrapOutcome::Prepared { library, warning: None }));
    let mut app = FakeApp::open(host).await;
    app.settle().expect("the library opens");

    app.counted(budgets::failed_reset_behind_copy(), |app| {
        decide(app, Ok(BridgeCopyReset { from: BridgeStoredAt::Cloud, notice: None }))
    });
    assert!(says(&mut app, "Could not reset from cloud"));
    assert!(says(&mut app, "Signed out of Dropbox"));
    assert!(app.window.visual.debug_bounds("reset-retry").is_none());

    app.counted(budgets::reset_behind_copy(), |app| app.window.click("reset-sign-in"));

    let signed_in = app.host.line.arguments("confirm_reset_signed_in");
    assert_eq!(signed_in.len(), 1, "{signed_in:?}");
    assert!(signed_in[0].starts_with("library-1"), "{signed_in:?}");
    assert_eq!(session_calls(&app), ["close_library", "confirm_reset"]);
    app.assert_library_shows();
    assert!(says(&mut app, "No albums"));
    app.finish();
}

#[gpui::test]
async fn a_behind_copy_with_nothing_unsent_resets_and_says_nothing(_cx: &mut TestAppContext) {
    let mut app = launched().await;

    app.counted(budgets::reset_behind_copy(), |app| {
        decide(app, Ok(BridgeCopyReset { from: BridgeStoredAt::Cloud, notice: None }))
    });

    assert_eq!(session_calls(&app), ["close_library", "confirm_reset"]);
    app.assert_library_shows();
    assert!(app.window.visual.debug_bounds("alert-answer-0").is_none());
    app.finish();
}

#[gpui::test]
async fn a_library_that_closes_first_resets_nothing(_cx: &mut TestAppContext) {
    let mut app = launched().await;
    let sync = app.host.opened_settings().sync();
    app.counted(budgets::close_library(), |app| app.window.shortcut("ctrl-shift-w"));

    app.counted(budgets::copy_reset_after_close(), |_| {
        sync.decide_copy_reset(Ok(behind_with_unsent_work()))
    });

    assert_eq!(session_calls(&app), ["close_library"]);
    assert!(app.window.visual.debug_bounds("alert-answer-0").is_none());
    app.finish();
}

#[gpui::test]
async fn a_cancelled_wait_shows_nothing(_cx: &mut TestAppContext) {
    let mut app = launched().await;

    app.counted(budgets::copy_reset_after_close(), |app| decide(app, Err(BridgeError::Cancelled)));

    assert!(session_calls(&app).is_empty());
    app.assert_library_shows();
    assert!(app.window.visual.debug_bounds("alert-answer-0").is_none());
    app.finish();
}

#[gpui::test]
async fn a_quit_goes_on_when_core_decides_a_reset(_cx: &mut TestAppContext) {
    let mut app = launched().await;

    app.counted(budgets::quit(), |app| {
        app.host.line.hold("save_playback");
        app.window.shortcut("ctrl-q");
        decide(app, Ok(behind_with_unsent_work()));
        app.cx.run_until_parked();
        app.host.line.release("save_playback");
    });

    assert!(app.cx.windows().is_empty());
    assert_eq!(session_calls(&app), ["close_library"]);
    app.finish();
}

#[gpui::test]
async fn a_behind_copy_resets_when_the_quits_save_fails(_cx: &mut TestAppContext) {
    let mut library = FakeLibrary::new("library-1");
    library.save_playback =
        Err(BridgeError::diagnostic(BridgeErrorCategory::Config, "The fixture could not save"));
    let mut app = launched_over(library).await;

    app.counted(budgets::reset_behind_copy_after_failed_quit(), |app| {
        app.host.line.hold("save_playback");
        app.window.shortcut("ctrl-q");
        decide(app, Ok(behind_with_unsent_work()));
        app.cx.run_until_parked();
        app.host.line.release("save_playback");
    });

    assert_eq!(app.cx.windows().len(), 1, "the failed save cancelled the quit");
    assert_eq!(session_calls(&app), ["close_library", "confirm_reset"]);
    app.assert_library_shows();
    app.finish();
}

/// bae over library-1, which it has open, with library-2 beside it.
async fn launched_beside(second: FakeLibrary) -> FakeApp {
    let mut host = FakeBridgeHost::device_with_a_library();
    host.libraries.push(Arc::new(second));
    let library = Arc::new(host.prepared(Arc::new(FakeLibrary::new("library-1"))));
    host.bootstrap.answer(Ok(BootstrapOutcome::Prepared { library, warning: None }));
    let app = FakeApp::open(host).await;
    app.settle().expect("the library opens");
    app
}

/// Quits, has core decide while playback saves, and picks the library `id` in *Open Library*
/// before the save ends.
fn pick_during_a_quit(app: &mut FakeApp, id: &str) {
    app.host.line.hold("save_playback");
    app.window.shortcut("ctrl-q");
    decide(app, Ok(behind_with_unsent_work()));
    app.cx.run_until_parked();
    app.switch_library(id);
    app.cx.run_until_parked();
    app.host.line.release("save_playback");
}

#[gpui::test]
async fn a_behind_copy_resets_when_the_open_library_is_picked_over_a_quit(
    _cx: &mut TestAppContext,
) {
    let mut app = launched().await;

    app.counted(budgets::reset_behind_copy_after_cancelled_quit(), |app| {
        pick_during_a_quit(app, "library-1")
    });

    assert_eq!(app.cx.windows().len(), 1, "the request cancelled the quit");
    assert_eq!(session_calls(&app), ["close_library", "confirm_reset"]);
    app.assert_library_shows();
    assert!(says(&mut app, INTRO));
    app.finish();
}

#[gpui::test]
async fn a_behind_copy_resets_when_the_switch_that_cancels_a_quit_fails(_cx: &mut TestAppContext) {
    let mut second = FakeLibrary::new("library-2");
    second.open = Err(BridgeOpenError::Failed {
        error: BridgeError::diagnostic(BridgeErrorCategory::Config, "The fixture could not open"),
    });
    let mut app = launched_beside(second).await;

    app.counted(budgets::reset_behind_copy_after_failed_switch(), |app| {
        pick_during_a_quit(app, "library-2")
    });

    assert_eq!(app.cx.windows().len(), 1, "the request cancelled the quit");
    assert_eq!(session_calls(&app), ["close_library", "confirm_reset"]);
    app.assert_library_shows();
    assert!(says(&mut app, INTRO));
    app.cx.update(|cx| {
        app.root
            .update(cx, |root, _, cx| {
                let failure = root.load_error(cx).expect("Activity says why the switch failed");
                assert_eq!(failure.step, LoadStep::Open { library_id: "library-2".into() });
            })
            .unwrap();
    });
    app.finish();
}

#[gpui::test]
async fn a_switch_that_replaces_the_behind_library_resets_nothing(_cx: &mut TestAppContext) {
    let mut app = launched_beside(FakeLibrary::new("library-2")).await;

    app.counted(budgets::switch_over_a_quit_from_a_behind_copy(), |app| {
        pick_during_a_quit(app, "library-2")
    });

    assert_eq!(app.cx.windows().len(), 1, "the request cancelled the quit");
    assert_eq!(session_calls(&app), ["close_library"]);
    app.assert_library_shows();
    assert!(!says(&mut app, INTRO));
    app.finish();
}

#[gpui::test]
async fn new_library_after_a_failed_reset_offers_no_retry_of_it(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::device_with_a_library();
    host.bootstrap.answer(Err(BridgeError::diagnostic(BridgeErrorCategory::Network, "offline")));
    let mut app = FakeApp::open(host).await;
    app.settle().expect("the library opens");
    app.counted(budgets::failed_reset_behind_copy(), |app| {
        decide(app, Ok(behind_with_unsent_work()))
    });

    app.counted(budgets::add_library_from_welcome(), |app| app.window.shortcut("ctrl-shift-n"));

    assert!(app.window.visual.debug_bounds("open-library-library-1").is_some());
    assert!(app.window.visual.debug_bounds("retry-library").is_none());
    app.finish();
}
