use std::{
    collections::HashMap,
    sync::{Arc, Mutex},
};

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{
    KeyedDetailDelivery, KeyedDetailQuery, ListingWindow, PeopleLists, PeopleWindow,
    PersonEditorReads, PersonReads, PersonSources, PersonWrites, WorkPageReads, WorkPageValue,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::keyed_readers::KeyedReaders;
use crate::pull_queue::{keyed_read, DetailQueue};
use crate::{FakeAnswers, FakeWorkReads, OwedAnswers, PullQueue, RecordedCall};

#[derive(Default)]
pub struct FakePersonEditor {
    pub text: FakeAnswers<BridgePersonEditTextRequest, Option<BridgePersonEditText>>,
    pub pictures: FakeAnswers<String, BridgePersonPictures>,
    pub picture: FakeAnswers<(String, String), Option<BridgePersonPicture>>,
    pub kept: FakeAnswers<(String, String), bool>,
    pub preview: FakeAnswers<(String, String), Option<BridgeMergePreview>>,
    pub menus: FakeAnswers<(String, Option<String>), BridgePersonSourceMenus>,
    pub source_pictures: FakeAnswers<String, BridgePersonSourcePictures>,
    pub picture_bytes: FakeAnswers<String, Vec<u8>>,
    pub catalog_search: FakeAnswers<(BridgeLookupCatalog, String), BridgeCatalogSearchState>,
    pub catalog_people: FakeAnswers<String, BridgeCatalogPeopleState>,
    pub edit: FakeAnswers<String, BridgePersonHead>,
    pub keep_picture: FakeAnswers<(String, Vec<u8>), String>,
    pub set_main_picture: FakeAnswers<(String, String), ()>,
    pub remove_picture: FakeAnswers<(String, String), ()>,
    pub link_record: FakeAnswers<(String, BridgeLookupCatalog, String), BridgePersonHead>,
    pub keep_source_picture: FakeAnswers<(String, String), String>,
    pub merge: FakeAnswers<(String, String, String), BridgePersonHead>,
}

#[derive(Default)]
pub struct FakePeopleFixtures {
    pub head: FakeAnswers<String, Option<BridgePersonHead>>,
    /// The sections of a person's page whose lists what the catalogs list adds nothing to.
    pub sections: FakeAnswers<(String, u64), BridgePersonSections>,
    /// The listing of a page where the catalogs list more than the library holds.
    pub listings: FakeAnswers<(String, u64), BridgePersonListing>,
    /// The rows of a section's list that lists something the library lacks, by
    /// [`section_key`].
    pub listed: FakeAnswers<String, BridgePersonListingView>,
    pub shown_text: FakeAnswers<(String, String), BridgePersonShownText>,
    pub windows: FakeAnswers<(String, u64, u64), BridgePeopleListView>,
    pub counts: FakeAnswers<String, BridgePeopleListCount>,
    /// A section's whole rows, which answer its count and each window asked of it.
    pub lists: FakeAnswers<String, BridgePeopleListRows>,
    pub works: Option<Arc<[WorkPageValue]>>,
    pub editor: FakePersonEditor,
}

type HeadQueue = DetailQueue<String, BridgePersonHead>;
type EditTextReaders = KeyedReaders<
    BridgePersonEditTextRequest,
    KeyedDetailDelivery<BridgePersonEditTextRequest, BridgePersonEditText>,
>;

#[derive(Default)]
struct PersonHeads {
    changed: HashMap<String, BridgePersonHead>,
    reads: KeyedReaders<String, KeyedDetailDelivery<String, BridgePersonHead>>,
}

impl PersonHeads {
    /// What `person_id`'s head answers `read`, which hears its later changes.
    fn point(
        &mut self,
        person_id: &String,
        read: &Arc<HeadQueue>,
        fixture: &FakeAnswers<String, Option<BridgePersonHead>>,
    ) -> Result<Vec<Result<Option<BridgePersonHead>, BridgeError>>, BridgeError> {
        let answers = match self.changed.get(person_id) {
            Some(head) => vec![Ok(Some(head.clone()))],
            None => fixture.get("subscribe_person_head", person_id)?,
        };
        self.reads.point(person_id.clone(), read);
        Ok(answers)
    }

    fn publish(&mut self, person_id: String, head: BridgePersonHead) {
        let delivery =
            KeyedDetailDelivery { id: Some(person_id.clone()), value: Some(head.clone()) };
        self.reads.owe(&person_id, delivery);
        self.changed.insert(person_id, head);
    }
}

/// What the reads of a list whose whole rows the test gave answer, in order.
type ListAnswers = Vec<Result<BridgePeopleListRows, BridgeError>>;

pub struct FakePeople {
    line: OwedAnswers,
    pictures: Mutex<KeyedReaders<String, BridgePersonPictures>>,
    picture: Mutex<KeyedReaders<(String, String), Option<BridgePersonPicture>>>,
    kept: Mutex<KeyedReaders<(String, String), bool>>,
    previews: Mutex<KeyedReaders<(String, String), Option<BridgeMergePreview>>>,
    catalog_people: Mutex<KeyedReaders<String, BridgeCatalogPeopleState>>,
    /// The live reads of the source menus, by person and language.
    menus: Mutex<KeyedReaders<(String, Option<String>), BridgePersonSourceMenus>>,
    source_pictures: Mutex<KeyedReaders<String, BridgePersonSourcePictures>>,
    catalog_searches: Mutex<KeyedReaders<(BridgeLookupCatalog, String), BridgeCatalogSearchState>>,
    fixtures: Arc<FakePeopleFixtures>,
    works: FakeWorkReads,
    heads: Arc<Mutex<PersonHeads>>,
    /// The live reads of the person editor's text, by what each asks for.
    edit_texts: Arc<Mutex<EditTextReaders>>,
    edits: Mutex<Vec<BridgePersonEdit>>,
    /// What each person's next edits answer in place of the fixture's answer.
    edit_answers: Mutex<HashMap<String, Result<BridgePersonHead, BridgeError>>>,
    /// The live reads of the bio, links and Discogs page each person page shows, by person and
    /// language.
    shown_texts: Mutex<KeyedReaders<(String, String), BridgePersonShownText>>,
    /// The live reads of the person pages, by the person or the list they read.
    sections: Mutex<KeyedReaders<String, BridgePersonListing>>,
    windows: Mutex<KeyedReaders<String, BridgePeopleListView>>,
    counts: Mutex<KeyedReaders<String, BridgePeopleListCount>>,
    /// The lists whose rows a test changed from the fixtures'.
    changed_lists: Arc<Mutex<HashMap<String, ListAnswers>>>,
}

impl FakePeople {
    pub fn new(line: OwedAnswers, fixtures: Arc<FakePeopleFixtures>) -> Self {
        let works = FakeWorkReads::with_pages(line.clone(), fixtures.works.clone());
        Self {
            line,
            pictures: Mutex::default(),
            picture: Mutex::default(),
            kept: Mutex::default(),
            previews: Mutex::default(),
            catalog_people: Mutex::default(),
            menus: Mutex::default(),
            source_pictures: Mutex::default(),
            catalog_searches: Mutex::default(),
            shown_texts: Mutex::default(),
            fixtures,
            works,
            heads: Arc::default(),
            edit_texts: Arc::default(),
            edits: Mutex::default(),
            edit_answers: Mutex::default(),
            sections: Mutex::default(),
            windows: Mutex::default(),
            counts: Mutex::default(),
            changed_lists: Arc::default(),
        }
    }

    pub fn works(&self) -> &FakeWorkReads {
        &self.works
    }

    /// Answer the live reads of the person's kept pictures again, as a write that changed them
    /// does.
    pub fn answer_pictures(&self, person_id: &str, pictures: BridgePersonPictures) {
        self.pictures.lock().unwrap().owe(&person_id.to_owned(), pictures);
    }

    /// Answer the live reads of one kept picture again.
    pub fn answer_picture(
        &self,
        person_id: &str,
        picture_id: &str,
        picture: Option<BridgePersonPicture>,
    ) {
        let key = (person_id.to_owned(), picture_id.to_owned());
        self.picture.lock().unwrap().owe(&key, picture);
    }

    /// Answer the live reads of whether the library keeps the source picture at `url` again.
    pub fn answer_kept(&self, person_id: &str, url: &str, kept: bool) {
        self.kept.lock().unwrap().owe(&(person_id.to_owned(), url.to_owned()), kept);
    }

    /// The library holds `head` from now on, which each read of that person's head hears.
    pub fn answer_head(&self, head: BridgePersonHead) {
        self.heads.lock().unwrap().publish(head.person_id.clone(), head);
    }

    /// Answer the live reads of what the person's page shows in `language` again.
    pub fn answer_shown_text(&self, person_id: &str, language: &str, text: BridgePersonShownText) {
        let key = (person_id.to_owned(), language.to_owned());
        self.shown_texts.lock().unwrap().owe(&key, text);
    }

    /// Answer the live reads of the person editor's text for `request` again, as a write of the
    /// person elsewhere does.
    pub fn answer_edit_text(
        &self,
        request: BridgePersonEditTextRequest,
        text: BridgePersonEditText,
    ) {
        let delivery = KeyedDetailDelivery { id: Some(request.clone()), value: Some(text) };
        self.edit_texts.lock().unwrap().owe(&request, delivery);
    }

    /// Answer the live reads of the preview of a merge of the two again.
    pub fn answer_preview(
        &self,
        person_id: &str,
        other_id: &str,
        preview: Option<BridgeMergePreview>,
    ) {
        let key = (person_id.to_owned(), other_id.to_owned());
        self.previews.lock().unwrap().owe(&key, preview);
    }

    /// Answer the live reads of the catalogs' people who go by `name` again, as a write that
    /// linked one of their records does.
    pub fn answer_catalog_people(&self, name: &str, answer: BridgeCatalogPeopleState) {
        self.catalog_people.lock().unwrap().owe(&name.to_owned(), answer);
    }

    /// Answer the live reads of the source menus of `person_id` in `language` again, as a
    /// source's answer does.
    pub fn answer_source_menus(
        &self,
        person_id: &str,
        language: Option<&str>,
        menus: BridgePersonSourceMenus,
    ) {
        let key = (person_id.to_owned(), language.map(str::to_owned));
        self.menus.lock().unwrap().owe(&key, menus);
    }

    /// Answer the live reads of the pictures the sources give `person_id` again.
    pub fn answer_source_pictures(&self, person_id: &str, pictures: BridgePersonSourcePictures) {
        self.source_pictures.lock().unwrap().owe(&person_id.to_owned(), pictures);
    }

    /// Answer the live reads of `catalog`'s search for `name` again, as a new answer of the
    /// catalog does.
    pub fn answer_catalog_search(
        &self,
        catalog: BridgeLookupCatalog,
        name: &str,
        answer: BridgeCatalogSearchState,
    ) {
        self.catalog_searches.lock().unwrap().owe(&(catalog, name.to_owned()), answer);
    }

    /// Answer the edits of `person_id` with `answer` from now on.
    pub fn answer_edit(&self, person_id: &str, answer: Result<BridgePersonHead, BridgeError>) {
        self.edit_answers.lock().unwrap().insert(person_id.to_owned(), answer);
    }

    pub fn edits(&self) -> Vec<BridgePersonEdit> {
        self.edits.lock().unwrap().clone()
    }

    fn read<K: PartialEq + std::fmt::Debug, V: Clone + Send + 'static>(
        &self,
        name: &str,
        key: K,
        fixture: &FakeAnswers<K, V>,
    ) -> Result<Arc<PulledValues<V>>, BridgeError> {
        let read = self.queue(name, &key, fixture)?;
        Ok(PulledValues::map(read, std::convert::identity))
    }

    /// The buffer of one live read, owing the fixture's answers for `key`.
    fn queue<K: PartialEq + std::fmt::Debug, V: Clone + Send + 'static>(
        &self,
        name: &str,
        key: &K,
        fixture: &FakeAnswers<K, V>,
    ) -> Result<Arc<PullQueue<V>>, BridgeError> {
        self.queue_recording(RecordedCall::new(name, &format!("{key:?}")), key, fixture)
    }

    /// [`Self::queue`] for a read that words its key itself, in `request`.
    fn queue_recording<K: PartialEq + std::fmt::Debug, V: Clone + Send + 'static>(
        &self,
        request: RecordedCall,
        key: &K,
        fixture: &FakeAnswers<K, V>,
    ) -> Result<Arc<PullQueue<V>>, BridgeError> {
        let answers = fixture.get(&request.name, key);
        self.queue_answers(request, answers)
    }

    /// The buffer of one live read `request`, owing `answers`, or why it has none.
    fn queue_answers<V: Clone + Send + 'static>(
        &self,
        request: RecordedCall,
        answers: Result<Vec<Result<V, BridgeError>>, BridgeError>,
    ) -> Result<Arc<PullQueue<V>>, BridgeError> {
        let answers = match answers {
            Ok(answers) => answers,
            Err(error) => {
                self.line.record(&request)?;
                return Err(error);
            }
        };
        let read = PullQueue::subscribe(&self.line, request, true);
        for answer in answers {
            read.owe(answer);
        }
        Ok(read)
    }
}

impl FakePeople {
    /// The count of a list whose whole rows a test gives. As core's does, a person's *Works*
    /// section counts a work and its parts as one item.
    pub fn count_of(rows: &BridgePeopleListRows) -> BridgePeopleListCount {
        let (rows, items) = match rows {
            BridgePeopleListRows::Albums { count, .. }
            | BridgePeopleListRows::PersonMembers { count, .. } => {
                return BridgePeopleListCount { rows: *count, items: *count };
            }
            BridgePeopleListRows::PersonWorks { rows, .. } => {
                (rows.len(), rows.iter().filter(|row| !row.part).count())
            }
            BridgePeopleListRows::PersonMerge { rows } => (rows.len(), rows.len()),
            BridgePeopleListRows::ArtistSearch { rows } => (rows.len(), rows.len()),
            _ => panic!("a test gives whole rows only for a person's sections and the searches"),
        };
        BridgePeopleListCount { rows: rows as u64, items: items as u64 }
    }

    /// The library stops holding `person_id`, which each read of the head hears.
    pub fn remove_person(&self, person_id: &str) {
        let person_id = person_id.to_owned();
        let delivery = KeyedDetailDelivery { id: Some(person_id.clone()), value: None };
        let mut heads = self.heads.lock().unwrap();
        heads.changed.remove(&person_id);
        heads.reads.owe(&person_id, delivery);
    }

    /// The library's sections of `person_id` changed, which each read of them hears.
    pub fn answer_sections(&self, person_id: &str, sections: BridgePersonSections) {
        self.answer_listing(person_id, of_library(sections));
    }

    /// The listing of the page of `person_id` changed, which each read of it hears.
    pub fn answer_listing(&self, person_id: &str, listing: BridgePersonListing) {
        self.sections.lock().unwrap().owe(&person_id.to_owned(), listing);
    }

    /// The reads of the list of key `list` that start from now on, and the ranges its windows ask
    /// for from now on, answer `answers`.
    pub fn set_list(&self, list: String, answers: ListAnswers) {
        self.changed_lists.lock().unwrap().insert(list, answers);
    }

    /// Each live window of the list of key `list` hears `answer`.
    pub fn answer_window(&self, list: &str, answer: Result<BridgePeopleListView, BridgeError>) {
        self.windows.lock().unwrap().owe_answer(&list.to_owned(), answer);
    }

    /// Each live count of the list of key `list` hears `answer`.
    pub fn answer_count(&self, list: &str, answer: Result<BridgePeopleListCount, BridgeError>) {
        self.counts.lock().unwrap().owe_answer(&list.to_owned(), answer);
    }

    /// The whole rows of the list of key `list`, if the test gave them.
    fn whole_rows(&self, name: &str, list: &String) -> Option<ListAnswers> {
        let changed = self.changed_lists.lock().unwrap().get(list).cloned();
        changed.or_else(|| self.fixtures.lists.get(name, list).ok())
    }

    /// The window of a list whose whole rows the test gave.
    fn whole_window(
        &self,
        request: RecordedCall,
        list: String,
        whole: ListAnswers,
        first: u64,
        last: u64,
    ) -> Result<PeopleWindow, BridgeError> {
        let read = PullQueue::subscribe(&self.line, request, true);
        self.windows.lock().unwrap().point(list.clone(), &read);
        for answer in &whole {
            read.owe(answer.clone().map(|rows| slice(&rows, first, last)));
        }
        let (line, visible) = (self.line.clone(), read.clone());
        let changed = self.changed_lists.clone();
        let positions = Arc::new(Mutex::new((first, last)));
        let kept = positions.clone();
        let set_visible = Box::new(move |shown: BridgeRowsOnScreen| {
            let (first, last) = (shown.first, shown.last);
            if line.record(&report(&list, shown)).is_ok() {
                // Core sends no value for a report of the positions it has.
                if std::mem::replace(&mut *positions.lock().unwrap(), (first, last))
                    == (first, last)
                {
                    return;
                }
                let changed = changed.lock().unwrap().get(&list).cloned();
                for answer in changed.as_ref().unwrap_or(&whole) {
                    visible.owe(answer.clone().map(|rows| slice(&rows, first, last)));
                }
            }
        });
        // Core's view moves its positions with the row that the screen keeps.
        let values = PulledValues::map(read, move |view: BridgePeopleListView| {
            let mut positions = kept.lock().unwrap();
            *positions =
                Visible::new(positions.0, positions.1).moved_by(view.top_row_moved_by).ends();
            drop(positions);
            view
        });
        Ok(PeopleWindow { set_visible, values })
    }
}

/// The record of a report of the rows on screen of the list of key `list`, which says whether the
/// screen keeps its top row.
fn report(list: &str, shown: BridgeRowsOnScreen) -> RecordedCall {
    let keeps = if shown.keeps_top_row { ", keeps" } else { "" };
    let range = format!("{:?}{keeps}", (list, shown.first, shown.last));
    RecordedCall::new("people_list_view.set_visible", &range)
}

/// The positions `first` through `last` of a section's rows.
fn slice(rows: &BridgePeopleListRows, first: u64, last: u64) -> BridgePeopleListView {
    macro_rules! part {
        ($rows:ident, $variant:ident $(, $field:ident)*) => {{
            let start = usize::try_from(first).map_or($rows.len(), |first| first.min($rows.len()));
            let end = usize::try_from(last)
                .map_or($rows.len(), |last| last.saturating_add(1).min($rows.len()));
            let rows = $rows[start..end].to_vec();
            (start, BridgePeopleListRows::$variant { rows $(, $field: Clone::clone($field))* })
        }};
    }
    let (start, rows) = match rows {
        BridgePeopleListRows::Albums { rows, count } => part!(rows, Albums, count),
        BridgePeopleListRows::PersonWorks { rows, shown } => part!(rows, PersonWorks, shown),
        BridgePeopleListRows::PersonMembers { rows, count, discogs_pages } => {
            part!(rows, PersonMembers, count, discogs_pages)
        }
        BridgePeopleListRows::PersonMerge { rows } => part!(rows, PersonMerge),
        BridgePeopleListRows::ArtistSearch { rows } => part!(rows, ArtistSearch),
        _ => panic!("a test gives whole rows only for a person's sections and the searches"),
    };
    BridgePeopleListView { start: start as u64, rows, top_row_moved_by: 0 }
}

impl FakePeople {
    /// The window of the list of key `key`, asked for by the read `name`.
    fn window(
        &self,
        name: &str,
        key: String,
        rows: BridgeRowsOnScreen,
    ) -> Result<PeopleWindow, BridgeError> {
        let (first, last) = (rows.first, rows.last);
        let request = RecordedCall::new(name, &format!("{key}, {first}, {last}"));
        if let Some(whole) = self.whole_rows(name, &key) {
            return self.whole_window(request, key, whole, first, last);
        }
        let read =
            self.queue_recording(request, &(key.clone(), first, last), &self.fixtures.windows)?;
        let line = self.line.clone();
        let fixtures = self.fixtures.clone();
        let visible = read.clone();
        let set_visible = Box::new(move |shown: BridgeRowsOnScreen| {
            let range = (key.clone(), shown.first, shown.last);
            if line.record(&report(&key, shown)).is_ok() {
                match fixtures.windows.get("people_list_view.set_visible", &range) {
                    Ok(answers) => {
                        for answer in answers {
                            visible.owe(answer);
                        }
                    }
                    Err(error) => visible.owe(Err(error)),
                }
            }
        });
        Ok(PeopleWindow { set_visible, values: PulledValues::map(read, std::convert::identity) })
    }

    /// The count of the list of key `key`, asked for by the read `name`.
    fn count(
        &self,
        name: &str,
        key: String,
    ) -> Result<Arc<PulledValues<BridgePeopleListCount>>, BridgeError> {
        let Some(whole) = self.whole_rows(name, &key) else {
            return self.read(name, key, &self.fixtures.counts);
        };
        let read = PullQueue::subscribe(&self.line, RecordedCall::new(name, &key), true);
        self.counts.lock().unwrap().point(key, &read);
        for answer in whole {
            read.owe(answer.map(|rows| Self::count_of(&rows)));
        }
        Ok(PulledValues::map(read, std::convert::identity))
    }
}

impl PeopleLists for FakePeople {
    fn people_window(
        &self,
        list: BridgePeopleList,
        rows: BridgeRowsOnScreen,
    ) -> Result<PeopleWindow, BridgeError> {
        self.window("subscribe_people_list_view", format!("{list:?}"), rows)
    }

    fn people_count(
        &self,
        list: BridgePeopleList,
    ) -> Result<Arc<PulledValues<BridgePeopleListCount>>, BridgeError> {
        self.count("subscribe_people_list_count", format!("{list:?}"))
    }

    fn listing_window(
        &self,
        person_id: String,
        section: BridgeCataloguedSection,
        rows: BridgeRowsOnScreen,
    ) -> Result<ListingWindow, BridgeError> {
        let (name, key) = ("subscribe_person_listing_view", listing_key(&person_id, &section));
        if let Ok(answers) = self.fixtures.listed.get(name, &key) {
            let request = RecordedCall::new(name, &format!("{key}, {}, {}", rows.first, rows.last));
            let read = self.queue_answers(request, Ok(answers))?;
            let line = self.line.clone();
            let set_visible = Box::new(move |shown: BridgeRowsOnScreen| {
                // The window has every row, so a move owes nothing.
                drop(line.record(&report(&key, shown)));
            });
            let values = PulledValues::map(read, std::convert::identity);
            return Ok(ListingWindow { set_visible, values });
        }
        let window = self.window(name, key, rows)?;
        let values = PulledValues::map(window.values, listing_view);
        Ok(ListingWindow { set_visible: window.set_visible, values })
    }

    fn listing_count(
        &self,
        person_id: String,
        section: BridgeCataloguedSection,
    ) -> Result<Arc<PulledValues<BridgePeopleListCount>>, BridgeError> {
        let (name, key) = ("subscribe_person_listing_count", listing_key(&person_id, &section));
        if let Ok(answers) = self.fixtures.listed.get(name, &key) {
            let answers = answers.into_iter().map(|answer| answer.map(|view| listed_count(&view)));
            let read = self.queue_answers(RecordedCall::new(name, &key), Ok(answers.collect()))?;
            return Ok(PulledValues::map(read, std::convert::identity));
        }
        self.count(name, key)
    }
}

/// The count of a list that has the rows of `view`. A work's part is a row and no item of its
/// own.
fn listed_count(view: &BridgePersonListingView) -> BridgePeopleListCount {
    let (rows, parts) = match &view.rows {
        BridgeListedRows::Albums { rows, .. } => (rows.len(), 0),
        BridgeListedRows::Works { rows, .. } => {
            let parts = rows
                .iter()
                .filter(|row| matches!(row, BridgeListedWork::Credited { work } if work.part));
            (rows.len(), parts.count())
        }
    };
    BridgePeopleListCount { rows: rows as u64, items: (rows - parts) as u64 }
}

/// The rows of a window of a section's list that the catalogs add nothing to.
fn listing_view(view: BridgePeopleListView) -> BridgePersonListingView {
    let rows = match view.rows {
        BridgePeopleListRows::Albums { rows, count } => BridgeListedRows::Albums {
            rows: rows.into_iter().map(|album| BridgeListedAlbum::Held { album }).collect(),
            count,
            discogs_page: None,
        },
        BridgePeopleListRows::PersonWorks { rows, shown } => BridgeListedRows::Works {
            rows: rows.into_iter().map(|work| BridgeListedWork::Credited { work }).collect(),
            shown,
        },
        other => panic!("a section of albums or works has no rows {other:?}"),
    };
    BridgePersonListingView { start: view.start, rows, top_row_moved_by: view.top_row_moved_by }
}

/// The listing of a page whose lists the catalogs add nothing to, each saved whole.
fn of_library(sections: BridgePersonSections) -> BridgePersonListing {
    let sections = sections
        .sections
        .into_iter()
        .map(|section| BridgeListedSection {
            kind: section.kind,
            count: section.count,
            held: section.count,
            shown: section.shown,
            most: section.most,
            shows_see_all: section.shows_see_all,
            discogs_page: None,
        })
        .collect();
    BridgePersonListing { sections, notice: None }
}

/// The key of the list of one section of the page of `person_id` with what the catalogs list.
fn listing_key(person_id: &str, section: &BridgeCataloguedSection) -> String {
    format!("listing of {person_id}, {section:?}")
}

/// The key of the list of the section `kind` of the page of `person_id`, by which a test gives
/// its rows.
pub fn section_key(person_id: &str, kind: &BridgePersonSectionKind) -> String {
    let section = match kind {
        BridgePersonSectionKind::Albums => BridgeCataloguedSection::Albums,
        BridgePersonSectionKind::Works => BridgeCataloguedSection::Works,
        BridgePersonSectionKind::Role { role, .. } => {
            BridgeCataloguedSection::Role { role: role.clone() }
        }
        BridgePersonSectionKind::Members | BridgePersonSectionKind::MemberOf => {
            let list = BridgePeopleList::PersonSection {
                person_id: person_id.into(),
                section: kind.clone(),
            };
            return format!("{list:?}");
        }
    };
    listing_key(person_id, &section)
}

/// A person's page that the app says is open, which the call log hears close.
struct FakeOpenPersonPage {
    line: OwedAnswers,
    person_id: String,
}

impl Drop for FakeOpenPersonPage {
    fn drop(&mut self) {
        self.line.record_release("close_person_page", &self.person_id);
    }
}

impl PersonReads for FakePeople {
    fn open_person_page(&self, id: String) -> Box<dyn Send> {
        self.line.record_infallible_with("open_person_page", &id);
        Box::new(FakeOpenPersonPage { line: self.line.clone(), person_id: id })
    }

    fn person_head(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgePersonHead>, BridgeError> {
        let heads = self.heads.clone();
        let fixtures = self.fixtures.clone();
        let (query, _) = keyed_read(&self.line, "subscribe_person_head", id, move |id, read| {
            heads.lock().unwrap().point(id, read, &fixtures.head)
        })?;
        Ok(query)
    }

    fn person_listing(
        &self,
        id: String,
        tiles_per_row: u64,
    ) -> Result<Arc<PulledValues<BridgePersonListing>>, BridgeError> {
        let (name, key) = ("subscribe_person_listing", (id.clone(), tiles_per_row));
        let answers = self.fixtures.listings.get(name, &key).or_else(|_| {
            let sections = self.fixtures.sections.get(name, &key)?;
            Ok(sections.into_iter().map(|answer| answer.map(of_library)).collect())
        });
        let request = RecordedCall::new(name, &format!("{key:?}"));
        let read = self.queue_answers(request, answers)?;
        self.sections.lock().unwrap().point(id, &read);
        Ok(PulledValues::map(read, std::convert::identity))
    }

    fn person_shown_text(
        &self,
        id: String,
        language: String,
    ) -> Result<Arc<PulledValues<BridgePersonShownText>>, BridgeError> {
        let (name, key) = ("subscribe_person_shown_text", (id, language));
        let read = self.queue(name, &key, &self.fixtures.shown_text)?;
        self.shown_texts.lock().unwrap().point(key, &read);
        Ok(PulledValues::map(read, std::convert::identity))
    }
}

impl PersonEditorReads for FakePeople {
    fn person_edit_text(
        &self,
        request: BridgePersonEditTextRequest,
    ) -> Result<KeyedDetailQuery<BridgePersonEditTextRequest, BridgePersonEditText>, BridgeError>
    {
        let fixtures = self.fixtures.clone();
        let readers = self.edit_texts.clone();
        let name = "subscribe_person_edit_text";
        let (query, _) = keyed_read(&self.line, name, request, move |request, read| {
            let answers = fixtures.editor.text.get(name, request)?;
            readers.lock().unwrap().point(request.clone(), read);
            Ok(answers)
        })?;
        Ok(query)
    }

    fn person_pictures(
        &self,
        person_id: String,
    ) -> Result<Arc<PulledValues<BridgePersonPictures>>, BridgeError> {
        let name = "subscribe_person_pictures";
        let read = self.queue(name, &person_id, &self.fixtures.editor.pictures)?;
        self.pictures.lock().unwrap().point(person_id, &read);
        Ok(PulledValues::map(read, std::convert::identity))
    }

    fn person_picture(
        &self,
        person_id: String,
        picture_id: String,
    ) -> Result<Arc<PulledValues<Option<BridgePersonPicture>>>, BridgeError> {
        let name = "subscribe_person_picture";
        let key = (person_id, picture_id);
        let read = self.queue(name, &key, &self.fixtures.editor.picture)?;
        self.picture.lock().unwrap().point(key, &read);
        Ok(PulledValues::map(read, std::convert::identity))
    }

    fn source_picture_kept(
        &self,
        person_id: String,
        url: String,
    ) -> Result<Arc<PulledValues<bool>>, BridgeError> {
        let name = "subscribe_source_picture_kept";
        let key = (person_id, url);
        let read = self.queue(name, &key, &self.fixtures.editor.kept)?;
        self.kept.lock().unwrap().point(key, &read);
        Ok(PulledValues::map(read, std::convert::identity))
    }

    fn merge_preview(
        &self,
        person_id: String,
        other_id: String,
    ) -> Result<Arc<PulledValues<Option<BridgeMergePreview>>>, BridgeError> {
        let name = "subscribe_merge_preview";
        let key = (person_id, other_id);
        let read = self.queue(name, &key, &self.fixtures.editor.preview)?;
        self.previews.lock().unwrap().point(key, &read);
        Ok(PulledValues::map(read, std::convert::identity))
    }
}

impl PersonSources for FakePeople {
    async fn source_menus(
        self: Arc<Self>,
        person_id: String,
        language: Option<String>,
    ) -> Result<Arc<PulledValues<BridgePersonSourceMenus>>, BridgeError> {
        let key = (person_id, language);
        let call = "subscribe_source_menus";
        self.line
            .open_read(call, &format!("{key:?}"), || {
                let read = self.queue(call, &key, &self.fixtures.editor.menus)?;
                self.menus.lock().unwrap().point(key, &read);
                Ok(PulledValues::map(read, std::convert::identity))
            })
            .await
    }

    async fn source_pictures(
        self: Arc<Self>,
        person_id: String,
    ) -> Result<Arc<PulledValues<BridgePersonSourcePictures>>, BridgeError> {
        let key = person_id;
        let call = "subscribe_source_pictures";
        self.line
            .open_read(call, &format!("{key:?}"), || {
                let read = self.queue(call, &key, &self.fixtures.editor.source_pictures)?;
                self.source_pictures.lock().unwrap().point(key, &read);
                Ok(PulledValues::map(read, std::convert::identity))
            })
            .await
    }

    async fn catalog_artist_search(
        self: Arc<Self>,
        catalog: BridgeLookupCatalog,
        name: String,
    ) -> Result<Arc<PulledValues<BridgeCatalogSearchState>>, BridgeError> {
        let key = (catalog, name);
        let call = "subscribe_catalog_artist_search";
        self.line
            .open_read(call, &format!("{key:?}"), || {
                let read = self.queue(call, &key, &self.fixtures.editor.catalog_search)?;
                self.catalog_searches.lock().unwrap().point(key, &read);
                Ok(PulledValues::map(read, std::convert::identity))
            })
            .await
    }

    async fn catalog_people(
        self: Arc<Self>,
        name: String,
    ) -> Result<Arc<PulledValues<BridgeCatalogPeopleState>>, BridgeError> {
        let key = name;
        let call = "subscribe_catalog_people";
        self.line
            .open_read(call, &format!("{key:?}"), || {
                let read = self.queue(call, &key, &self.fixtures.editor.catalog_people)?;
                self.catalog_people.lock().unwrap().point(key, &read);
                Ok(PulledValues::map(read, std::convert::identity))
            })
            .await
    }

    async fn picture_bytes(self: Arc<Self>, url: String) -> Result<Vec<u8>, BridgeError> {
        self.line
            .image("source_picture_bytes", &url, || {
                single_answer(&self.fixtures.editor.picture_bytes, "source_picture_bytes", &url)
            })
            .await
    }
}

impl PersonWrites for FakePeople {
    async fn edit_person(
        self: Arc<Self>,
        person_id: String,
        edit: BridgePersonEdit,
    ) -> Result<(), BridgeError> {
        let key = person_id;
        let call = "edit_person";
        self.line
            .write(call, &format!("{key:?}"), || {
                self.edits.lock().unwrap().push(edit);
                let answer = self.edit_answers.lock().unwrap().get(&key).cloned();
                let head = match answer {
                    Some(answer) => answer?,
                    None => single_answer(&self.fixtures.editor.edit, call, &key)?,
                };
                self.heads.lock().unwrap().publish(key, head);
                Ok(())
            })
            .await
    }

    async fn keep_person_picture(
        self: Arc<Self>,
        person_id: String,
        bytes: Vec<u8>,
    ) -> Result<String, BridgeError> {
        let key = (person_id, bytes);
        let call = "keep_person_picture";
        self.line
            .write(call, &format!("{key:?}"), || {
                single_answer(&self.fixtures.editor.keep_picture, call, &key)
            })
            .await
    }

    async fn set_main_person_picture(
        self: Arc<Self>,
        person_id: String,
        picture_id: String,
    ) -> Result<(), BridgeError> {
        let key = (person_id, picture_id);
        let call = "set_main_person_picture";
        self.line
            .write(call, &format!("{key:?}"), || {
                single_answer(&self.fixtures.editor.set_main_picture, call, &key)
            })
            .await
    }

    async fn remove_person_picture(
        self: Arc<Self>,
        person_id: String,
        picture_id: String,
    ) -> Result<(), BridgeError> {
        let key = (person_id, picture_id);
        let call = "remove_person_picture";
        self.line
            .write(call, &format!("{key:?}"), || {
                single_answer(&self.fixtures.editor.remove_picture, call, &key)
            })
            .await
    }

    async fn link_person_catalog_record(
        self: Arc<Self>,
        person_id: String,
        catalog: BridgeLookupCatalog,
        record_id: String,
    ) -> Result<(), BridgeError> {
        let key = (person_id, catalog, record_id);
        let call = "link_person_catalog_record";
        self.line
            .write(call, &format!("{key:?}"), || {
                let head = single_answer(&self.fixtures.editor.link_record, call, &key)?;
                self.heads.lock().unwrap().publish(key.0, head);
                Ok(())
            })
            .await
    }

    async fn keep_person_source_picture(
        self: Arc<Self>,
        person_id: String,
        url: String,
    ) -> Result<String, BridgeError> {
        let key = (person_id, url);
        let call = "keep_person_source_picture";
        self.line
            .write(call, &format!("{key:?}"), || {
                single_answer(&self.fixtures.editor.keep_source_picture, call, &key)
            })
            .await
    }

    async fn merge_people(
        self: Arc<Self>,
        person_id: String,
        other_id: String,
        kept: BridgeKeptName,
    ) -> Result<(), BridgeError> {
        let key = (person_id, other_id, format!("{kept:?}"));
        let call = "merge_people";
        self.line
            .write(call, &format!("{key:?}"), || {
                let head = single_answer(&self.fixtures.editor.merge, call, &key)?;
                self.heads.lock().unwrap().publish(key.0, head);
                Ok(())
            })
            .await
    }
}

fn single_answer<K: PartialEq + std::fmt::Debug, V: Clone>(
    fixture: &FakeAnswers<K, V>,
    name: &str,
    key: &K,
) -> Result<V, BridgeError> {
    let answers = fixture.get(name, key)?;
    let [answer] = answers.as_slice() else {
        return Err(BridgeError::internal(format!(
            "The test must supply one answer for {name}({key:?})"
        )));
    };
    answer.clone()
}

impl WorkPageReads for FakePeople {
    fn subscribe_work_head(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgeWorkSummary>, BridgeError> {
        self.works.subscribe_work_head(id)
    }

    fn subscribe_work_parts(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, Vec<BridgeWorkSummary>>, BridgeError> {
        self.works.subscribe_work_parts(id)
    }

    fn subscribe_work_releases(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, Vec<BridgeWorkReleaseSummary>>, BridgeError> {
        self.works.subscribe_work_releases(id)
    }

    fn subscribe_work_tracks(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, Vec<BridgeTrackRow>>, BridgeError> {
        self.works.subscribe_work_tracks(id)
    }

    fn subscribe_work_sections(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgeWorkSections>, BridgeError> {
        self.works.subscribe_work_sections(id)
    }
}
