use std::{sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeArtistSearchResult, BridgeError, BridgeExistingPerson,
    BridgePeopleList, BridgePeopleListCount, BridgePeopleListRows, BridgePeopleListView,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{ArtistSearchResults, PersonReads};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::{FakePeople, FakePeopleFixtures, OwedAnswers};
use bae_gpui_test_support::Settling;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AppContext, Entity, TestAppContext};

struct Search {
    reader: Entity<ArtistSearchResults>,
    line: OwedAnswers,
    count: UnansweredCount,
    work: ViewWorkCounter,
    settling: Settling,
    people: Arc<FakePeople>,
}

impl Search {
    fn new(cx: &mut TestAppContext) -> Self {
        let line = OwedAnswers::default();
        let count = UnansweredCount::default();
        let (settling, work) =
            cx.update(|cx| (Settling::install(cx, line.clone()), ViewWorkCounter::install(cx)));
        let mut fixtures = FakePeopleFixtures::default();
        for (text, ids) in [
            ("Artist", &["artist-1", "artist-2"][..]),
            ("First", &["artist-1"][..]),
            ("Second", &["artist-2"][..]),
        ] {
            let key = format!("{:?}", BridgePeopleList::ArtistSearch { text: text.into() });
            let rows = ids.iter().map(|id| artist(id)).collect();
            let total = ids.len() as u64;
            fixtures.windows.set(
                (key.clone(), 0, 0),
                vec![Ok(BridgePeopleListView {
                    start: 0,
                    rows: BridgePeopleListRows::ArtistSearch { rows },
                    top_row_moved_by: 0,
                })],
            );
            fixtures.counts.set(key, vec![Ok(BridgePeopleListCount { rows: total, items: total })]);
        }
        let failure = format!("{:?}", BridgePeopleList::ArtistSearch { text: "Failure".into() });
        fixtures.windows.set(
            (failure.clone(), 0, 0),
            vec![Err(BridgeError::internal("The artist window failed"))],
        );
        fixtures.counts.set(failure, vec![Ok(BridgePeopleListCount { rows: 0, items: 0 })]);
        let people = Arc::new(FakePeople::new(line.clone(), Arc::new(fixtures)));
        let read = people.clone();
        let reader = cx.new(|_| {
            ArtistSearchResults::new(
                move |text| {
                    read.clone().artist_search(
                        text,
                        BugReports::new(Arc::new(RecordingBugReporter::default())),
                    )
                },
                count.clone(),
                |error| panic!("{error}"),
            )
        });
        Self { reader, line, count, work, settling, people }
    }

    fn type_text(&self, text: &str, cx: &mut TestAppContext) {
        self.reader.update(cx, |reader, cx| reader.search(text.into(), cx));
        cx.run_until_parked();
    }

    fn advance(cx: &TestAppContext, milliseconds: u64) {
        cx.executor().advance_clock(Duration::from_millis(milliseconds));
        cx.run_until_parked();
    }

    fn wait(&self, cx: &TestAppContext) {
        self.settling.wait(cx, |_| self.count.value()).unwrap();
        WorkBudget::discrete("Search for an artist without a window")
            .allow_draws(0, "The search reader has no window")
            .check(&self.work.take())
            .unwrap();
    }

    fn shown(&self, position: usize, cx: &TestAppContext) -> Option<String> {
        self.reader
            .read_with(cx, |reader, cx| Some(reader.row(position, cx)?.artist.person_id.clone()))
    }

    fn opened(&self) -> Vec<String> {
        self.line.arguments("subscribe_people_list_view")
    }
}

fn artist(id: &str) -> BridgeArtistSearchResult {
    BridgeArtistSearchResult {
        artist: BridgeExistingPerson {
            person_id: id.into(),
            name: "Artist Name".into(),
            sort_name: None,
            musicbrainz_artist_id: None,
            discogs_artist_id: None,
        },
        image: None,
        matched_other_name: None,
        says: None,
    }
}

#[gpui::test]
fn typed_text_shows_its_list(cx: &mut TestAppContext) {
    let search = Search::new(cx);
    search.type_text("Artist", cx);
    Search::advance(cx, 199);
    assert!(search.opened().is_empty());
    assert_eq!(search.shown(1, cx), None);
    Search::advance(cx, 1);
    search.wait(cx);
    assert_eq!(search.shown(1, cx).as_deref(), Some("artist-2"));
    search.reader.read_with(cx, |reader, cx| {
        assert_eq!(reader.stack_position_count(cx), Some(2));
    });
}

#[gpui::test]
fn rows_before_their_count_show_no_count(cx: &mut TestAppContext) {
    let search = Search::new(cx);
    search.line.hold("subscribe_people_list_count");
    search.reader.update(cx, |reader, cx| reader.show("First".into(), cx));
    cx.run_until_parked();
    while search.line.hand_on_next() {
        cx.run_until_parked();
    }
    assert_eq!(search.shown(0, cx).as_deref(), Some("artist-1"));
    search.reader.read_with(cx, |reader, cx| assert_eq!(reader.stack_position_count(cx), None));

    search.line.release("subscribe_people_list_count");
    search.wait(cx);
    search.reader.read_with(cx, |reader, cx| assert_eq!(reader.stack_position_count(cx), Some(1)));
}

#[gpui::test]
fn typing_again_opens_once(cx: &mut TestAppContext) {
    let search = Search::new(cx);
    search.type_text("Art", cx);
    Search::advance(cx, 199);
    search.type_text("Artist", cx);
    Search::advance(cx, 199);
    assert!(search.opened().is_empty());
    Search::advance(cx, 1);
    search.wait(cx);
    let opened = search.opened();
    assert_eq!(opened.len(), 1);
    assert!(opened[0].contains("\"Artist\""));
}

#[gpui::test]
fn each_text_is_its_own_list(cx: &mut TestAppContext) {
    let search = Search::new(cx);
    search.type_text("First", cx);
    Search::advance(cx, 200);
    search.wait(cx);
    assert_eq!(search.shown(0, cx).as_deref(), Some("artist-1"));
    search.type_text("Second", cx);
    Search::advance(cx, 199);
    assert_eq!(search.shown(0, cx).as_deref(), Some("artist-1"));
    Search::advance(cx, 1);
    search.wait(cx);
    assert_eq!(search.shown(0, cx).as_deref(), Some("artist-2"));
    assert_eq!(search.opened().len(), 2);
}

#[gpui::test]
fn failed_text_shows_its_failure(cx: &mut TestAppContext) {
    let search = Search::new(cx);
    search.type_text("First", cx);
    Search::advance(cx, 200);
    search.wait(cx);
    assert_eq!(search.shown(0, cx).as_deref(), Some("artist-1"));
    search.type_text("Failure", cx);
    Search::advance(cx, 200);
    search.wait(cx);
    assert_eq!(search.shown(0, cx), None);
    search.reader.read_with(cx, |reader, cx| {
        assert!(reader.error(cx).is_some());
    });
}

#[gpui::test]
fn opening_text_shows_at_once(cx: &mut TestAppContext) {
    let search = Search::new(cx);
    search.reader.update(cx, |reader, cx| reader.show("First".into(), cx));
    search.wait(cx);
    assert_eq!(search.shown(0, cx).as_deref(), Some("artist-1"));
}

#[gpui::test]
fn failure_ends_when_the_read_answers(cx: &mut TestAppContext) {
    let search = Search::new(cx);
    let list = format!("{:?}", BridgePeopleList::ArtistSearch { text: "First".into() });
    let rows = |id: &str| BridgePeopleListRows::ArtistSearch { rows: vec![artist(id)] };
    // A list with its whole rows given is one whose open window the test can answer.
    search.people.set_list(list.clone(), vec![Ok(rows("artist-1"))]);
    search.type_text("First", cx);
    Search::advance(cx, 200);
    search.wait(cx);
    assert_eq!(search.shown(0, cx).as_deref(), Some("artist-1"));

    search.people.answer_window(&list, Err(BridgeError::internal("The artist window failed")));
    search.wait(cx);
    search.reader.read_with(cx, |reader, cx| assert!(reader.error(cx).is_some()));

    search.people.answer_window(
        &list,
        Ok(BridgePeopleListView { start: 0, rows: rows("artist-2"), top_row_moved_by: 0 }),
    );
    search.wait(cx);
    search.reader.read_with(cx, |reader, cx| assert!(reader.error(cx).is_none()));
    assert_eq!(search.shown(0, cx).as_deref(), Some("artist-2"));
}

#[gpui::test]
fn replaced_lists_failure_goes(cx: &mut TestAppContext) {
    let search = Search::new(cx);
    let list = format!("{:?}", BridgePeopleList::ArtistSearch { text: "First".into() });
    let rows = BridgePeopleListRows::ArtistSearch { rows: vec![artist("artist-1")] };
    // A list with its whole rows given is one whose open window the test can answer.
    search.people.set_list(list.clone(), vec![Ok(rows)]);
    search.reader.update(cx, |reader, cx| reader.show("First".into(), cx));
    search.wait(cx);
    search.people.answer_window(&list, Err(BridgeError::internal("The artist window failed")));
    search.wait(cx);
    search.reader.read_with(cx, |reader, cx| assert!(reader.error(cx).is_some()));

    search.reader.update(cx, |reader, cx| reader.show("Second".into(), cx));
    search.wait(cx);

    search.reader.read_with(cx, |reader, cx| assert!(reader.error(cx).is_none()));
    assert_eq!(search.shown(0, cx).as_deref(), Some("artist-2"));
}
