use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeMergePerson, BridgeMergePreview, BridgeMergedPage, BridgePersonHead,
    BridgePersonSections, BridgePersonShownText, CancellableTaskSlot, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{
    answer_command, CommandAnswer, KeyedRead, PersonEditorReads, PersonReads, PersonSources,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{FakePeople, FakePeopleFixtures, OwedAnswers};
use bae_gpui_test_support::Settling;
use gpui::{App, AppContext, Context, TestAppContext};

struct PersonPage {
    sections: KeyedRead<(String, u64), BridgePersonSections>,
    text: KeyedRead<(String, String), BridgePersonShownText>,
}

impl PersonPage {
    fn new(cx: &mut App) -> Self {
        Self { sections: KeyedRead::new(cx), text: KeyedRead::new(cx) }
    }

    fn show(
        &mut self,
        people: &FakePeople,
        columns: u64,
        language: &str,
        count: &UnansweredCount,
        cx: &Context<Self>,
    ) {
        self.sections
            .show(
                ("person-1".into(), columns),
                |(id, columns)| people.person_sections(id.clone(), *columns),
                count,
                cx,
                |page| &mut page.sections,
                |_, error, _| panic!("{error}"),
                |error| panic!("{error}"),
            )
            .unwrap();
        self.text
            .show(
                ("person-1".into(), language.into()),
                |(id, language)| people.person_shown_text(id.clone(), language.clone()),
                count,
                cx,
                |page| &mut page.text,
                |_, error, _| panic!("{error}"),
                |error| panic!("{error}"),
            )
            .unwrap();
    }
}

#[gpui::test]
fn language_and_width_replace_independent_reads(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let count = UnansweredCount::default();
    let mut fixtures = FakePeopleFixtures::default();
    for width in [3, 4] {
        fixtures.sections.set(
            ("person-1".into(), width),
            vec![Ok(BridgePersonSections { sections: Vec::new() })],
        );
    }
    for language in ["en", "sv"] {
        fixtures.shown_text.set(
            ("person-1".into(), language.into()),
            vec![Ok(BridgePersonShownText { bio: None, links: None })],
        );
    }
    let people = FakePeople::new(line.clone(), Arc::new(fixtures));
    let page = cx.new(|cx| PersonPage::new(cx));

    page.update(cx, |page, cx| page.show(&people, 3, "en", &count, cx));
    settling.wait(cx, |_| count.value()).unwrap();
    page.update(cx, |page, cx| page.show(&people, 4, "en", &count, cx));
    settling.wait(cx, |_| count.value()).unwrap();
    assert_eq!(
        line.calls().iter().filter(|call| call.name == "subscribe_person_shown_text").count(),
        1
    );
    page.update(cx, |page, cx| page.show(&people, 4, "sv", &count, cx));
    settling.wait(cx, |_| count.value()).unwrap();
    assert_eq!(
        line.calls().iter().filter(|call| call.name == "subscribe_person_sections").count(),
        2
    );
    page.read_with(cx, |page, cx| {
        assert_eq!(page.sections.shown().read(cx).as_ref().unwrap().key.1, 4);
        assert_eq!(page.text.shown().read(cx).as_ref().unwrap().key.1, "sv");
    });
}

#[derive(Default)]
struct SourcePicture {
    read: CancellableTaskSlot,
    bytes: Option<Vec<u8>>,
}

impl SourcePicture {
    fn show(
        &mut self,
        people: Arc<FakePeople>,
        url: String,
        count: &UnansweredCount,
        cx: &Context<Self>,
    ) {
        self.read.replace(|| {
            answer_command(
                count,
                people.picture_bytes(url),
                cx,
                |picture, answer, _| match answer {
                    CommandAnswer::Returned(bytes) => picture.bytes = Some(bytes),
                    CommandAnswer::Failed(error) => panic!("{error}"),
                },
            )
        });
    }
}

#[gpui::test]
fn changing_source_picture_cancels_the_previous_request(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let count = UnansweredCount::default();
    let mut fixtures = FakePeopleFixtures::default();
    let first = "https://example.com/first";
    let second = "https://example.com/second";
    fixtures.editor.picture_bytes.set(first.into(), vec![Ok(vec![1])]);
    fixtures.editor.picture_bytes.set(second.into(), vec![Ok(vec![2])]);
    let people = Arc::new(FakePeople::new(line.clone(), Arc::new(fixtures)));
    let picture = cx.new(|_| SourcePicture::default());

    line.hold("source_picture_bytes");
    picture.update(cx, |picture, cx| picture.show(people.clone(), first.into(), &count, cx));
    cx.run_until_parked();
    assert_eq!(line.snapshot().pending_calls[0].arguments, first);
    picture.update(cx, |picture, cx| picture.show(people, second.into(), &count, cx));
    cx.run_until_parked();
    assert_eq!(line.snapshot().pending_calls.len(), 1);
    assert_eq!(line.snapshot().pending_calls[0].arguments, second);
    line.release("source_picture_bytes");
    settling.wait(cx, |_| count.value()).unwrap();
    picture.read_with(cx, |picture, _| assert_eq!(picture.bytes.as_deref(), Some(&[2][..])));
}

struct Merge {
    preview: KeyedRead<(String, String), Option<BridgeMergePreview>>,
}

impl Merge {
    fn new(cx: &mut App) -> Self {
        Self { preview: KeyedRead::new(cx) }
    }

    fn show(
        &mut self,
        people: &FakePeople,
        other: &str,
        count: &UnansweredCount,
        cx: &Context<Self>,
    ) {
        self.preview
            .show(
                ("person-1".into(), other.into()),
                |(id, other)| people.merge_preview(id.clone(), other.clone()),
                count,
                cx,
                |merge| &mut merge.preview,
                |_, error, _| panic!("{error}"),
                |error| panic!("{error}"),
            )
            .unwrap();
    }
}

fn merge_person(id: &str) -> BridgeMergePerson {
    BridgeMergePerson {
        head: BridgePersonHead {
            person_id: id.into(),
            name: format!("Name of {id}"),
            picture: None,
            also_known_as: None,
            linked: Vec::new(),
            unlinked: Vec::new(),
        },
        sections: Vec::new(),
    }
}

#[gpui::test]
fn replacing_a_merge_preview_uses_the_selected_pair(cx: &mut TestAppContext) {
    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let count = UnansweredCount::default();
    let mut fixtures = FakePeopleFixtures::default();
    for other in ["person-2", "person-3"] {
        fixtures.editor.preview.set(
            ("person-1".into(), other.into()),
            vec![Ok(Some(BridgeMergePreview {
                first: merge_person("person-1"),
                second: merge_person(other),
                merged: BridgeMergedPage { picture: None, sections: Vec::new() },
            }))],
        );
    }
    let people = FakePeople::new(line.clone(), Arc::new(fixtures));
    let merge = cx.new(|cx| Merge::new(cx));
    merge.update(cx, |merge, cx| merge.show(&people, "person-2", &count, cx));
    cx.run_until_parked();
    assert_eq!(line.snapshot().owed, 1);
    merge.update(cx, |merge, cx| merge.show(&people, "person-3", &count, cx));
    settling.wait(cx, |_| count.value()).unwrap();
    merge.read_with(cx, |merge, cx| {
        let preview = merge.preview.shown().read(cx).as_ref().unwrap();
        assert_eq!(preview.key.1, "person-3");
        assert_eq!(preview.value.as_ref().unwrap().second.head.person_id, "person-3");
    });
    assert_eq!(line.snapshot().open_reads.len(), 1);
}

#[gpui::test]
async fn a_merge_updates_the_open_person_header(cx: &mut TestAppContext) {
    use std::{cell::RefCell, rc::Rc};

    use bae_gpui_bae_kit::BridgeKeptName;
    use bae_gpui_bae_kit_services::{DetailReader, PersonWrites};

    let line = OwedAnswers::default();
    let settling = cx.update(|cx| Settling::install(cx, line.clone()));
    let count = UnansweredCount::default();
    let first = merge_person("person-1").head;
    let second = merge_person("person-2").head;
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
