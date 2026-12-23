use std::sync::Arc;

use bae_gpui_bae_kit_services::AsyncSubscriptionReader;
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use bae_gpui_fake_core::{OwedAnswers, PullQueue};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, TestAppContext};

#[gpui::test]
fn cancels_a_source_that_opens_after_the_owner_disappears(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let count = UnansweredCount::default();
    let reader = cx.new(|_| AsyncSubscriptionReader::<u32>::default());
    let (finish, open) = async_channel::bounded::<Arc<PulledValues<u32>>>(1);

    reader.update(cx, |reader, cx| {
        reader.open(
            async move { Ok(open.recv().await.unwrap()) },
            &count,
            cx,
            |reader| reader,
            |_, error, _| panic!("The open failed with {error}"),
            |error| panic!("The late read cancellation failed with {error}"),
        );
    });
    assert_eq!(count.value(), 1);
    cx.run_until_parked();
    drop(reader);
    cx.update(|_| {});
    assert_eq!(count.value(), 0);

    let source = PullQueue::new(&line, "late open");
    finish.try_send(PulledValues::map(source, std::convert::identity)).unwrap();
    settling.wait(cx, |_| count.value()).unwrap();
    assert!(line.snapshot().open_reads.is_empty());
    assert!(line.calls().iter().any(|call| call.name == "late open.cancel"));
}
