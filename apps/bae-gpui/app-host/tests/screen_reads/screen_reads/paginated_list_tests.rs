use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BridgeRowsOnScreen};
use bae_gpui_bae_kit_services::{
    BesideRows, BridgeListQueries, LibraryListCount, ListAnchor, ListReadFailed, ListViewDelivery,
    ListViewQuery, PaginatedList,
};
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use bae_gpui_fake_core::{OwedAnswers, PullQueue};
use bae_gpui_test_support::Settling;
use gpui::{px, AppContext, Entity, TestAppContext};

type Row = &'static str;
type List = PaginatedList<Row>;

type OpenRead<T> = Rc<RefCell<Option<Arc<PullQueue<T>>>>>;

struct Probe {
    reads: Rc<RefCell<Vec<(u64, u64)>>>,
    count: OpenRead<LibraryListCount<()>>,
    rows: OpenRead<ListViewDelivery<Row>>,
    sections: OpenRead<()>,
}

impl Probe {
    fn new(line: &OwedAnswers) -> (Self, BridgeListQueries<Row>) {
        let reads = Rc::new(RefCell::new(Vec::new()));
        let count: OpenRead<LibraryListCount<()>> = Rc::default();
        let rows: OpenRead<ListViewDelivery<Row>> = Rc::default();
        let probe = Self {
            reads: reads.clone(),
            count: count.clone(),
            rows: rows.clone(),
            sections: Rc::default(),
        };
        let count_line = line.clone();
        let view_line = line.clone();
        let queries = BridgeListQueries {
            view: Box::new(move |shown: BridgeRowsOnScreen| {
                reads.borrow_mut().push((shown.first, shown.last));
                let reports = reads.clone();
                let source = PullQueue::new(&view_line, "list rows");
                rows.replace(Some(source.clone()));
                Ok(ListViewQuery {
                    set_marks: Box::new(|_| {}),
                    set_visible: Box::new(move |shown: BridgeRowsOnScreen| {
                        reports.borrow_mut().push((shown.first, shown.last))
                    }),
                    values: PulledValues::map(source, std::convert::identity),
                })
            }),
            count: Box::new(move || {
                let source = PullQueue::new(&count_line, "list count");
                count.replace(Some(source.clone()));
                Ok(PulledValues::map(source, std::convert::identity))
            }),
            sections: None,
        };
        (probe, queries)
    }

    /// The same probe with a list that also reads its sections.
    fn grouped(line: &OwedAnswers) -> (Self, BridgeListQueries<Row>) {
        let (probe, mut queries) = Self::new(line);
        let sections = probe.sections.clone();
        let line = line.clone();
        queries.sections = Some(Box::new(move || {
            let source = PullQueue::new(&line, "list sections");
            sections.replace(Some(source.clone()));
            Ok(PulledValues::map(source, std::convert::identity))
        }));
        (probe, queries)
    }

    fn sections(&self) -> Arc<PullQueue<()>> {
        self.sections.borrow().as_ref().unwrap().clone()
    }

    fn deliver(&self, rows: Vec<Row>, count: usize) {
        self.count().owe(Ok(LibraryListCount { rows: count, items: count, extra: () }));
        self.rows().owe(Ok(ListViewDelivery {
            start: 0,
            rows,
            top_row_moved_by: 0,
            beside: BesideRows::Nothing,
        }));
    }

    fn count(&self) -> Arc<PullQueue<LibraryListCount<()>>> {
        self.count.borrow().as_ref().unwrap().clone()
    }

    fn rows(&self) -> Arc<PullQueue<ListViewDelivery<Row>>> {
        self.rows.borrow().as_ref().unwrap().clone()
    }
}

#[gpui::test]
fn reports_the_rows_on_screen(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settled = cx.update(|cx| Settling::install(cx, line.clone()));
    let (probe, queries) = Probe::new(&line);
    let count = UnansweredCount::default();
    let list = cx.new(|_| {
        List::new(queries, count.clone(), |error| {
            panic!("The list cancellation failed with {error}")
        })
    });
    list.update(cx, |list, cx| list.open(cx));
    probe.deliver(vec!["first", "second", "third"], 100);
    settled.wait(cx, |_| count.value()).unwrap();

    list.update(cx, |list, _| {
        list.set_visible(10..20, None);
        list.set_visible(10..20, None);
        list.set_visible(21..21, None);
        list.reveal(71);
        list.set_visible(10..22, None);
        assert_eq!(list.ready_reveal(), None);
    });
    assert_eq!(*probe.reads.borrow(), [(0, 0), (10, 19), (71, 80)]);
    probe.rows().owe(Ok(ListViewDelivery {
        start: 71,
        rows: vec!["target"],
        top_row_moved_by: 0,
        beside: BesideRows::Nothing,
    }));
    settled.wait(cx, |_| count.value()).unwrap();
    list.update(cx, |list, _| {
        assert_eq!(list.ready_reveal(), Some(71));
        assert_eq!(list.row(10), None);
        list.set_visible(71..83, None);
    });
    assert_eq!(*probe.reads.borrow(), [(0, 0), (10, 19), (71, 80), (71, 82)]);
}

#[gpui::test]
fn a_jump_up_reports_a_screen_from_the_top_row(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.probe.deliver(vec!["first", "second", "third"], 2000);
    test.settle(cx);

    test.list.update(cx, |list, _| {
        list.set_visible(1000..1011, Some(ListAnchor { position: 1000, offset: px(0.) }));
        list.set_visible(10..21, Some(ListAnchor { position: 10, offset: px(0.) }));
    });

    assert_eq!(*test.probe.reads.borrow(), [(0, 0), (1000, 1010), (10, 20)]);
}

/// Core's move is of the row it followed when it read, and the view may have named a row above
/// that one since.
#[gpui::test]
fn a_move_past_the_start_stays_at_the_start(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.probe.deliver(vec!["first", "second", "third"], 2000);
    test.settle(cx);
    test.list.update(cx, |list, _| {
        list.set_visible(2..13, Some(ListAnchor { position: 2, offset: px(-3.) }));
    });

    test.probe.rows().owe(Ok(ListViewDelivery {
        start: 0,
        rows: Vec::new(),
        top_row_moved_by: -5,
        beside: BesideRows::Nothing,
    }));
    test.settle(cx);

    test.list.read_with(cx, |list, _| {
        assert_eq!(list.anchor_position(), Some((0, px(-3.))));
        assert_eq!(list.viewport(), 0..11);
    });
}

#[gpui::test]
fn a_row_kept_off_screen_is_reported_as_a_screen_of_rows(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.probe.deliver(vec!["first", "second", "third"], 2000);
    test.settle(cx);
    test.list.update(cx, |list, _| {
        list.set_visible(1000..1011, Some(ListAnchor { position: 1000, offset: px(0.) }));
        list.keep_off_screen_row(20, 11);
    });

    assert_eq!(test.probe.reads.borrow().last(), Some(&(20, 30)));
    test.list.read_with(cx, |list, _| assert_eq!(list.viewport(), 20..31));
}

/// A screen scrolled away from every row of the list names none on top.
#[gpui::test]
fn a_list_with_no_top_row_reports_the_rows_the_screen_holds(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.probe.deliver(vec!["first", "second", "third"], 2000);
    test.settle(cx);
    test.list.update(cx, |list, _| {
        list.set_visible(10..21, Some(ListAnchor { position: 10, offset: px(0.) }));
    });
    assert_eq!(test.probe.reads.borrow().last(), Some(&(10, 20)));

    test.list.update(cx, |list, _| list.set_visible(1000..1011, None));

    assert_eq!(test.probe.reads.borrow().last(), Some(&(1000, 1010)));
}

#[gpui::test]
fn the_list_sums_how_far_core_moved_its_top_row(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.probe.deliver(vec!["first", "second", "third"], 200);
    test.settle(cx);
    let moves = |top_row_moved_by| {
        test.probe.rows().owe(Ok(ListViewDelivery {
            start: 0,
            rows: Vec::new(),
            top_row_moved_by,
            beside: BesideRows::Nothing,
        }))
    };
    moves(3);
    test.settle(cx);
    test.list.update(cx, |list, _| {
        list.set_visible(3..14, Some(ListAnchor { position: 3, offset: px(0.) }));
        assert_eq!(list.top_row_moved_by(), 3);
    });
    moves(-1);
    test.settle(cx);
    test.list.read_with(cx, |list, _| assert_eq!(list.top_row_moved_by(), 2));
}

#[gpui::test]
fn insert_above_keeps_the_rows(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settled = cx.update(|cx| Settling::install(cx, line.clone()));
    let (probe, queries) = Probe::new(&line);
    let count = UnansweredCount::default();
    let list = cx.new(|_| {
        List::new(queries, count.clone(), |error| {
            panic!("The list cancellation failed with {error}")
        })
    });
    list.update(cx, |list, cx| list.open(cx));
    probe.deliver(vec!["first", "second", "third"], 3);
    settled.wait(cx, |_| count.value()).unwrap();

    list.update(cx, |list, _| {
        list.set_visible(1..3, Some(ListAnchor { position: 1, offset: px(-3.) }));
    });
    // Seven rows arrive above. The window's rows lack the row kept on top, and core says
    // where it went.
    probe.count().owe(Ok(LibraryListCount { rows: 10, items: 10, extra: () }));
    let show = |top_row_moved_by| {
        probe.rows().owe(Ok(ListViewDelivery {
            start: 0,
            rows: vec!["new-1", "new-2", "new-3"],
            top_row_moved_by,
            beside: BesideRows::Nothing,
        }))
    };
    show(7);
    settled.wait(cx, |_| count.value()).unwrap();
    list.read_with(cx, |list, _| assert_eq!(list.anchor_position(), Some((8, px(-3.)))));

    // The count can answer before the view lays out again, and the report it brings names where
    // core has the positions now.
    probe.count().owe(Ok(LibraryListCount { rows: 11, items: 11, extra: () }));
    settled.wait(cx, |_| count.value()).unwrap();
    assert_eq!(*probe.reads.borrow(), [(0, 0), (1, 2), (8, 9)]);

    // A later answer that moves the row no further leaves it there.
    show(0);
    settled.wait(cx, |_| count.value()).unwrap();
    list.read_with(cx, |list, _| assert_eq!(list.anchor_position(), Some((8, px(-3.)))));

    // Core moved its positions on screen with the row. A view that the end of its list kept from
    // scrolling there reports the positions it reported before, which core has to hear.
    list.update(cx, |list, _| {
        list.set_visible(1..3, Some(ListAnchor { position: 1, offset: px(-3.) }));
        assert_eq!(list.anchor_position(), None);
    });
    assert_eq!(*probe.reads.borrow(), [(0, 0), (1, 2), (8, 9), (1, 2)]);
}

#[gpui::test]
fn a_second_sync_before_the_stack_settles_keeps_the_top_row(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settled = cx.update(|cx| Settling::install(cx, line.clone()));
    let (probe, queries) = Probe::new(&line);
    let count = UnansweredCount::default();
    let list = cx.new(|_| {
        List::new(queries, count.clone(), |error| {
            panic!("The list cancellation failed with {error}")
        })
    });
    list.update(cx, |list, cx| list.open(cx));
    probe.deliver(vec!["first", "second", "third"], 200);
    settled.wait(cx, |_| count.value()).unwrap();
    list.update(cx, |list, _| {
        list.set_visible(16..31, Some(ListAnchor { position: 16, offset: px(0.) }));
    });

    // A sync adds 75 rows above, and a second one changes a row before the view lays out again.
    for (rows, top_row_moved_by) in [(vec!["kept"], 75), (vec!["changed"], 0)] {
        probe.rows().owe(Ok(ListViewDelivery {
            start: 91,
            rows,
            top_row_moved_by,
            beside: BesideRows::Nothing,
        }));
    }
    settled.wait(cx, |_| count.value()).unwrap();

    // The count answers last, and the report it brings names where core has the positions.
    probe.count().owe(Ok(LibraryListCount { rows: 275, items: 275, extra: () }));
    settled.wait(cx, |_| count.value()).unwrap();
    list.read_with(cx, |list, _| assert_eq!(list.anchor_position(), Some((91, px(0.)))));
    assert_eq!(*probe.reads.borrow(), [(0, 0), (16, 30), (91, 105)]);
}

struct TestList {
    line: OwedAnswers,
    settled: Settling,
    count: UnansweredCount,
    probe: Probe,
    list: Entity<List>,
}

impl TestList {
    fn new(cx: &mut TestAppContext) -> Self {
        Self::with(cx, Probe::new)
    }

    fn grouped(cx: &mut TestAppContext) -> Self {
        Self::with(cx, Probe::grouped)
    }

    fn with(
        cx: &mut TestAppContext,
        probe: impl FnOnce(&OwedAnswers) -> (Probe, BridgeListQueries<Row>),
    ) -> Self {
        let line = OwedAnswers::default();
        let settled = cx.update(|cx| Settling::install(cx, line.clone()));
        let (probe, queries) = probe(&line);
        let count = UnansweredCount::default();
        let list = cx.new(|_| {
            List::new(queries, count.clone(), |error| {
                panic!("The list cancellation failed with {error}")
            })
        });
        Self { line, settled, count, probe, list }
    }

    fn open(&self, cx: &mut TestAppContext) {
        self.list.update(cx, |list, cx| list.open(cx));
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settled.wait(cx, |_| self.count.value()).unwrap();
    }

    fn deliver_one(&self, cx: &TestAppContext) {
        cx.run_until_parked();
        assert!(self.line.hand_on_next());
        cx.run_until_parked();
    }

    fn show_rows(&self, start: usize, rows: Vec<Row>) {
        self.probe.rows().owe(Ok(ListViewDelivery {
            start,
            rows,
            top_row_moved_by: 0,
            beside: BesideRows::Nothing,
        }));
    }

    fn show_count(&self, rows: usize, items: usize) {
        self.probe.count().owe(Ok(LibraryListCount { rows, items, extra: () }));
    }
}

#[gpui::test]
fn load_initial_reads_top_and_count(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.show_count(30, 30);
    test.deliver_one(cx);
    test.list.read_with(cx, |list, _| {
        assert_eq!(list.count().unwrap().rows, 30);
        assert_eq!(list.row(0), None);
    });
    test.show_rows(0, vec!["a0000", "a0001", "a0002"]);
    test.settle(cx);
    assert_eq!(*test.probe.reads.borrow(), [(0, 0)]);
    test.list.update(cx, |list, _| {
        assert_eq!(list.row(0), Some(&"a0000"));
        drop(list.suspend());
        assert_eq!(list.count().unwrap().rows, 30);
    });
    test.settle(cx);
    assert!(test.line.snapshot().open_reads.is_empty());
}

#[gpui::test]
fn rows_before_count(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.show_rows(0, vec!["a0000"]);
    test.deliver_one(cx);
    test.list.read_with(cx, |list, _| {
        assert_eq!(list.row(0), Some(&"a0000"));
        assert!(list.count().is_none());
    });
    test.show_count(200, 200);
    test.settle(cx);
    test.list.read_with(cx, |list, _| assert_eq!(list.count().unwrap().rows, 200));
}

#[gpui::test]
fn count_failing_first_fails_the_first_read(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.show_rows(0, vec!["a0000"]);
    test.deliver_one(cx);
    let later_failures: Rc<RefCell<Vec<BridgeError>>> = Rc::default();
    let told = later_failures.clone();
    let _later_failures = cx.update(|cx| {
        cx.subscribe(&test.list, move |_, failure: &ListReadFailed, _| {
            told.borrow_mut().push(failure.0.clone());
        })
    });
    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "locked");
    test.probe.count().owe(Err(error.clone()));
    test.settle(cx);
    test.list.read_with(cx, |list, _| assert_eq!(list.initial_error(), Some(&error)));
    assert!(later_failures.borrow().is_empty());
}

#[gpui::test]
fn cancelled_first_read_is_not_a_failure(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.show_rows(0, vec!["a0000"]);
    test.probe.count().owe(Err(BridgeError::Cancelled));
    test.settle(cx);
    test.list.read_with(cx, |list, _| assert!(list.initial_error().is_none()));
}

#[gpui::test]
fn reopened_read_failure_keeps_rows(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.probe.deliver(vec!["a0000"], 10);
    test.settle(cx);
    test.open(cx);

    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "locked");
    test.probe.rows().owe(Err(error.clone()));
    test.deliver_one(cx);
    test.list.read_with(cx, |list, _| {
        assert_eq!(list.row(0), Some(&"a0000"));
        assert!(list.initial_error().is_none());
        assert_eq!(list.read_error(), Some(&error));
    });
}

#[gpui::test]
fn failed_read_answers_again(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.probe.deliver(vec!["a0000"], 1);
    test.settle(cx);
    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "locked");
    test.probe.rows().owe(Err(error.clone()));
    test.settle(cx);
    test.list.read_with(cx, |list, _| assert_eq!(list.read_error(), Some(&error)));

    test.show_rows(0, vec!["a0000"]);
    test.settle(cx);
    test.list.read_with(cx, |list, _| assert_eq!(list.read_error(), None));
}

#[gpui::test]
fn an_answered_read_leaves_another_reads_failure(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.probe.deliver(vec!["a0000"], 1);
    test.settle(cx);
    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "locked");
    test.probe.rows().owe(Err(error.clone()));
    test.settle(cx);
    let count_error = BridgeError::diagnostic(BridgeErrorCategory::Database, "busy");
    test.probe.count().owe(Err(count_error));
    test.settle(cx);

    test.show_count(1, 1);
    test.settle(cx);
    test.list.read_with(cx, |list, _| assert_eq!(list.read_error(), Some(&error)));
}

#[gpui::test]
fn reopen_drops_count(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.probe.deliver(vec!["a0000"], 200);
    test.settle(cx);
    test.open(cx);
    test.list.read_with(cx, |list, _| {
        assert!(list.count().is_none());
        assert_eq!(list.position_count(), 200);
    });
}

#[gpui::test]
fn distinct_item_count(cx: &mut TestAppContext) {
    let settled = cx.update(|cx| Settling::install(cx, OwedAnswers::default()));
    let count = UnansweredCount::default();
    let list = cx.new(|_| {
        let queries = BridgeListQueries::fixed(vec!["shared", "shared"], 1, (), None);
        List::new(queries, count.clone(), |error| panic!("{error}"))
    });
    list.update(cx, |list, cx| list.open(cx));
    settled.wait(cx, |_| count.value()).unwrap();
    list.read_with(cx, |list, _| {
        let count = list.count().unwrap();
        assert_eq!((count.rows, count.items), (2, 1));
        assert_eq!(list.row(0), Some(&"shared"));
        assert_eq!(list.row(1), Some(&"shared"));
    });
}

#[gpui::test]
fn replacing_list_opens_with_the_old_screen(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.probe.deliver(vec!["a0000"], 200);
    test.settle(cx);
    test.list.update(cx, |list, _| list.set_visible(30..43, None));

    let (replacement, queries) = Probe::new(&test.line);
    test.list.update(cx, |list, cx| list.replace(queries, cx));
    assert_eq!(*replacement.reads.borrow(), [(0, 12)]);
    test.list.read_with(cx, |list, _| assert_eq!(list.row(0), Some(&"a0000")));

    replacement.rows().owe(Ok(ListViewDelivery {
        start: 0,
        rows: vec!["new"],
        top_row_moved_by: 0,
        beside: BesideRows::Nothing,
    }));
    test.deliver_one(cx);
    test.list.read_with(cx, |list, _| {
        assert_eq!(list.row(0), Some(&"a0000"));
        assert_eq!(list.count().map(|count| count.rows), Some(200));
    });
    replacement.count().owe(Ok(LibraryListCount { rows: 1, items: 1, extra: () }));
    test.settle(cx);
    test.list.read_with(cx, |list, _| {
        assert_eq!(list.row(0), Some(&"new"));
        assert_eq!(list.count().map(|count| count.rows), Some(1));
    });
}

/// A list replaced before its first rows arrive has no rows of the old request to retain, so it
/// counts nothing until the new request's count arrives.
#[gpui::test]
fn replacing_a_list_with_no_rows_forgets_its_count(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.show_count(200, 200);
    test.deliver_one(cx);
    test.list.read_with(cx, |list, _| assert_eq!(list.position_count(), 200));

    let (replacement, queries) = Probe::new(&test.line);
    test.list.update(cx, |list, cx| list.replace(queries, cx));
    test.list.read_with(cx, |list, _| {
        assert_eq!(list.count().map(|count| count.rows), None);
        assert_eq!(list.position_count(), 0);
    });

    replacement.deliver(vec!["new"], 1);
    test.settle(cx);
    test.list.read_with(cx, |list, _| {
        assert_eq!(list.row(0), Some(&"new"));
        assert_eq!(list.position_count(), 1);
    });
}

#[gpui::test]
fn replacement_outlasts_a_view_failure(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.probe.deliver(vec!["a0000"], 1);
    test.settle(cx);
    let (replacement, queries) = Probe::new(&test.line);
    test.list.update(cx, |list, cx| list.replace(queries, cx));

    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "locked");
    replacement.count().owe(Ok(LibraryListCount { rows: 1, items: 1, extra: () }));
    test.deliver_one(cx);
    replacement.rows().owe(Err(error.clone()));
    test.deliver_one(cx);
    test.list.read_with(cx, |list, _| {
        assert!(list.initial_error().is_none());
        assert_eq!(list.replacement_error(), Some(&error));
        assert_eq!(list.row(0), Some(&"a0000"));
    });

    replacement.rows().owe(Ok(ListViewDelivery {
        start: 0,
        rows: vec!["new"],
        top_row_moved_by: 0,
        beside: BesideRows::Nothing,
    }));
    test.settle(cx);
    test.list.read_with(cx, |list, _| {
        assert_eq!(list.row(0), Some(&"new"));
        assert_eq!(list.replacement_error(), None);
    });
}

#[gpui::test]
fn replacement_outlasts_a_count_failure(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.probe.deliver(vec!["a0000"], 1);
    test.settle(cx);
    let (replacement, queries) = Probe::new(&test.line);
    test.list.update(cx, |list, cx| list.replace(queries, cx));

    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "locked");
    replacement.rows().owe(Ok(ListViewDelivery {
        start: 0,
        rows: vec!["new"],
        top_row_moved_by: 0,
        beside: BesideRows::Nothing,
    }));
    test.deliver_one(cx);
    replacement.count().owe(Err(error.clone()));
    test.deliver_one(cx);
    test.list.read_with(cx, |list, _| {
        assert!(list.initial_error().is_none());
        assert_eq!(list.replacement_error(), Some(&error));
        assert_eq!(list.row(0), Some(&"a0000"));
    });

    replacement.count().owe(Ok(LibraryListCount { rows: 1, items: 1, extra: () }));
    test.settle(cx);
    test.list.read_with(cx, |list, _| {
        assert_eq!(list.row(0), Some(&"new"));
        assert_eq!(list.replacement_error(), None);
    });
}

#[gpui::test]
fn replaced_view_draws_nothing(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.probe.deliver(vec!["a0000"], 200);
    test.settle(cx);
    test.show_rows(0, vec!["stale"]);
    cx.run_until_parked();
    assert!(test.line.hand_on_next());

    test.open(cx);
    test.probe.deliver(vec!["a0000"], 200);
    test.settle(cx);
    test.list.read_with(cx, |list, _| assert_eq!(list.row(0), Some(&"a0000")));
    assert_eq!(test.line.snapshot().open_reads.len(), 2);
}

#[gpui::test]
fn rows_are_the_last_value_only(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.probe.deliver(
        vec![
            "a0000", "a0001", "a0002", "a0003", "a0004", "a0005", "a0006", "a0007", "a0008",
            "a0009",
        ],
        30,
    );
    test.settle(cx);
    test.probe.deliver(vec!["a0000", "a0001", "a0002", "a0003", "a0004"], 5);
    test.settle(cx);
    test.list.read_with(cx, |list, _| {
        assert_eq!(list.position_count(), 5);
        assert_eq!(list.row(4), Some(&"a0004"));
        assert!(list.row(5).is_none());
    });
}

#[gpui::test]
fn load_initial_reads_held_positions(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.list.update(cx, |list, _| list.set_visible(30..35, None));
    test.open(cx);
    assert_eq!(*test.probe.reads.borrow(), [(30, 34)]);
    test.show_rows(30, vec!["a0030", "a0031", "a0032", "a0033", "a0034"]);
    test.show_count(40, 40);
    test.settle(cx);
    test.list.read_with(cx, |list, _| assert_eq!(list.row(34), Some(&"a0034")));
}

#[gpui::test]
fn first_hold_reports_a_screen(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.probe.deliver(vec!["a0000"], 200);
    test.settle(cx);
    test.list.update(cx, |list, _| list.set_visible(40..51, None));
    assert_eq!(*test.probe.reads.borrow(), [(0, 0), (40, 50)]);
}

#[gpui::test]
fn holds_started_together_are_reported_whole(cx: &mut TestAppContext) {
    let test = TestList::new(cx);
    test.open(cx);
    test.probe.deliver(vec!["a0000"], 200);
    test.settle(cx);
    test.list.update(cx, |list, _| {
        list.set_visible(0..13, None);
        list.set_visible(0..16, None);
    });
    assert_eq!(*test.probe.reads.borrow(), [(0, 0), (0, 12), (0, 15)]);
}

#[gpui::test]
fn failed_sections_first_fails_the_first_read(cx: &mut TestAppContext) {
    let test = TestList::grouped(cx);
    test.open(cx);
    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "locked");
    test.probe.sections().owe(Err(error.clone()));
    test.deliver_one(cx);
    test.show_count(3, 3);
    test.show_rows(0, vec!["a0000", "a0001", "a0002"]);
    test.settle(cx);
    test.list.read_with(cx, |list, _| {
        assert_eq!(list.initial_error(), Some(&error));
        assert!(!list.answers_the_request());
    });
}

#[gpui::test]
fn failed_sections_after_a_retry_leave_the_old_ones_unanswered(cx: &mut TestAppContext) {
    let test = TestList::grouped(cx);
    test.open(cx);
    test.probe.sections().owe(Ok(()));
    test.show_count(3, 3);
    test.show_rows(0, vec!["a0000", "a0001", "a0002"]);
    test.settle(cx);
    test.list.read_with(cx, |list, _| assert!(list.answers_the_request()));

    test.list.update(cx, |list, cx| list.retry(cx));
    let error = BridgeError::diagnostic(BridgeErrorCategory::Database, "locked");
    test.show_count(3, 3);
    test.show_rows(0, vec!["a0002", "a0001", "a0000"]);
    test.probe.sections().owe(Err(error.clone()));
    test.settle(cx);
    test.list.read_with(cx, |list, _| {
        assert_eq!(list.read_error(), Some(&error));
        assert!(!list.answers_the_request());
    });
}

#[gpui::test]
fn a_command_waiting_for_answers_counts_nothing(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settled = cx.update(|cx| Settling::install(cx, line.clone()));
    let (probe, queries) = Probe::new(&line);
    let count = UnansweredCount::default();
    let list = cx.new(|_| {
        List::new(queries, count.clone(), |error| {
            panic!("The list cancellation failed with {error}")
        })
    });
    list.update(cx, |list, cx| list.open(cx));

    let answers = list.read_with(cx, |list, _| list.wait_for_answers());
    let commands = UnansweredCount::default();
    let mut command = commands.command();
    let ended = Rc::new(RefCell::new(false));
    let record = ended.clone();
    cx.foreground_executor()
        .spawn(async move {
            command.run(answers).await;
            *record.borrow_mut() = true;
        })
        .detach();
    assert_eq!(commands.value(), 1);
    cx.run_until_parked();
    assert_eq!(commands.value(), 0);
    assert!(!*ended.borrow());

    probe.deliver(vec!["first"], 1);
    settled.wait(cx, |_| count.value()).unwrap();
    assert!(*ended.borrow());
    assert_eq!(commands.value(), 0);
}
