use super::*;
use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::*;
use bae_gpui_bae_kit_store::{FastStream, PulledSubscription, ScreenSubscription, UnansweredCount};
use gpui::{AppContext, TestAppContext};
use std::future::Future;
use std::sync::Arc;
use std::task::{Context, Poll, Waker};

pub(super) fn poll<F: Future + Unpin>(future: &mut F) -> Poll<F::Output> {
    std::pin::Pin::new(future).poll(&mut Context::from_waker(Waker::noop()))
}

pub(super) fn answer<F: Future>(line: &OwedAnswers, future: F) -> F::Output {
    let mut future = Box::pin(future);
    assert!(poll(&mut future).is_pending());
    assert!(line.hand_on_next());
    assert_eq!(line.snapshot().in_flight, 1);
    match poll(&mut future) {
        Poll::Ready(result) => result,
        Poll::Pending => panic!("The fake did not deliver the answer"),
    }
}

/// What an open of the library `id` of `host` answers.
fn opened(host: &Arc<FakeBridgeHost>, id: &str) -> OpenAnswer<FakeAppHandle> {
    let loading = host.clone().loading();
    let cancellation = BridgeCancellation::new();
    answer(&host.line, host.clone().open_library(id.into(), false, loading, cancellation))
}

pub(super) fn open(host: &Arc<FakeBridgeHost>, id: &str) -> Arc<FakeAppHandle> {
    opened(host, id).ok().expect("the fixture opens the library").library
}

/// A command that the line holds until its release, answers once when handed on, and cancels
/// when the line closes.
pub(super) fn command<T, F: Future<Output = Result<T, BridgeError>>>(
    line: &OwedAnswers,
    name: &str,
    make: impl Fn() -> F,
    check: impl FnOnce(T),
) {
    line.hold(name);
    let mut call = Box::pin(make());
    assert!(poll(&mut call).is_pending(), "{name}");
    assert!(!line.hand_on_next(), "{name}");
    assert!(matches!(line.snapshot().pending_calls.as_slice(), [call] if call.name == name));
    line.release(name);
    assert!(line.hand_on_next(), "{name}");
    let Poll::Ready(Ok(value)) = poll(&mut call) else { panic!("The fake did not answer {name}") };
    check(value);

    let mut late = Box::pin(make());
    assert!(poll(&mut late).is_pending(), "{name}");
    assert!(line.hand_on_next(), "{name}");
    line.close();
    assert!(matches!(poll(&mut late), Poll::Ready(Err(BridgeError::Cancelled))), "{name}");
    assert!(line.check_for_failure().is_ok());
}

/// A write that changes what `read` shows: its answer follows the changed read, and a close
/// cancels both.
pub(super) fn change<T, R, S, F>(
    line: &OwedAnswers,
    name: &str,
    read: Arc<S>,
    make: impl Fn() -> F,
    check: impl FnOnce(T, R),
) where
    S: PulledSubscription<Value = T>,
    F: Future<Output = Result<R, BridgeError>>,
{
    drop(answer(line, read.clone().next()).unwrap());
    let mut update = Box::pin(read.clone().next());
    assert!(poll(&mut update).is_pending());
    line.hold(name);
    let mut write = Box::pin(make());
    assert!(poll(&mut write).is_pending());
    assert!(!line.hand_on_next());
    assert!(poll(&mut update).is_pending());
    line.release(name);
    assert!(line.hand_on_next());
    assert!(poll(&mut write).is_pending(), "{name} answered ahead of the changed read");
    assert!(line.hand_on_next());
    let Poll::Ready(Ok(value)) = poll(&mut update) else {
        panic!("{name} did not publish its read")
    };
    let mut update = Box::pin(read.next());
    assert!(poll(&mut update).is_pending());
    assert!(line.hand_on_next());
    let Poll::Ready(Ok(reply)) = poll(&mut write) else { panic!("{name} did not answer") };
    check(value, reply);

    let mut late = Box::pin(make());
    assert!(poll(&mut late).is_pending());
    assert!(line.hand_on_next());
    line.close();
    assert!(matches!(poll(&mut late), Poll::Ready(Err(BridgeError::Cancelled))));
    assert!(matches!(poll(&mut update), Poll::Ready(Err(BridgeError::Cancelled))));
}

pub(super) fn host() -> Arc<FakeBridgeHost> {
    Arc::new(FakeBridgeHost::device_with_a_library())
}

#[test]
fn orders_reads_then_calls_and_keeps_held_answers_pending() {
    let line = OwedAnswers::default();
    let first = PullQueue::new(&line, "first");
    let second = PullQueue::new(&line, "second");
    let mut b = Box::pin(second.clone().next());
    let mut a = Box::pin(first.clone().next());
    let mut later = Box::pin(line.call("write", "b", || Ok(3)));
    let mut earlier = Box::pin(line.call("write", "a", || Ok(1)));
    let mut tied = Box::pin(line.call("write", "a", || Ok(2)));
    let mut picture = Box::pin(line.image("avatar", "user", || Ok(4)));
    let mut lookup = Box::pin(line.call("lookup", "z", || {
        assert_eq!(line.snapshot().in_flight, 1);
        assert!(!line.hand_on_next());
        Ok(0)
    }));
    line.hold("avatar");
    assert!(poll(&mut later).is_pending());
    assert!(poll(&mut earlier).is_pending());
    assert!(poll(&mut tied).is_pending());
    assert!(poll(&mut picture).is_pending());
    assert!(poll(&mut lookup).is_pending());
    assert!(poll(&mut b).is_pending());
    assert!(poll(&mut a).is_pending());
    second.owe(Ok(20));
    first.owe(Ok(10));
    let pending = line.snapshot();
    assert_eq!(pending.first_answers_awaited, 2);
    assert_eq!(pending.images_owed, 0);
    assert_eq!(pending.owed, 6);
    assert_eq!(pending.pending_calls.len(), 5);
    assert_eq!(pending.open_reads[0].subscription.name, "first");
    assert!(line.hand_on_next());
    assert!(poll(&mut b).is_pending());
    assert_eq!(poll(&mut a), Poll::Ready(Ok(10)));
    assert_eq!(line.snapshot().in_flight, 1);
    assert!(!line.hand_on_next());
    let mut next = Box::pin(first.clone().next());
    assert!(poll(&mut next).is_pending());
    assert!(line.hand_on_next());
    assert_eq!(poll(&mut b), Poll::Ready(Ok(20)));
    drop(second);
    assert_eq!(line.snapshot().in_flight, 0);
    assert!(line.hand_on_next());
    assert_eq!(poll(&mut lookup), Poll::Ready(Ok(0)));
    assert!(line.hand_on_next());
    assert_eq!(poll(&mut earlier), Poll::Ready(Ok(1)));
    assert!(line.hand_on_next());
    assert_eq!(poll(&mut tied), Poll::Ready(Ok(2)));
    assert!(line.hand_on_next());
    assert_eq!(poll(&mut later), Poll::Ready(Ok(3)));
    assert!(!line.hand_on_next());
    assert!(poll(&mut picture).is_pending());
    line.release("avatar");
    assert_eq!(line.snapshot().images_owed, 1);
    assert!(line.hand_on_next());
    assert_eq!(poll(&mut picture), Poll::Ready(Ok(4)));
    assert_eq!(
        &line.calls()[2..7],
        &[
            RecordedCall::new("write", "b"),
            RecordedCall::new("write", "a"),
            RecordedCall::new("write", "a"),
            RecordedCall::new("avatar", "user"),
            RecordedCall::new("lookup", "z"),
        ]
    );
    answer(&line, first.cancel()).unwrap();
    assert_eq!(poll(&mut next), Poll::Ready(Err(BridgeError::Cancelled)));
    assert_eq!(line.snapshot(), FakeSettling::default());
}

#[test]
fn closing_cancels_calls_and_reports_late_work() {
    let host = Arc::new(FakeBridgeHost::device_with_a_library());
    let line = &host.line;
    let handle = open(&host, "library-1");
    let mut waiting = Box::pin(handle.settings().get_config());
    assert!(poll(&mut waiting).is_pending());
    line.hold("get_config");
    handle.close_library(None).unwrap();
    assert!(matches!(poll(&mut waiting), Poll::Ready(Err(BridgeError::Cancelled))));
    let reopened = open(&host, "library-1");
    let source = reopened.settings().members.subscribe_members_view();
    let mut pull = Box::pin(source.next());
    let mut call = Box::pin(host.clone().list_libraries(None));
    assert!(poll(&mut pull).is_pending());
    assert!(poll(&mut call).is_pending());
    line.close();
    assert_eq!(poll(&mut pull), Poll::Ready(Err(BridgeError::Cancelled)));
    assert!(matches!(poll(&mut call), Poll::Ready(Err(BridgeError::Cancelled))));
    assert_eq!(line.snapshot(), FakeSettling::default());
    let mut late = Box::pin(line.call("write", "id", || Ok(())));
    assert_eq!(poll(&mut late), Poll::Ready(Err(BridgeError::Cancelled)));
    assert!(line.check_for_failure().unwrap_err().contains("write(id)"));
}

#[test]
fn late_settings_reports_the_accessor_and_cancels_the_read() {
    let host = Arc::new(FakeBridgeHost::device_with_a_library());
    let handle = open(&host, "library-1");
    handle.close_library(None).unwrap();
    let settings = handle.settings();
    assert!(host.line.check_for_failure().unwrap_err().contains("settings() after close"));
    let mut config = Box::pin(settings.get_config());
    assert!(matches!(poll(&mut config), Poll::Ready(Err(BridgeError::Cancelled))));
    assert_eq!(host.line.snapshot(), FakeSettling::default());
}

#[test]
fn late_progress_opening_reports_the_constructor_and_cancels_the_stream() {
    let host = Arc::new(FakeBridgeHost::empty_device());
    host.line.close();
    let steps = host.clone().opening().feed_open_steps();
    let failure = host.line.check_for_failure().unwrap_err();
    assert!(failure.contains("opening() after close"));
    assert_eq!(poll(&mut Box::pin(steps.next())), Poll::Ready(Err(BridgeError::Cancelled)));
    assert_eq!(host.line.snapshot(), FakeSettling::default());
}

#[test]
fn late_progress_closing_reports_the_constructor_and_cancels_the_stream() {
    let host = Arc::new(FakeBridgeHost::empty_device());
    host.line.close();
    let steps = host.clone().closing().feed_closing_steps();
    let failure = host.line.check_for_failure().unwrap_err();
    assert!(failure.contains("closing() after close"));
    assert_eq!(poll(&mut Box::pin(steps.next())), Poll::Ready(Err(BridgeError::Cancelled)));
    assert_eq!(host.line.snapshot(), FakeSettling::default());
}

#[test]
#[should_panic(expected = "open_library(unknown, true)")]
fn refuses_an_unfaked_call() {
    let host = Arc::new(FakeBridgeHost::empty_device());
    let loading = host.clone().loading();
    let cancellation = BridgeCancellation::new();
    let mut open = Box::pin(host.open_library("unknown".into(), true, loading, cancellation));
    drop(poll(&mut open));
}

#[derive(Default)]
struct Session {
    read: ScreenSubscription,
    answers: Vec<Result<BridgeMembersView, BridgeError>>,
}

#[gpui::test]
fn retarget_discards_an_old_delivery_and_a_failed_read_resumes(cx: &mut TestAppContext) {
    let host = Arc::new(FakeBridgeHost::device_with_a_library());
    let line = &host.line;
    let settings = open(&host, "library-1").settings();
    let session = cx.new(|_| Session::default());
    let unanswered = UnansweredCount::default();
    let follow = |cx: &mut TestAppContext| {
        session.update(cx, |session, cx| {
            session.read.start(
                settings.members.subscribe_members_view(),
                &unanswered,
                cx,
                |session, value| session.answers.push(value),
                |error| panic!("The fake failed to cancel the read with {error}"),
            );
        });
        cx.run_until_parked();
    };
    follow(cx);
    assert_eq!(unanswered.value(), 1);
    assert_eq!(line.snapshot().first_answers_awaited, 1);
    assert!(line.hand_on_next());
    follow(cx);
    session.read_with(cx, |session, _| assert!(session.answers.is_empty()));
    assert_eq!(unanswered.value(), 1);
    assert_eq!(line.snapshot().open_reads.len(), 1);
    assert!(line.hand_on_next());
    cx.run_until_parked();
    assert_eq!(unanswered.value(), 0);
    assert_eq!(line.snapshot().in_flight, 0);
    assert!(line.hand_on_next());
    cx.run_until_parked();
    let error = BridgeError::config("The fixture failed to read the profile");
    let changed = fake_alone(BridgeMemberRef {
        member: "second".into(),
        name: "Second".into(),
        initials: "S".into(),
        avatar_version: None,
    });
    host.libraries[0].set_members(Err(error.clone()));
    host.libraries[0].set_members(Ok(changed.clone()));
    assert!(line.hand_on_next());
    cx.run_until_parked();
    assert!(line.hand_on_next());
    cx.run_until_parked();
    session.read_with(cx, |session, _| {
        assert_eq!(session.answers.len(), 3);
        assert_eq!(session.answers[1..], [Err(error), Ok(changed)]);
    });
    drop(session);
    cx.update(|_| {});
    cx.run_until_parked();
    assert!(line.hand_on_next());
    cx.run_until_parked();
    assert_eq!(line.snapshot(), FakeSettling::default());
}

#[test]
fn discovery_progress_seed_and_pending_cancel() {
    let empty = Arc::new(FakeBridgeHost::empty_device());
    assert!(
        !answer(&empty.line, empty.clone().list_libraries(None)).unwrap().listing.has_libraries
    );
    let mut library = FakeLibrary::new("other");
    let storage = BridgeRecordedStorage {
        location: Some(BridgeStorageLocation::S3 {
            bucket: "test".into(),
            region: "local".into(),
            endpoint: None,
            profile: None,
        }),
        access: Some(BridgeMemberAccess::S3AccessKey { access_key_id: "test".into() }),
    };
    library.seed = Ok(with_storage(storage.clone()));
    let opening_step = BridgeOpenProgress {
        step: BridgeOpenStep::Migrating,
        key: "migration".into(),
        done: 1,
        total: 2,
        fraction: Some(0.5),
    };
    library.open_steps.push(opening_step.clone());
    let closing_step = BridgeClosingProgress {
        step: BridgeClosingStep::ClosingStore,
        key: "store".into(),
        fraction: None,
    };
    library.closing_steps.push(closing_step.clone());
    library.delay_members();
    let host = Arc::new(FakeBridgeHost::with_library(library));
    let line = &host.line;
    let listing = answer(line, host.clone().list_libraries(None)).unwrap();
    assert_eq!(listing.listing.libraries[0].id, "other");
    let loading = host.clone().loading();
    let steps = loading.opening().feed_open_steps();
    let mut progress = Box::pin(steps.clone().next());
    assert!(poll(&mut progress).is_pending());
    assert_eq!(line.snapshot().first_answers_awaited, 0);
    line.hold("open_library");
    let cancellation = BridgeCancellation::new();
    let mut open = Box::pin(host.clone().open_library("other".into(), true, loading, cancellation));
    assert!(poll(&mut open).is_pending());
    assert!(line.hand_on_next());
    assert_eq!(
        poll(&mut progress),
        Poll::Ready(Ok(vec![BridgeFastValueChange {
            key: vec![],
            value: Some(BridgeFastValue::OpenProgress { progress: opening_step }),
        }]))
    );
    let mut cleared = Box::pin(steps.clone().next());
    assert!(poll(&mut cleared).is_pending());
    assert!(!line.hand_on_next());
    assert!(poll(&mut open).is_pending());
    line.release("open_library");
    assert!(line.hand_on_next());
    let Poll::Ready(Ok(OpenedHandle { library: handle, .. })) = poll(&mut open) else {
        panic!("The fake did not finish opening the library");
    };
    assert!(line.hand_on_next());
    let Poll::Ready(Ok(cleared)) = poll(&mut cleared) else {
        panic!("The fake did not clear the open progress");
    };
    assert_eq!(cleared[0].value, None);
    steps.cancel();
    assert_eq!(poll(&mut Box::pin(steps.next())), Poll::Ready(Err(BridgeError::Cancelled)));
    let paused = answer(line, handle.get_uploads_paused()).unwrap();
    let settings = handle.settings();
    let mut seed = Box::pin(LibrarySessionSeed::read(paused, settings.clone()));
    assert!(poll(&mut seed).is_pending());
    assert!(line.hand_on_next());
    assert!(poll(&mut seed).is_pending());
    assert!(line.hand_on_next());
    let Poll::Ready(Ok(seed)) = poll(&mut seed) else {
        panic!("The session did not read its seed")
    };
    assert_eq!(seed.recorded_storage, storage);
    assert_eq!(seed.saving, fake_seed().saving);
    assert_eq!(answer(line, settings.clone().get_config()).unwrap().library_id, "other");
    let source = settings.members.subscribe_members_view();
    let mut pull = Box::pin(source.clone().next());
    assert!(poll(&mut pull).is_pending());
    assert_eq!(line.settle_step(1), Ok(SettleStep::Waiting));
    let mut missing = fake_alone(BridgeMemberRef {
        member: "member".into(),
        name: "First".into(),
        initials: "F".into(),
        avatar_version: None,
    });
    missing.own.as_mut().unwrap().profile = None;
    host.libraries[0].set_members(Ok(missing.clone()));
    assert_eq!(line.settle_step(2), Ok(SettleStep::Waiting));
    assert_eq!(line.settle_step(1), Ok(SettleStep::Delivered));
    assert_eq!(poll(&mut pull), Poll::Ready(Ok(missing)));
    let mut pending = Box::pin(source.clone().next());
    assert!(poll(&mut pending).is_pending());
    assert_eq!(line.settle_step(0), Ok(SettleStep::Settled));
    answer(line, source.cancel()).unwrap();
    assert_eq!(poll(&mut pending), Poll::Ready(Err(BridgeError::Cancelled)));
    let closing = host.clone().closing();
    let steps = closing.feed_closing_steps();
    handle.close_library(Some(closing)).unwrap();
    assert_eq!(
        answer(line, steps.clone().next()).unwrap()[0].value,
        Some(BridgeFastValue::ClosingStep { progress: closing_step })
    );
    steps.cancel();
    assert_eq!(line.snapshot(), FakeSettling::default());
}

#[test]
fn reports_typed_open_and_seed_errors() {
    let mut locked = FakeLibrary::new("locked");
    let error = BridgeOpenError::KeychainLocked {
        error: BridgeError::diagnostic(BridgeErrorCategory::KeyringLocked, "The keyring is locked"),
    };
    locked.open = Err(error.clone());
    let mut host = FakeBridgeHost::with_library(locked);
    let failure = BridgeError::config("The fixture could not read the settings");
    host.unfinished = Ok(Some(BridgeUnfinishedRemoval {
        error: failure.clone(),
        files_remain: true,
        can_retry: false,
    }));
    let host = Arc::new(host);
    let started = host.clone().start_app(false, host.clone().loading(), BridgeCancellation::new());
    let started = answer(&host.line, started).unwrap();
    assert!(matches!(started.answer, StartupAnswer::RemovalUnfinished(_)));
    assert_eq!(opened(&host, "locked").err(), Some(error));
    let mut library = FakeLibrary::new("prepared");
    library.seed = Err(failure.clone());
    let handle = host.prepared(Arc::new(library)).open(false).unwrap();
    let result = answer(&host.line, LibrarySessionSeed::read(false, handle.settings()));
    assert_eq!(result.err(), Some(failure));
    handle.close_library(None).unwrap();
}

#[test]
fn dropped_pulls_and_calls_release_their_turn() {
    let line = OwedAnswers::default();
    let read = PullQueue::new(&line, "read");
    read.owe(Ok(3));
    let mut pull = Box::pin(read.clone().next());
    assert!(poll(&mut pull).is_pending());
    assert!(line.hand_on_next());
    drop(pull);
    assert_eq!(answer(&line, read.clone().next()), Ok(3));
    drop(read);
    let mut pending = Box::pin(line.call("pending", "", || Ok(())));
    assert!(poll(&mut pending).is_pending());
    drop(pending);
    let mut offered = Box::pin(line.call("offered", "", || Ok(())));
    assert!(poll(&mut offered).is_pending());
    assert!(line.hand_on_next());
    drop(offered);
    assert_eq!(line.snapshot(), FakeSettling::default());
}
