use std::{
    cell::RefCell,
    rc::Rc,
    sync::Arc,
    time::{Duration, SystemTime},
};

use bae_gpui_bae_kit::{
    strings::{DesktopTimeZone, HistoryWords, LocalePreferences, MessageBugs, Strings},
    BridgeDay, BridgeHistoryPlay, BridgeHistoryShown,
};
use bae_gpui_bae_kit_services::{
    BridgeListQueries, HistoryCountExtra, HistoryList, HistoryStore, LibraryListCount, ListAnchor,
    ListViewDelivery, ListViewQuery,
};
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use bae_gpui_fake_core::{fake_history_play, OwedAnswers, PullQueue};
use bae_gpui_test_support::Settling;
use gpui::{px, Entity, TestAppContext};

type HistoryCount = LibraryListCount<HistoryCountExtra>;

struct Reads {
    rows: Arc<PullQueue<ListViewDelivery<BridgeHistoryPlay>>>,
    count: Arc<PullQueue<HistoryCount>>,
}

struct Fixture {
    store: HistoryStore,
    list: Entity<HistoryList>,
    counts: UnansweredCount,
    settling: Settling,
    reads: Rc<RefCell<Vec<Reads>>>,
}

impl Fixture {
    fn new(cx: &TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let settling = cx.update(|cx| Settling::install(cx, line.clone()));
        let counts = UnansweredCount::default();
        let reads = Rc::new(RefCell::new(Vec::<Reads>::new()));
        let opened = reads.clone();
        let (store, list) = cx.update(|cx| {
            HistoryStore::new(
                move |_| {
                    let lines = line.clone();
                    let opened = opened.clone();
                    let count = Rc::new(RefCell::new(None));
                    let for_view = count.clone();
                    let for_count = line.clone();
                    BridgeListQueries {
                        count: Box::new(move || {
                            let source = PullQueue::new(&for_count, "history count");
                            *count.borrow_mut() = Some(source.clone());
                            Ok(PulledValues::map(source, std::convert::identity))
                        }),
                        view: Box::new(move |_| {
                            let rows = PullQueue::new(&lines, "history rows");
                            let count = for_view
                                .borrow_mut()
                                .take()
                                .expect("the list opens its count first");
                            opened.borrow_mut().push(Reads { rows: rows.clone(), count });
                            Ok(ListViewQuery {
                                set_marks: Box::new(|_| {}),
                                set_visible: Box::new(|_| {}),
                                values: PulledValues::map(rows, std::convert::identity),
                            })
                        }),
                        sections: None,
                    }
                },
                counts.clone(),
                |error| panic!("The history read could not close ({error})"),
                cx,
            )
        });
        Self { store, list, counts, settling, reads }
    }

    fn show(&mut self, member: Option<&str>, cx: &TestAppContext) {
        cx.update(|cx| self.store.show(member.map(str::to_owned), &self.list, cx));
    }

    fn owe_rows(&self, index: usize, id: &str, member: &str) {
        self.reads.borrow()[index].rows.owe(Ok(ListViewDelivery {
            start: 0,
            rows: vec![fake_history_play(id, member)],
            top_row_moved_by: 0,
            section_end: None,
            play: None,
            marked: Vec::new(),
            groups: Vec::new(),
        }));
    }

    fn owe_count(&self, index: usize, shown: BridgeHistoryShown) {
        self.reads.borrow()[index].count.owe(Ok(LibraryListCount {
            rows: 1,
            items: 1,
            extra: HistoryCountExtra { member: None, members: Vec::new(), shown },
        }));
    }

    fn settle(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.counts.value()).unwrap();
    }

    fn assert_shown(&self, id: &str, heading: BridgeHistoryShown, cx: &TestAppContext) {
        self.list.read_with(cx, |list, _| {
            assert_eq!(list.row(0).unwrap().id, id);
            assert_eq!(list.count().unwrap().extra.shown, heading);
        });
    }
}

#[gpui::test]
fn the_last_plays_stay_until_the_new_read_answers(cx: &mut TestAppContext) {
    let mut test = Fixture::new(cx);
    test.show(None, cx);
    test.owe_rows(0, "play-1", "Ana");
    test.owe_count(0, BridgeHistoryShown::Everyone);
    test.settle(cx);

    test.show(Some("Ben"), cx);
    test.assert_shown("play-1", BridgeHistoryShown::Everyone, cx);
    let ben = BridgeHistoryShown::Member { name: "Ben".into() };
    test.owe_count(1, ben.clone());
    test.owe_rows(1, "play-2", "Ben");
    test.settle(cx);
    test.assert_shown("play-2", ben.clone(), cx);

    cx.update(|cx| test.store.deactivate(&test.list, cx));
    test.assert_shown("play-2", ben.clone(), cx);
    test.show(Some("Ben"), cx);
    test.assert_shown("play-2", ben.clone(), cx);
    test.owe_count(2, ben);
    test.owe_rows(2, "play-2", "Ben");
    test.settle(cx);
}

#[gpui::test]
fn cancelled_filter_keeps_displayed_plays(cx: &mut TestAppContext) {
    let mut test = Fixture::new(cx);
    test.show(None, cx);
    test.owe_rows(0, "play-1", "Ana");
    test.owe_count(0, BridgeHistoryShown::Everyone);
    test.settle(cx);

    test.show(Some("Ben"), cx);
    cx.update(|cx| test.store.deactivate(&test.list, cx));
    test.owe_rows(1, "play-2", "Ben");
    test.owe_count(1, BridgeHistoryShown::Member { name: "Ben".into() });
    test.settle(cx);
    test.assert_shown("play-1", BridgeHistoryShown::Everyone, cx);
}

#[gpui::test]
fn plays_shown_again_forget_where_the_last_page_was(cx: &mut TestAppContext) {
    let mut test = Fixture::new(cx);
    test.show(None, cx);
    test.owe_rows(0, "play-1", "Ana");
    test.owe_count(0, BridgeHistoryShown::Everyone);
    test.settle(cx);
    let anchor = ListAnchor { position: 0, offset: px(0.) };
    cx.update(|cx| test.list.update(cx, |list, _| list.set_visible(0..1, Some(anchor))));

    cx.update(|cx| test.store.deactivate(&test.list, cx));
    test.show(None, cx);
    // A play that started while nothing showed the plays is above the one the
    // last page had at its top.
    test.reads.borrow()[1].rows.owe(Ok(ListViewDelivery {
        start: 0,
        rows: vec![fake_history_play("play-2", "Ana"), fake_history_play("play-1", "Ana")],
        top_row_moved_by: 0,
        section_end: None,
        play: None,
        marked: Vec::new(),
        groups: Vec::new(),
    }));
    test.owe_count(1, BridgeHistoryShown::Everyone);
    test.settle(cx);

    test.list.read_with(cx, |list, _| {
        assert_eq!(list.row(0).unwrap().id, "play-2");
        assert_eq!(list.anchor_position(), None);
    });
}

#[test]
fn day_headings() {
    let strings = Strings::new(
        LocalePreferences { languages: vec!["en-US".into()], ..Default::default() }.resolve(),
        MessageBugs::new(|error| panic!("{error}")),
    );
    let now = SystemTime::UNIX_EPOCH + Duration::from_millis(1_767_225_605_000);
    let day = |year, month, day| {
        HistoryWords::day(
            &BridgeDay { year, month, day },
            now,
            Some(&DesktopTimeZone::UTC),
            &strings,
        )
        .unwrap()
    };
    assert_eq!(day(2026, 1, 1), "Today");
    assert_eq!(day(2025, 12, 31), "Yesterday");
    assert!(day(2025, 12, 30).contains("Tuesday"));
}
