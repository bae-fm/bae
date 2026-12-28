//! What the line owes, and what a command counts while its answers wait there.

use std::{sync::Arc, task::Poll, time::Duration};

use bae_gpui_bae_kit::{BridgeError, BridgeLookupCatalog, BridgePersonHead};
use bae_gpui_bae_kit_services::*;
use bae_gpui_bae_kit_store::{FastStream, PulledSubscription, ScreenSubscription, UnansweredCount};
use gpui::{AppContext, Task, TestAppContext};

use crate::fake_core_contract::poll;
use crate::{FakeBridgeHost, FakePeople, FakePeopleFixtures, OwedAnswers, PullQueue, SettleStep};

/// A press whose command makes the one call `name`.
fn press(
    cx: &TestAppContext,
    count: &UnansweredCount,
    line: &OwedAnswers,
    name: &'static str,
) -> Task<()> {
    let mut command = count.command();
    let line = line.clone();
    cx.foreground_executor().spawn(async move {
        command.run(line.call(name, "", || Ok(()))).await.expect("the fake answers");
    })
}

/// A read whose reader took its first answer and pulls again.
fn answered_read(
    line: &OwedAnswers,
) -> (Arc<PullQueue<u8>>, impl std::future::Future<Output = Result<u8, BridgeError>> + Unpin) {
    let read = PullQueue::new(line, "read");
    read.owe(Ok(1));
    let mut first = Box::pin(read.clone().next());
    assert!(poll(&mut first).is_pending());
    assert!(line.hand_on_next());
    assert_eq!(poll(&mut first), Poll::Ready(Ok(1)));
    let mut next = Box::pin(read.clone().next());
    assert!(poll(&mut next).is_pending());
    (read, next)
}

#[test]
fn a_value_is_owed_once_a_reader_asks_for_it() {
    let line = OwedAnswers::default();
    let read = PullQueue::new(&line, "read");
    read.owe(Ok(1));
    assert_eq!(line.snapshot().owed, 0);
    assert!(!line.hand_on_next());

    let mut first = Box::pin(read.clone().next());
    assert!(poll(&mut first).is_pending());
    assert_eq!(line.snapshot().owed, 1);
    assert!(line.hand_on_next());
    assert_eq!(poll(&mut first), Poll::Ready(Ok(1)));

    let mut next = Box::pin(read.clone().next());
    assert!(poll(&mut next).is_pending());
    assert_eq!(line.snapshot().owed, 0);
    assert!(!line.hand_on_next());
    read.owe(Ok(2));
    assert_eq!(line.snapshot().owed, 1);
}

#[test]
fn a_held_read_is_answered_once_released() {
    let line = OwedAnswers::default();
    let (read, mut next) = answered_read(&line);
    line.hold("read");
    read.owe(Ok(2));

    assert!(!line.hand_on("read"));
    assert!(!line.hand_on_next());
    assert_eq!(line.settle_step(0), Ok(SettleStep::Settled));
    assert_eq!(line.snapshot().owed, 0);
    assert!(poll(&mut next).is_pending());

    line.release("read");
    assert_eq!(line.snapshot().owed, 1);
    assert!(line.hand_on("read"));
    assert_eq!(poll(&mut next), Poll::Ready(Ok(2)));
}

#[test]
fn a_held_first_answer_keeps_the_app_unsettled() {
    let line = OwedAnswers::default();
    let read = PullQueue::new(&line, "read");
    line.hold("read");
    read.owe(Ok(1));
    let mut first = Box::pin(read.clone().next());
    assert!(poll(&mut first).is_pending());

    assert_eq!(line.settle_step(1), Ok(SettleStep::Waiting));
    assert_eq!(line.snapshot().first_answers_awaited, 1);
    assert!(poll(&mut first).is_pending());

    line.release("read");
    assert_eq!(line.settle_step(1), Ok(SettleStep::Delivered));
    assert_eq!(poll(&mut first), Poll::Ready(Ok(1)));
}

#[test]
fn a_read_never_answered_lets_the_app_settle() {
    let line = OwedAnswers::default();
    let read = PullQueue::new(&line, "read");
    line.never_answer("read");
    read.owe(Ok(1));
    let mut first = Box::pin(read.clone().next());
    assert!(poll(&mut first).is_pending());

    assert_eq!(line.settle_step(1), Ok(SettleStep::Settled));
    assert_eq!(line.snapshot().reads_unanswered, 1);
    assert_eq!(line.snapshot().first_answers_awaited, 0);
    assert!(!line.hand_on_next());
    assert!(poll(&mut first).is_pending());
}

#[test]
fn a_write_waits_for_no_held_read() {
    let line = OwedAnswers::default();
    let (read, mut next) = answered_read(&line);
    line.hold("read");
    let mut write = Box::pin(line.write("write", "", || {
        read.owe(Ok(2));
        Ok(())
    }));
    assert!(poll(&mut write).is_pending());

    assert!(line.hand_on_next());
    assert_eq!(poll(&mut write), Poll::Ready(Ok(())));
    assert!(poll(&mut next).is_pending());
}

#[test]
fn a_read_nobody_made_owes_nothing() {
    let host = FakeBridgeHost::device_with_a_library();
    host.libraries[0].set_members(Err(BridgeError::config("The fixture has no members")));
    assert_eq!(host.line.snapshot().owed, 0);
}

#[test]
fn progress_objects_need_no_core() {
    let host = Arc::new(FakeBridgeHost::empty_device());
    let opening = host.clone().opening().feed_open_steps();
    let closing = host.clone().closing().feed_closing_steps();
    let setup = host.clone().setup().feed_setup_steps();
    assert!(poll(&mut Box::pin(opening.clone().next())).is_pending());
    assert!(poll(&mut Box::pin(closing.clone().next())).is_pending());
    assert!(poll(&mut Box::pin(setup.clone().next())).is_pending());
    assert_eq!(host.line.snapshot().open_reads.len(), 3);
    assert_eq!(host.line.snapshot().owed, 0);
    opening.cancel();
    closing.cancel();
    setup.cancel();
    assert_eq!(host.line.snapshot(), Default::default());
    host.line.check_for_failure().unwrap();
}

#[test]
fn closing_reports_a_late_read() {
    let line = OwedAnswers::default();
    line.close();
    let read = PullQueue::<u8>::new(&line, "late read");
    assert_eq!(poll(&mut Box::pin(read.next())), Poll::Ready(Err(BridgeError::Cancelled)));
    assert!(line.check_for_failure().unwrap_err().contains("late read"));
}

#[gpui::test]
fn a_command_counts_while_it_runs(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let count = UnansweredCount::default();
    line.hold("play");
    let _play = press(cx, &count, &line, "play");
    assert_eq!(count.value(), 1);

    // Its call waits in the fake, so the command doesn't count.
    cx.run_until_parked();
    assert_eq!(count.value(), 0);

    line.release("play");
    assert!(line.hand_on_next());
    cx.run_until_parked();
    assert_eq!(count.value(), 0);
    assert_eq!(line.snapshot(), Default::default());
}

#[gpui::test]
fn neither_nested_command_counts_while_a_call_waits_in_a_new_task(cx: &mut TestAppContext) {
    neither_nested_command_counts_while_a_call_waits(cx, true);
}

#[gpui::test]
fn neither_nested_command_counts_while_an_awaited_call_waits(cx: &mut TestAppContext) {
    neither_nested_command_counts_while_a_call_waits(cx, false);
}

/// A command whose work runs a second command, which makes a call either in a
/// task of its own or awaited in place.
fn neither_nested_command_counts_while_a_call_waits(cx: &mut TestAppContext, in_a_new_task: bool) {
    let line = OwedAnswers::default();
    let count = UnansweredCount::default();
    line.hold("play");
    let executor = cx.foreground_executor().clone();
    let mut outer = count.command();
    let (tasks, counted, called) = (executor.clone(), count.clone(), line.clone());
    let _press = executor.spawn(async move {
        outer
            .run(async move {
                let mut inner = counted.command();
                let play = async move {
                    let call = called.call("play", "", || Ok(()));
                    inner.run(call).await.expect("the fake answers");
                };
                if in_a_new_task {
                    tasks.spawn(play).detach();
                } else {
                    play.await;
                }
            })
            .await;
    });
    cx.run_until_parked();
    assert_eq!(count.value(), 0);

    line.release("play");
    assert!(line.hand_on_next());
    cx.run_until_parked();
    assert_eq!(count.value(), 0);
}

#[derive(Default)]
struct Screen {
    read: ScreenSubscription,
}

#[gpui::test]
fn a_subscription_a_command_opens_is_no_part_of_it(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let count = UnansweredCount::default();
    let screen = cx.new(|_| Screen::default());
    let read = PullQueue::<u8>::new(&line, "read");
    let mut command = count.command();
    let (opened, reads) = (screen.clone(), count.clone());
    cx.spawn(async move |mut cx| {
        command
            .run(async move {
                opened.update(&mut cx, |screen, cx| {
                    screen.read.start(read, &reads, cx, |_, _| {}, |error| panic!("{error}"))
                });
            })
            .await;
    })
    .detach();
    cx.run_until_parked();
    // The read still waits for its first answer, and counts it by itself.
    assert_eq!(count.value(), 1);
}

#[gpui::test]
fn a_cancel_reaches_the_counted_command(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let count = UnansweredCount::default();
    line.hold("write");
    let write = press(cx, &count, &line, "write");
    cx.run_until_parked();
    assert_eq!(line.snapshot().pending_calls.len(), 1);

    drop(write);
    cx.run_until_parked();
    assert_eq!(line.snapshot(), Default::default());
    assert_eq!(count.value(), 0);
}

#[gpui::test]
fn a_command_that_runs_keeps_the_app_unsettled_while_a_read_waits(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let count = UnansweredCount::default();
    let read = PullQueue::new(&line, "read");
    read.owe(Ok(1));
    let _reading = count.begin();
    let mut pull = Box::pin(read.clone().next());
    assert!(poll(&mut pull).is_pending());
    let mut command = count.command();
    let work = cx.executor().timer(Duration::from_millis(1));
    cx.foreground_executor().spawn(async move { command.run(work).await }).detach();
    cx.run_until_parked();
    assert_eq!(line.settle_step(count.value()), Ok(SettleStep::Waiting));

    cx.executor().advance_clock(Duration::from_millis(1));
    cx.run_until_parked();
    assert_eq!(line.settle_step(count.value()), Ok(SettleStep::Delivered));
}

#[test]
fn a_read_that_took_its_first_answer_hides_no_read_outside_the_fake() {
    let line = OwedAnswers::default();
    let count = UnansweredCount::default();
    let (_read, _next) = answered_read(&line);
    assert_eq!(line.settle_step(count.value()), Ok(SettleStep::Settled));

    let outside = count.begin();
    assert_eq!(line.settle_step(count.value()), Ok(SettleStep::Waiting));
    drop(outside);
    assert_eq!(line.settle_step(count.value()), Ok(SettleStep::Settled));
}

#[test]
fn a_picture_that_never_arrives_leaves_the_app_settled() {
    let line = OwedAnswers::default();
    let count = UnansweredCount::default();
    let _asked = count.begin();
    let mut picture = Box::pin(line.unanswered_image::<()>("picture", ""));
    assert!(poll(&mut picture).is_pending());

    assert_eq!(line.settle_step(count.value()), Ok(SettleStep::Settled));
    assert!(poll(&mut picture).is_pending());
    line.close();
    assert_eq!(poll(&mut picture), Poll::Ready(Err(BridgeError::Cancelled)));
}

#[test]
fn a_read_that_moves_waits_in_the_fake_for_a_first_answer_again() {
    let line = OwedAnswers::default();
    let count = UnansweredCount::default();
    let (read, mut next) = answered_read(&line);

    // The app counts the moved read until its first answer.
    read.expect_answer();
    let _moved = count.begin();
    assert_eq!(line.snapshot().first_answers_awaited, 1);
    read.owe(Ok(2));
    assert_eq!(line.settle_step(count.value()), Ok(SettleStep::Delivered));
    assert_eq!(poll(&mut next), Poll::Ready(Ok(2)));
}

#[test]
fn a_failed_write_answers_after_the_reader_pulled_again() {
    let line = OwedAnswers::default();
    let (read, mut next) = answered_read(&line);
    let mut write = Box::pin(line.write("write", "", || {
        read.owe(Ok(2));
        Err::<(), _>(BridgeError::internal("The write failed"))
    }));
    assert!(poll(&mut write).is_pending());
    assert!(line.hand_on_next());
    assert!(poll(&mut write).is_pending());

    assert!(line.hand_on_next());
    assert_eq!(poll(&mut next), Poll::Ready(Ok(2)));
    assert!(!line.hand_on_next());
    let mut after = Box::pin(read.clone().next());
    assert!(poll(&mut after).is_pending());
    assert!(line.hand_on_next());
    assert_eq!(poll(&mut write), Poll::Ready(Err(BridgeError::internal("The write failed"))));
}

fn person_head(name: &str) -> BridgePersonHead {
    BridgePersonHead {
        person_id: "person-1".into(),
        name: name.into(),
        picture: None,
        also_known_as: None,
        linked: Vec::new(),
        unlinked: Vec::new(),
    }
}

#[test]
fn a_person_link_answers_after_the_head_read_took_the_linked_head() {
    let line = OwedAnswers::default();
    let mut fixtures = FakePeopleFixtures::default();
    fixtures.head.set("person-1".into(), vec![Ok(Some(person_head("Before")))]);
    fixtures.editor.link_record.set(
        ("person-1".into(), BridgeLookupCatalog::Discogs, "7".into()),
        vec![Ok(person_head("After"))],
    );
    let people = Arc::new(FakePeople::new(line.clone(), Arc::new(fixtures)));
    let values = people.person_head("person-1".into()).unwrap().values;
    let mut first = Box::pin(values.clone().next());
    assert!(poll(&mut first).is_pending());
    assert!(line.hand_on_next());
    assert!(poll(&mut first).is_ready());
    let mut next = Box::pin(values.clone().next());
    assert!(poll(&mut next).is_pending());

    let mut link = Box::pin(people.link_person_catalog_record(
        "person-1".into(),
        BridgeLookupCatalog::Discogs,
        "7".into(),
        (),
    ));
    assert!(poll(&mut link).is_pending());
    assert!(line.hand_on_next());
    assert!(poll(&mut link).is_pending());

    assert!(line.hand_on_next());
    let Poll::Ready(Ok(linked)) = poll(&mut next) else { panic!("the head read has a value") };
    assert_eq!(linked.value, Some(person_head("After")));
    let mut after = Box::pin(values.next());
    assert!(poll(&mut after).is_pending());
    assert!(line.hand_on_next());
    assert_eq!(poll(&mut link), Poll::Ready(Ok(())));
}
