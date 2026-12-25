use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{BridgeKeptName, BridgePersonHead, RecordingBugReporter};
use bae_gpui_bae_kit_services::{DetailReader, PersonReads, PersonWrites};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakePeople, FakePeopleFixtures, OwedAnswers};
use bae_gpui_test_support::Settling;
use gpui::{AppContext, TestAppContext};

fn head(id: &str) -> BridgePersonHead {
    BridgePersonHead {
        person_id: id.into(),
        name: format!("Name of {id}"),
        picture: None,
        also_known_as: None,
        linked: Vec::new(),
        unlinked: Vec::new(),
    }
}

#[gpui::test]
async fn a_merge_updates_the_open_person_header(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let count = UnansweredCount::default();
    let first = head("person-1");
    let second = head("person-2");
    let mut fixtures = FakePeopleFixtures::default();
    fixtures.head.set(first.person_id.clone(), vec![Ok(Some(first.clone()))]);
    fixtures.editor.merge.set(
        (first.person_id.clone(), second.person_id.clone(), format!("{:?}", BridgeKeptName::Other)),
        vec![Ok(second.clone())],
    );
    let people = Arc::new(FakePeople::new(line, Arc::new(fixtures)));
    let read = cx.new(|_| DetailReader::<BridgePersonHead>::default());
    let head = Rc::new(RefCell::new(None));
    let shown = head.clone();
    read.update(cx, |read, cx| {
        read.show(
            first.person_id.clone(),
            |id| people.person_head(id.clone()),
            &count,
            cx,
            move |_, _, answer| {
                shown.replace(answer.unwrap());
            },
            |error| panic!("{error}"),
        )
        .unwrap();
    });
    settling.wait(cx, |_| count.value()).unwrap();
    assert_eq!(*head.borrow(), Some(first.clone()));

    let merge = cx.executor().spawn(people.merge_people(
        first.person_id,
        second.person_id.clone(),
        BridgeKeptName::Other,
    ));
    settling.wait(cx, |_| count.value()).unwrap();
    merge.await.unwrap();
    assert_eq!(*head.borrow(), Some(second));
}

#[gpui::test]
fn artist_search_rejects_unrelated_rows(cx: &mut TestAppContext) {
    use bae_gpui_bae_kit::{
        BridgeError, BridgePeopleList, BridgePeopleListRows, BridgePeopleListView,
    };
    use bae_gpui_bae_kit_store::ScreenSubscription;

    #[derive(Default)]
    struct Search {
        read: ScreenSubscription,
        error: Option<BridgeError>,
    }

    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let mut fixtures = FakePeopleFixtures::default();
    let text = "Quill".to_owned();
    let list = BridgePeopleList::ArtistSearch { text: text.clone() };
    fixtures.windows.set(
        (format!("{list:?}"), 0, 4),
        vec![Ok(BridgePeopleListView {
            start: 0,
            rows: BridgePeopleListRows::PersonMerge { rows: Vec::new() },
        })],
    );
    let people = Arc::new(FakePeople::new(line, Arc::new(fixtures)));
    let reporter = Arc::new(RecordingBugReporter::default());
    let query = people.artist_search(text, reporter.clone());
    let window = (query.view)(0, 4).unwrap();
    let count = UnansweredCount::default();
    let search = cx.new(|_| Search::default());
    search.update(cx, |search, cx| {
        search.read.start(
            window.values,
            &count,
            cx,
            |search, answer| search.error = Some(answer.unwrap_err()),
            |error| panic!("{error}"),
        );
    });
    settling.wait(cx, |_| count.value()).unwrap();
    search.read_with(cx, |search, _| {
        assert!(search
            .error
            .as_ref()
            .unwrap()
            .to_string()
            .contains("The read answered another list's rows or count"));
    });
    assert_eq!(
        reporter.reports(),
        [(
            "Read the artist search".to_owned(),
            "The read answered another list's rows or count".to_owned()
        )]
    );
}
