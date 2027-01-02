//! What the window shows for each thing core finds as the app starts (spec §9.1).

use std::sync::Arc;

use bae_gpui_bae_kit::{
    bridge_reset_words, BridgeCloudProvider, BridgeError, BridgeErrorCategory, BridgeLibraryState,
    BridgeOpenError, BridgeStoredAt, BridgeUnfinishedRemoval,
};
use bae_gpui_bae_kit_services::BootstrapOutcome;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use gpui::TestAppContext;

use crate::FakeApp;

// No test here has a work budget: the app starts with no input.

fn diagnostic(category: BridgeErrorCategory, detail: &str) -> BridgeError {
    BridgeError::diagnostic(category, detail)
}

fn refused() -> BridgeError {
    diagnostic(BridgeErrorCategory::Network, "The storage did not answer")
}

/// A computer with one library, whose listing says `state`.
fn listed(state: BridgeLibraryState) -> FakeBridgeHost {
    let mut library = FakeLibrary::new("library-1");
    library.library.state = state;
    FakeBridgeHost::with_library(library)
}

/// A computer with one library, whose open fails with `error`.
fn failing(error: BridgeOpenError) -> FakeBridgeHost {
    let mut library = FakeLibrary::new("library-1");
    library.open = Err(error);
    FakeBridgeHost::with_library(library)
}

fn stopped_reset() -> FakeBridgeHost {
    let from = BridgeStoredAt::Cloud;
    let line = bridge_reset_words(from.clone()).unfinished;
    listed(BridgeLibraryState::ResetUnfinished { from, line })
}

fn stopped_restore() -> FakeBridgeHost {
    listed(BridgeLibraryState::RestoreUnfinished {
        line_key: "core.error.replacement_unfinished.restore".into(),
    })
}

/// `host`, whose finishing of a reset or a restore ends with `error`.
fn finishing_with(host: FakeBridgeHost, error: BridgeError) -> FakeBridgeHost {
    host.bootstrap.answer(Err(error));
    host
}

/// `host`, whose finishing of a reset or a restore makes the library.
fn finishing(host: FakeBridgeHost) -> FakeBridgeHost {
    let library = Arc::new(host.prepared(Arc::new(FakeLibrary::new("library-1"))));
    host.bootstrap.answer(Ok(BootstrapOutcome::Prepared { library, warning: None }));
    host
}

/// `host`, on which a removal stopped partway.
fn with_removal(mut host: FakeBridgeHost, files_remain: bool) -> FakeBridgeHost {
    host.unfinished = Ok(Some(BridgeUnfinishedRemoval {
        error: refused(),
        files_remain,
        can_retry: files_remain,
    }));
    host
}

async fn started(host: FakeBridgeHost) -> FakeApp {
    let app = FakeApp::open(host).await;
    app.settle().unwrap();
    app
}

async fn opens(host: FakeBridgeHost) {
    let mut app = started(host).await;
    app.assert_library_shows();
    app.finish();
}

/// The app starts over `host` with no library open, and its window shows `words`.
async fn shows(host: FakeBridgeHost, words: &str) {
    let mut app = started(host).await;
    let texts = app.window.painted_texts().into_iter();
    let painted: Vec<_> = texts.map(|(text, _)| text.replace('\u{a0}', " ")).collect();
    assert!(painted.iter().any(|text| text == words), "{words:?} is not in {painted:?}");
    assert!(app.window.visual.debug_bounds("avatar-button").is_none(), "no library opens");
    app.finish();
}

mod shows_what_core_found {
    use super::*;

    #[gpui::test]
    async fn a_library_that_opens(_cx: &mut TestAppContext) {
        opens(FakeBridgeHost::device_with_a_library()).await;
    }

    #[gpui::test]
    async fn a_reset_to_finish_opens_the_library(_cx: &mut TestAppContext) {
        opens(finishing(stopped_reset())).await;
    }

    #[gpui::test]
    async fn a_restore_to_finish_opens_the_library(_cx: &mut TestAppContext) {
        opens(finishing(stopped_restore())).await;
    }

    #[gpui::test]
    async fn no_library(_cx: &mut TestAppContext) {
        shows(FakeBridgeHost::empty_device(), "Create new library…").await;
    }

    #[gpui::test]
    async fn libraries_that_cannot_be_read(_cx: &mut TestAppContext) {
        let mut host = FakeBridgeHost::device_with_a_library();
        host.discovery = Err(refused());
        shows(host, "Retry").await;
    }

    #[gpui::test]
    async fn a_library_that_cannot_be_read(_cx: &mut TestAppContext) {
        shows(listed(BridgeLibraryState::Unreadable { error: refused() }), "Your libraries").await;
    }

    #[gpui::test]
    async fn a_removal_with_files_left_opens_no_library(_cx: &mut TestAppContext) {
        let host = with_removal(FakeBridgeHost::device_with_a_library(), true);
        shows(host, "Could not remove the library").await;
    }

    #[gpui::test]
    async fn a_removal_that_stopped_first_with_no_library(_cx: &mut TestAppContext) {
        let host = with_removal(FakeBridgeHost::empty_device(), false);
        shows(host, "Could not remove the library").await;
    }

    #[gpui::test]
    async fn a_locked_keychain(_cx: &mut TestAppContext) {
        let error = diagnostic(BridgeErrorCategory::KeyringLocked, "locked");
        shows(failing(BridgeOpenError::KeychainLocked { error }), "Library locked").await;
    }

    #[gpui::test]
    async fn a_reset_whose_sign_in_was_refused(_cx: &mut TestAppContext) {
        let provider = BridgeCloudProvider::Dropbox;
        let signed_out = diagnostic(BridgeErrorCategory::SignedOut { provider }, "refused");
        shows(finishing_with(stopped_reset(), signed_out), "Sign in again…").await;
    }

    #[gpui::test]
    async fn a_reset_whose_finishing_failed(_cx: &mut TestAppContext) {
        shows(finishing_with(stopped_reset(), refused()), "Finish reset from cloud?").await;
    }

    #[gpui::test]
    async fn a_restore_whose_finishing_failed(_cx: &mut TestAppContext) {
        shows(finishing_with(stopped_restore(), refused()), "Finish restoring this library").await;
    }

    #[gpui::test]
    async fn a_restore_whose_finishing_was_cancelled(_cx: &mut TestAppContext) {
        let host = finishing_with(stopped_restore(), BridgeError::Cancelled);
        shows(host, "Finish restoring this library").await;
    }

    #[gpui::test]
    async fn a_damaged_copy(_cx: &mut TestAppContext) {
        let error = diagnostic(BridgeErrorCategory::DatabaseDamaged, "damaged");
        let offered =
            BridgeOpenError::ResetOffered { from: BridgeStoredAt::Cloud, error: Box::new(error) };
        shows(failing(offered), "Reset from cloud…").await;
    }

    #[gpui::test]
    async fn an_open_that_failed(_cx: &mut TestAppContext) {
        shows(failing(BridgeOpenError::Failed { error: refused() }), "Could not open").await;
    }
}

#[gpui::test]
async fn tells_of_the_stopped_removal_over_the_library(_cx: &mut TestAppContext) {
    let mut app = started(with_removal(FakeBridgeHost::device_with_a_library(), false)).await;
    app.assert_library_shows();
    assert_eq!(app.shown_error_detail().as_deref(), Some("The storage did not answer"));
    app.finish();
}

/// The app starts over `host`, and the person opens library-2 while core's `call` still runs.
/// `then` checks the app before that call answers.
async fn replaced(mut host: FakeBridgeHost, call: &str, then: impl FnOnce(&FakeApp)) -> FakeApp {
    host.libraries.push(Arc::new(FakeLibrary::new("library-2")));
    host.line.hold(call);
    let mut app = FakeApp::open(host).await;
    app.hand_on_answers();
    assert_eq!(app.host.line.call_count(call), 1);
    app.switch_library("library-2");
    then(&app);
    app.host.line.release(call);
    app.settle().unwrap();
    app.assert_library_shows();
    app
}

#[gpui::test]
async fn tells_of_the_stopped_removal_when_another_library_opens(_cx: &mut TestAppContext) {
    let host = with_removal(FakeBridgeHost::device_with_a_library(), false);
    let app = replaced(host, "open_library", |_| {}).await;
    assert_eq!(app.shown_error_detail().as_deref(), Some("The storage did not answer"));
    app.finish();
}

#[gpui::test]
async fn opening_another_library_cancels_the_restore_that_runs(_cx: &mut TestAppContext) {
    let app = replaced(finishing(stopped_restore()), "finish_restore", |app| {
        assert!(app.host.bootstrap.finishing_was_cancelled());
    })
    .await;
    app.finish();
}
