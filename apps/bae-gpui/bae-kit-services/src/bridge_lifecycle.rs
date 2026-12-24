use super::*;
use bae_bridge::{
    configure_diagnostics, BridgeAppDir, BridgeBugReporter, BridgeDiagnosticsConfig,
    BridgeLibrarySetup,
};
use bae_gpui_bae_kit::{BridgeMembersView, MembersViewSubscription};
use bae_gpui_bae_kit_store::{PulledSubscription, ScreenSubscription, UnansweredCount};
use gpui::{block_on, AppContext, TestAppContext};
use std::convert::Infallible;
use std::future::{poll_fn, Future};
use std::sync::{mpsc, Mutex};
use std::task::Poll;
use std::time::Duration;

/// How long one wait of the test lasts before the test fails. It is shorter
/// than the 15 seconds after which GPUI's executor fails a parked test without
/// saying what the test waited for.
const WAIT_LIMIT: Duration = Duration::from_secs(10);

/// Runs the dispatcher's tasks, the screen reads' pulls among them, until
/// `future` ends, and fails the test naming `step` when it has not ended within
/// [`WAIT_LIMIT`].
#[track_caller]
fn wait_for<F: Future>(cx: &TestAppContext, step: &str, future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    // The dispatcher's clock stands still while a test parks, so a thread keeps
    // the deadline: it drops `expiry` when the wait ends or the limit passes.
    let output = std::thread::scope(|scope| {
        let (waiting, ended) = mpsc::channel::<Infallible>();
        let (expiry, expired) = async_channel::bounded::<Infallible>(1);
        scope.spawn(move || {
            let _expiry = expiry;
            ended.recv_timeout(WAIT_LIMIT)
        });
        let mut expired = std::pin::pin!(expired.recv());
        let output = cx.foreground_executor().block_test(poll_fn(|context| {
            if let Poll::Ready(output) = future.as_mut().poll(context) {
                return Poll::Ready(Some(output));
            }
            expired.as_mut().poll(context).map(|_| None)
        }));
        drop(waiting);
        output
    });
    let Some(output) = output else { panic!("{step} did not come within {WAIT_LIMIT:?}") };
    output
}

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
    let handle = wait_for(
        cx,
        "the library's opening",
        host.clone().open_library(id.clone(), false, opening, &cx.executor()),
    )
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
    let members = settings.subscribe_members_view();
    let observer = cx.clone();
    let first = session.next_notification(Duration::ZERO, &observer);
    follow_members(&session, members.clone(), &unanswered, cx);
    assert_eq!(unanswered.value(), 1);
    wait_for(cx, "the members read's first answer", first);
    assert_eq!(unanswered.value(), 0);
    session.read_with(cx, |session, _| assert_eq!(session.names, ["First"]));

    let changed = session.next_notification(Duration::ZERO, &observer);
    // The save returns once the members read has pulled its rows, so the
    // read's pull has to run while the test waits.
    wait_for(cx, "the rename's save", settings.clone().rename_profile("Second".into())).unwrap();
    wait_for(cx, "the members read's answer after the rename", changed);
    session.read_with(cx, |session, _| assert_eq!(session.names, ["First", "Second"]));
    assert_eq!(unanswered.value(), 0);

    let end = session.update(cx, |session, _| session.read.stop());
    wait_for(cx, "the members read's cancellation", end.wait());
    assert_eq!(block_on(members.next()), Err(BridgeError::Cancelled));

    let pending = settings.subscribe_members_view();
    block_on(PulledSubscription::next(pending.clone())).unwrap();
    block_on(cancel_pending(pending));

    let abandoned = settings.subscribe_members_view();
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
    wait_for(cx, "the unanswered read's cancellation", end.wait());
    assert_eq!(block_on(abandoned.next()), Err(BridgeError::Cancelled));

    let active = settings.subscribe_members_view();
    let first = session.next_notification(Duration::ZERO, &observer);
    follow_members(&session, active.clone(), &unanswered, cx);
    wait_for(cx, "the last members read's first answer", first);
    drop(session);
    cx.update(|_| {});
    let next = wait_for(cx, "the dropped entity's read to be cancelled", active.next());
    assert_eq!(next, Err(BridgeError::Cancelled));

    let closing = host.clone().closing();
    let steps = LibraryClosing::feed_closing_steps(closing.as_ref());
    LibrarySessionHandle::close_library(handle.as_ref(), Some(closing)).unwrap();
    FastStream::cancel(steps.as_ref());
    assert_eq!(block_on(FastStream::next(steps)), Err(BridgeError::Cancelled));
    let reports = bugs.0.lock().unwrap();
    assert!(reports.is_empty(), "{reports:?}");
}
