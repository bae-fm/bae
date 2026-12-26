use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_services::{DetailReader, KeyedDetailDelivery, KeyedDetailQuery};
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use bae_gpui_fake_core::{OwedAnswers, PullQueue};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, Entity, TestAppContext};

type Delivery = KeyedDetailDelivery<String, &'static str>;
type DetailResult = Result<Option<&'static str>, BridgeError>;

#[derive(Default)]
struct State {
    reader: DetailReader<&'static str>,
    deliveries: Vec<(String, DetailResult)>,
}

struct TestRead {
    state: Entity<State>,
    line: OwedAnswers,
    settling: Settling,
    count: UnansweredCount,
    requested: Rc<RefCell<Vec<String>>>,
    sources: Rc<RefCell<Vec<Arc<PullQueue<Delivery>>>>>,
}

impl TestRead {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        Self {
            state: cx.new(|_| State::default()),
            line,
            settling,
            count: UnansweredCount::default(),
            requested: Rc::default(),
            sources: Rc::default(),
        }
    }

    fn show(&self, id: &str, cx: &mut TestAppContext) {
        self.state.update(cx, |state, cx| {
            state
                .reader
                .show(
                    id.into(),
                    |id| Ok(self.open_query(id)),
                    &self.count,
                    cx,
                    |state, id, value| state.deliveries.push((id, value)),
                    |error| panic!("The detail cancellation failed with {error}"),
                )
                .unwrap()
        });
    }

    fn open_query(&self, id: &str) -> KeyedDetailQuery<String, &'static str> {
        self.requested.borrow_mut().push(id.to_owned());
        let source = PullQueue::new(&self.line, "detail");
        self.sources.borrow_mut().push(source.clone());
        let requested = self.requested.clone();
        KeyedDetailQuery {
            set_id: Box::new(move |id| {
                requested.borrow_mut().push(id);
                Ok(())
            }),
            values: PulledValues::map(source, std::convert::identity),
        }
    }

    fn deliver(&self, read: usize, id: &str, value: Option<&'static str>) {
        self.sources.borrow()[read].owe(Ok(Delivery { id: Some(id.into()), value }));
    }

    fn fail(&self) -> BridgeError {
        let error = BridgeError::config("The fixture could not read the detail");
        self.sources.borrow()[0].owe(Err(error.clone()));
        error
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
    }

    fn assert_deliveries(&self, cx: &TestAppContext, expected: &[(&str, DetailResult)]) {
        self.state.read_with(cx, |state, _| {
            let received: Vec<_> =
                state.deliveries.iter().map(|(id, value)| (id.as_str(), value.clone())).collect();
            assert_eq!(received, expected);
        });
    }
}

#[gpui::test]
fn failure_is_handed_on(cx: &mut TestAppContext) {
    let read = TestRead::new(cx);
    read.show("release-1", cx);
    let error = read.fail();
    read.settle(cx);
    read.assert_deliveries(cx, &[("release-1", Err(error))]);
}

#[gpui::test]
fn value_after_error_is_delivered(cx: &mut TestAppContext) {
    let read = TestRead::new(cx);
    read.show("release-1", cx);
    let error = read.fail();
    read.settle(cx);
    read.deliver(0, "release-1", Some("Release"));
    read.settle(cx);
    read.assert_deliveries(cx, &[("release-1", Err(error)), ("release-1", Ok(Some("Release")))]);
}

#[gpui::test]
fn absence_is_delivered(cx: &mut TestAppContext) {
    let read = TestRead::new(cx);
    read.show("release-1", cx);
    read.deliver(0, "release-1", None);
    read.settle(cx);
    read.assert_deliveries(cx, &[("release-1", Ok(None))]);
}

#[gpui::test]
fn retry_rejects_old_read(cx: &mut TestAppContext) {
    let read = TestRead::new(cx);
    read.show("album-1", cx);
    let error = read.fail();
    read.settle(cx);
    read.deliver(0, "album-1", Some("Old Title"));
    cx.run_until_parked();
    assert!(read.line.hand_on_next());

    read.state.update(cx, |state, cx| {
        state
            .reader
            .retry(
                |id| Ok(read.open_query(id)),
                &read.count,
                cx,
                |state, id, value| state.deliveries.push((id, value)),
                |error| panic!("The detail cancellation failed with {error}"),
            )
            .unwrap();
    });
    read.deliver(1, "album-1", Some("Replacement Title"));
    read.settle(cx);
    assert_eq!(read.sources.borrow().len(), 2);
    read.assert_deliveries(
        cx,
        &[("album-1", Err(error)), ("album-1", Ok(Some("Replacement Title")))],
    );
    read.state.update(cx, |state, _| drop(state.reader.close()));
    read.settle(cx);
    assert!(read.line.snapshot().open_reads.is_empty());
}

#[gpui::test]
fn another_item_moves_the_read(cx: &mut TestAppContext) {
    let read = TestRead::new(cx);
    read.show("release-1", cx);
    read.show("release-2", cx);
    read.deliver(0, "release-1", Some("Release"));
    cx.run_until_parked();
    assert!(read.line.hand_on_next());
    cx.run_until_parked();
    assert_eq!(read.count.value(), 1);
    read.assert_deliveries(cx, &[]);

    read.deliver(0, "release-2", None);
    // The fake has mailed the first result already. Deliver the retarget result
    // explicitly so the test can inspect both sides of the outstanding answer.
    assert!(read.line.hand_on_next());
    read.settle(cx);
    assert_eq!(read.sources.borrow().len(), 1);
    assert_eq!(*read.requested.borrow(), ["release-1", "release-2"]);
    read.assert_deliveries(cx, &[("release-2", Ok(None))]);
}

#[gpui::test]
fn closing_releases_a_pending_retarget(cx: &mut TestAppContext) {
    let read = TestRead::new(cx);
    read.show("release-1", cx);
    read.deliver(0, "release-1", Some("Release"));
    read.settle(cx);
    read.show("release-2", cx);
    assert_eq!(read.count.value(), 1);
    read.state.update(cx, |state, _| drop(state.reader.close()));
    read.settle(cx);
    assert_eq!(read.count.value(), 0);
    assert!(read.line.snapshot().open_reads.is_empty());
}

#[gpui::test]
fn a_move_before_the_first_answer_counts_once(cx: &mut TestAppContext) {
    let read = TestRead::new(cx);
    read.show("release-1", cx);
    read.show("release-2", cx);
    assert_eq!(read.count.value(), 1);
    read.deliver(0, "release-1", Some("Release"));
    cx.run_until_parked();
    assert!(read.line.hand_on_next());
    cx.run_until_parked();
    assert_eq!(read.count.value(), 1);

    read.deliver(0, "release-2", None);
    assert!(read.line.hand_on_next());
    read.settle(cx);
    assert_eq!(read.count.value(), 0);
}

#[gpui::test]
fn the_first_answer_can_be_the_shown_items(cx: &mut TestAppContext) {
    let read = TestRead::new(cx);
    read.show("release-1", cx);
    read.show("release-2", cx);
    read.deliver(0, "release-2", None);
    read.settle(cx);
    assert_eq!(read.count.value(), 0);
    read.assert_deliveries(cx, &[("release-2", Ok(None))]);
}

#[gpui::test]
fn closing_before_the_first_answer_leaves_nothing(cx: &mut TestAppContext) {
    let read = TestRead::new(cx);
    read.show("release-1", cx);
    read.show("release-2", cx);
    read.state.update(cx, |state, _| drop(state.reader.close()));
    read.settle(cx);
    assert_eq!(read.count.value(), 0);
    assert!(read.line.snapshot().open_reads.is_empty());
}
