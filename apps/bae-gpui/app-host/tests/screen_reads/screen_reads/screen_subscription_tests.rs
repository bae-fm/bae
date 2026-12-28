use std::sync::Arc;

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::{PulledValues, ScreenSubscription, UnansweredCount};
use bae_gpui_fake_core::{OwedAnswers, PullQueue};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, TestAppContext};

#[derive(Default)]
struct Reader {
    read: ScreenSubscription,
    answers: Vec<Result<u32, BridgeError>>,
}

fn start(
    cx: &mut TestAppContext,
    source: Arc<PulledValues<u32>>,
    count: &UnansweredCount,
) -> Entity<Reader> {
    cx.new(|cx| {
        let mut read = ScreenSubscription::default();
        read.start(
            source,
            count,
            cx,
            |reader: &mut Reader, answer| {
                reader.answers.push(answer);
            },
            |error| panic!("Cancel failed with {error}"),
        );
        Reader { read, answers: Vec::new() }
    })
}

fn settle(cx: &TestAppContext, settling: &Settling, count: &UnansweredCount) {
    settling.wait(cx, |_| count.value()).unwrap();
}

#[gpui::test]
fn pulled_values_turn_each_value_and_end_the_source(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let source = PullQueue::new(&line, "numbers");
    let count = UnansweredCount::default();
    let reader = start(cx, PulledValues::map(source.clone(), |value| value * 2u32), &count);
    source.owe(Ok(4));
    source.owe(Ok(7));
    settle(cx, &settling, &count);
    reader.read_with(cx, |reader, _| assert_eq!(reader.answers, [Ok(8), Ok(14)]));
    reader.update(cx, |reader, _| drop(reader.read.stop()));
    settle(cx, &settling, &count);
    assert!(line.snapshot().open_reads.is_empty());
    assert_eq!(line.call_count("numbers.cancel"), 1);
}

#[gpui::test]
fn pulls_go_on_after_a_failed_read(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let source = PullQueue::new(&line, "numbers");
    let count = UnansweredCount::default();
    let reader = start(cx, PulledValues::map(source.clone(), |value| value), &count);
    let error = BridgeError::config("The fixture could not read the number");
    source.owe(Err(error.clone()));
    source.owe(Ok(7));
    settle(cx, &settling, &count);
    reader.read_with(cx, |reader, _| assert_eq!(reader.answers, [Err(error), Ok(7)]));
}

#[gpui::test]
fn shutting_down_ends_the_reader(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let source = PullQueue::new(&line, "numbers");
    let count = UnansweredCount::default();
    let reader = start(cx, PulledValues::map(source.clone(), |value| value), &count);
    source.owe(Err(BridgeError::ShuttingDown));
    settle(cx, &settling, &count);
    reader.read_with(cx, |reader, _| assert!(reader.answers.is_empty()));
    assert!(line.snapshot().open_reads.is_empty());
}

#[gpui::test]
fn first_answers_count_against_their_own_libraries(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let first = PullQueue::new(&line, "first library");
    let second = PullQueue::new(&line, "second library");
    let first_count = UnansweredCount::default();
    let second_count = UnansweredCount::default();
    let first_read = start(cx, PulledValues::map(first.clone(), |value| value), &first_count);
    let second_read = start(cx, PulledValues::map(second.clone(), |value| value), &second_count);
    assert_eq!((first_count.value(), second_count.value()), (1, 1));

    first.owe(Ok(1));
    cx.run_until_parked();
    assert!(line.hand_on_next());
    cx.run_until_parked();
    assert_eq!((first_count.value(), second_count.value()), (0, 1));

    drop(second_read);
    cx.update(|_| {});
    settle(cx, &settling, &second_count);
    // A dropped view's read is cancelled.
    assert_eq!(line.call_count("second library.cancel"), 1);
    assert_eq!((first_count.value(), second_count.value()), (0, 0));
    first_read.read_with(cx, |reader, _| assert_eq!(reader.answers, [Ok(1)]));
}
