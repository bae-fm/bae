use super::*;
use bae_bridge::{
    configure_diagnostics, BridgeAppDir, BridgeBugReporter, BridgeDiagnosticsConfig,
    BridgeLibrarySetup,
};
use bae_gpui_bae_kit::{BridgeMembersView, MembersViewSubscription};
use bae_gpui_bae_kit_store::{ScreenSubscription, UnansweredCount};
use gpui::{block_on, AppContext, TestAppContext};
use std::future::poll_fn;
use std::sync::Mutex;
use std::task::Poll;
use std::time::Duration;

#[derive(Clone, Default)]
struct TestReporter(Arc<Mutex<Vec<String>>>);

impl BridgeBugReporter for TestReporter {
    fn report(&self, operation: String, detail: String) {
        self.0.lock().unwrap().push(format!("{operation} failed with {detail}"));
    }
}

#[derive(Default)]
struct Session {
    read: ScreenSubscription,
    names: Vec<String>,
}

fn follow_members(
    session: &gpui::Entity<Session>,
    source: Arc<MembersViewSubscription>,
    unanswered: &UnansweredCount,
    cx: &mut TestAppContext,
) {
    session.update(cx, |session, cx| {
        session.read.start(
            source,
            unanswered,
            cx,
            |session, answer| {
                session.names.push(answer.unwrap().own.unwrap().profile.unwrap().name);
            },
            |error| panic!("cancelling members failed: {error}"),
        );
    });
}

async fn cancel_pending<S: PulledSubscription<Value = BridgeMembersView>>(source: Arc<S>) {
    let mut pull = std::pin::pin!(source.clone().next());
    poll_fn(|cx| {
        assert!(pull.as_mut().poll(cx).is_pending());
        Poll::Ready(())
    })
    .await;
    source.cancel().await.unwrap();
    assert_eq!(pull.await, Err(BridgeError::Cancelled));
}

#[gpui::test]
fn bridge_lifecycle(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let bugs = TestReporter::default();
    let host = BridgeHost::with_test_keyring(
        configure_diagnostics(BridgeDiagnosticsConfig::Disabled, Box::new(bugs.clone())),
        BridgeAppDir::temporary().unwrap(),
    )
    .unwrap();
    assert!(!block_on(LibraryHost::list_libraries(host.clone())).unwrap().has_libraries);
    assert!(block_on(LibraryHost::unfinished_removal(host.clone())).unwrap().is_none());

    let prepared = block_on(host.clone().create_library(
        Some("Reading Room".into()),
        "First".into(),
        "Desktop".into(),
        BridgeLibrarySetup::new(host.clone()),
    ))
    .unwrap();
    let id = prepared.library_id();
    let created = PreparedLibrary::open(prepared.as_ref(), false).unwrap();
    LibrarySessionHandle::close_library(created.as_ref(), None).unwrap();

    let listing = block_on(LibraryHost::list_libraries(host.clone())).unwrap();
    assert_eq!(listing.libraries[0].id, id);
    let opening = host.clone().opening();
    let steps = LibraryOpening::feed_open_steps(opening.as_ref());
    let handle = cx
        .foreground_executor()
        .block_test(host.clone().open_library(id.clone(), false, opening, &cx.executor()))
        .unwrap();
    FastStream::cancel(steps.as_ref());
    assert_eq!(block_on(FastStream::next(steps)), Err(BridgeError::Cancelled));

    let uploads_paused = block_on(handle.get_uploads_paused()).unwrap();
    let settings = LibrarySessionHandle::settings(handle.as_ref());
    let seed = block_on(LibrarySessionSeed::read(uploads_paused, settings.clone())).unwrap();
    assert!(!seed.uploads_paused);
    assert!(seed.recorded_storage.location.is_none());
    assert!(!seed.saving.save_presets.is_empty());
    assert_eq!(block_on(LibrarySettings::get_config(settings.clone())).unwrap().library_id, id);

    let session = cx.new(|_| Session::default());
    let unanswered = UnansweredCount::default();
    let members = LibrarySettings::subscribe_members_view(settings.as_ref());
    let observer = cx.clone();
    let first = session.next_notification(Duration::ZERO, &observer);
    follow_members(&session, members.clone(), &unanswered, cx);
    assert_eq!(unanswered.value(), 1);
    cx.foreground_executor().block_test(first);
    assert_eq!(unanswered.value(), 0);
    session.read_with(cx, |session, _| assert_eq!(session.names, ["First"]));

    let changed = session.next_notification(Duration::ZERO, &observer);
    block_on(settings.clone().rename_profile("Second".into())).unwrap();
    cx.foreground_executor().block_test(changed);
    session.read_with(cx, |session, _| assert_eq!(session.names, ["First", "Second"]));
    assert_eq!(unanswered.value(), 0);

    let end = session.update(cx, |session, _| session.read.stop());
    cx.foreground_executor().block_test(end.wait());
    assert_eq!(block_on(members.next()), Err(BridgeError::Cancelled));

    let pending = LibrarySettings::subscribe_members_view(settings.as_ref());
    block_on(PulledSubscription::next(pending.clone())).unwrap();
    block_on(cancel_pending(pending));

    let abandoned = LibrarySettings::subscribe_members_view(settings.as_ref());
    let end = session.update(cx, |session, cx| {
        session.read.start(
            abandoned.clone(),
            &unanswered,
            cx,
            |_, _| panic!("the stopped read delivered an answer"),
            |error| panic!("cancelling members failed: {error}"),
        );
        assert_eq!(unanswered.value(), 1);
        session.read.stop()
    });
    assert_eq!(unanswered.value(), 0);
    cx.foreground_executor().block_test(end.wait());
    assert_eq!(block_on(abandoned.next()), Err(BridgeError::Cancelled));

    let active = LibrarySettings::subscribe_members_view(settings.as_ref());
    let first = session.next_notification(Duration::ZERO, &observer);
    follow_members(&session, active.clone(), &unanswered, cx);
    cx.foreground_executor().block_test(first);
    drop(session);
    cx.update(|_| {});
    assert_eq!(cx.foreground_executor().block_test(active.next()), Err(BridgeError::Cancelled));

    let closing = host.clone().closing();
    let steps = LibraryClosing::feed_closing_steps(closing.as_ref());
    LibrarySessionHandle::close_library(handle.as_ref(), Some(closing)).unwrap();
    FastStream::cancel(steps.as_ref());
    assert_eq!(block_on(FastStream::next(steps)), Err(BridgeError::Cancelled));
    let reports = bugs.0.lock().unwrap();
    assert!(reports.is_empty(), "{reports:?}");
}
