use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{BridgeError, BridgeRatedItems, BridgeRatingSystem, BridgeRatingSystems};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakeRatingSystems, OwedAnswers, RecordedCall};
use bae_gpui_services::rating_systems_store::RatingSystemsStore;
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{App, AppContext, Entity, TestAppContext};

const SYSTEMS: BridgeRatingSystems = BridgeRatingSystems {
    albums: BridgeRatingSystem::Stars,
    tracks: BridgeRatingSystem::Heart,
    can_change: true,
};

struct RatingTest {
    model: Entity<RatingSystemsStore>,
    settling: Settling,
    line: OwedAnswers,
    count: UnansweredCount,
    work: ViewWorkCounter,
    calls: Arc<FakeRatingSystems>,
    /// The failed writes the store reported.
    reported: Rc<RefCell<Vec<BridgeError>>>,
}

impl RatingTest {
    fn new(cx: &mut TestAppContext, result: Result<(), BridgeError>) -> Self {
        let line = OwedAnswers::default();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let calls = Arc::new(FakeRatingSystems::new(line.clone(), Ok(SYSTEMS), result));
        Self {
            model: cx.new(|_| RatingSystemsStore::default()),
            line,
            settling,
            work,
            calls,
            count: UnansweredCount::default(),
            reported: Rc::default(),
        }
    }

    fn choose(&self, items: BridgeRatedItems, system: BridgeRatingSystem, cx: &mut TestAppContext) {
        let reported = self.reported.clone();
        let report = move |error, _: &mut App| reported.borrow_mut().push(error);
        self.model.update(cx, |model, cx| {
            model.choose(items, system, self.calls.clone(), &self.count, report, cx)
        });
    }

    fn check(&self, name: &'static str, cx: &TestAppContext) {
        self.settling.wait(cx, |_| 0).unwrap();
        assert_eq!(self.count.value(), 0);
        WorkBudget::discrete(name)
            .allow_draws(0, "The model opens no window")
            .check(&self.work.take())
            .unwrap();
    }
}

#[gpui::test]
fn read_while_followed(cx: &mut TestAppContext) {
    let test = RatingTest::new(cx, Ok(()));
    test.model.read_with(cx, |model, _| assert_eq!(model.systems(), None));
    test.model.update(cx, |model, cx| {
        model.follow(test.calls.as_ref(), &test.count, |error| panic!("{error}"), cx);
    });
    test.check("Read the library's rating systems", cx);
    test.model.read_with(cx, |model, _| assert_eq!(model.systems(), Some(SYSTEMS)));
    test.model.update(cx, |model, cx| drop(model.suspend(cx)));
    test.check("Stop reading rating systems when the pane closes", cx);
    assert!(test.line.snapshot().open_reads.is_empty());
    test.model.read_with(cx, |model, _| assert_eq!(model.systems(), None));
}

#[gpui::test]
fn choice_passes_through(cx: &mut TestAppContext) {
    let test = RatingTest::new(cx, Ok(()));
    test.choose(BridgeRatedItems::Albums, BridgeRatingSystem::Hidden, cx);
    test.model.read_with(cx, |model, _| {
        assert_eq!(model.pending(BridgeRatedItems::Albums), Some(BridgeRatingSystem::Hidden));
    });
    test.check("Save the album rating system", cx);
    test.model.read_with(cx, |model, _| assert_eq!(model.pending(BridgeRatedItems::Albums), None));
    assert_eq!(test.line.calls(), [RecordedCall::new("set_rating_system", "Albums Hidden")]);
}

#[gpui::test]
fn choice_waits_out_an_earlier_one(cx: &mut TestAppContext) {
    let test = RatingTest::new(cx, Ok(()));
    test.choose(BridgeRatedItems::Tracks, BridgeRatingSystem::Stars, cx);
    test.choose(BridgeRatedItems::Tracks, BridgeRatingSystem::Hidden, cx);
    test.check("Keep the first pending track rating choice", cx);
    test.model.read_with(cx, |model, _| assert_eq!(model.pending(BridgeRatedItems::Tracks), None));
    assert_eq!(test.line.calls(), [RecordedCall::new("set_rating_system", "Tracks Stars")]);
}

#[gpui::test]
fn refused_change_is_shown(cx: &mut TestAppContext) {
    let error = BridgeError::internal("Refused");
    let test = RatingTest::new(cx, Err(error.clone()));
    test.choose(BridgeRatedItems::Tracks, BridgeRatingSystem::Stars, cx);
    test.check("Show a refused rating choice", cx);
    test.model.read_with(cx, |model, _| {
        assert_eq!(model.pending(BridgeRatedItems::Tracks), None);
    });
    assert_eq!(*test.reported.borrow(), [error]);
}
