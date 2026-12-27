//! How long a wait for the app to settle gives it.

use std::{
    task::Poll,
    time::{Duration, Instant},
};

use bae_gpui_bae_kit_store::PulledSubscription;

use crate::fake_core_contract::poll;
use crate::{FakeSettlingLimit, OwedAnswers, PullQueue};

#[test]
fn the_app_gets_the_whole_limit_again_after_each_answer() {
    let line = OwedAnswers::default();
    let start = Instant::now();
    let after = |seconds| start + Duration::from_secs(seconds);
    let mut limit = FakeSettlingLimit::new(Duration::from_secs(5), &line, 1000, start);
    let read = PullQueue::new(&line, "read");
    read.owe(Ok(1));
    let mut first = Box::pin(read.clone().next());
    assert!(poll(&mut first).is_pending());
    assert_eq!(limit.current(after(1)), after(5));

    assert!(line.hand_on_next());

    assert_eq!(limit.current(after(2)), after(7));
    assert_eq!(limit.current(after(3)), after(7));
    assert_eq!(poll(&mut first), Poll::Ready(Ok(1)));
}

#[test]
fn a_wait_that_hands_on_more_answers_than_it_takes_runs_out() {
    let line = OwedAnswers::default();
    let start = Instant::now();
    let mut limit = FakeSettlingLimit::new(Duration::from_secs(5), &line, 1, start);
    let read = PullQueue::new(&line, "read");
    for value in [1, 2] {
        read.owe(Ok(value));
        let mut answer = Box::pin(read.clone().next());
        assert!(poll(&mut answer).is_pending());
        assert!(line.hand_on_next());
        assert_eq!(poll(&mut answer), Poll::Ready(Ok(value)));
    }

    assert_eq!(limit.current(start + Duration::from_secs(1)), start);
    let message = limit.at_the_end("busy".into());
    assert!(message.ends_with("the last of them to read(), read()"), "{message}");
}
