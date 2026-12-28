//! The lists of a person's page and of the searches, and what their live windows and counts
//! answer.

use std::{
    collections::HashMap,
    ops::Range,
    sync::{Arc, Mutex},
};

use bae_gpui_bae_kit::*;
use bae_gpui_bae_kit_services::{ListWindow, ListingWindow, PeopleLists, PeopleWindow};
use bae_gpui_bae_kit_store::PulledValues;

use super::{FakePeople, FakePeopleFixtures};
use crate::keyed_readers::KeyedReaders;
use crate::{FakeAnswers, OwedAnswers, PullQueue, RecordedCall};

/// What the reads of a list whose whole rows the test gave answer, in order.
type Answers<R> = Vec<Result<R, BridgeError>>;

/// The whole rows of a list of a person's members or of a search.
pub(super) type ListAnswers = Answers<BridgePeopleListRows>;

/// The whole rows of a list, in the type that its window's read answers.
pub trait WholeRows: Clone + Send + 'static {
    /// What a window of the list answers.
    type View: Clone + Send + 'static;

    /// The window of the positions `first` through `last` of the rows.
    fn window(&self, first: u64, last: u64) -> Self::View;

    /// How many rows further down `view` says its screen's top row moved.
    fn top_row_moved_by(view: &Self::View) -> i64;

    /// The window that has all the rows, and says its screen's top row moved `top_row_moved_by`
    /// rows further down.
    fn whole_view(self, top_row_moved_by: i64) -> Self::View;

    /// The count of a list that has these rows. As core's does, a person's *Works* section counts
    /// a work and its parts as one item.
    fn count(&self) -> BridgePeopleListCount;

    /// Where a test gives the lists of this type of rows.
    fn given(fixtures: &mut FakePeopleFixtures) -> &mut FakeAnswers<String, Self>;

    /// The lists of this type of rows that a test changes and answers.
    fn lists(people: &FakePeople) -> &Lists<Self>;

    /// Whether the read of a section's list from `source` answers rows of this type.
    fn answers(source: &PersonSectionSource) -> bool;
}

/// The lists of one type of rows: what a test changed them to, and their live windows.
pub struct Lists<R: WholeRows> {
    /// The lists whose rows a test changed from the fixtures'.
    changed: Arc<Mutex<HashMap<String, Answers<R>>>>,
    windows: Mutex<KeyedReaders<String, R::View>>,
}

impl<R: WholeRows> Default for Lists<R> {
    fn default() -> Self {
        Self { changed: Arc::default(), windows: Mutex::default() }
    }
}

impl<R: WholeRows> Lists<R> {
    /// The rows of the list of key `list`, asked for by the read `name`: what a test changed
    /// them to, or else what `fixture` gives.
    fn rows(
        &self,
        name: &str,
        list: &String,
        fixture: &FakeAnswers<String, R>,
    ) -> Result<Answers<R>, BridgeError> {
        match self.changed.lock().unwrap().get(list) {
            Some(changed) => Ok(changed.clone()),
            None => fixture.get(name, list),
        }
    }

    fn set(&self, list: String, answers: Answers<R>) {
        self.changed.lock().unwrap().insert(list, answers);
    }

    fn answer_window(&self, list: &str, answer: Result<R::View, BridgeError>) {
        self.windows.lock().unwrap().owe_answer(&list.to_owned(), answer);
    }

    /// A window of the rows `shown` of the list of key `list`, whose whole rows are `whole`.
    fn open(
        &self,
        line: &OwedAnswers,
        request: RecordedCall,
        list: String,
        whole: Answers<R>,
        shown: BridgeRowsOnScreen,
    ) -> ListWindow<R::View> {
        let (first, last) = (shown.first, shown.last);
        let read = PullQueue::subscribe(line, request, true);
        self.windows.lock().unwrap().point(list.clone(), &read);
        for answer in &whole {
            read.owe(answer.clone().map(|rows| rows.window(first, last)));
        }
        let (line, visible) = (line.clone(), read.clone());
        let changed = self.changed.clone();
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
                    visible.owe(answer.clone().map(|rows| rows.window(first, last)));
                }
            }
        });
        // Core's view moves its positions with the row that the screen keeps.
        let values = PulledValues::map(read, move |view: R::View| {
            let mut positions = kept.lock().unwrap();
            *positions =
                Visible::new(positions.0, positions.1).moved_by(R::top_row_moved_by(&view)).ends();
            drop(positions);
            view
        });
        ListWindow { set_visible, values }
    }
}

/// The record of a report of the rows on screen of the list of key `list`, which says whether the
/// screen keeps its top row.
fn report(list: &str, shown: BridgeRowsOnScreen) -> RecordedCall {
    let keeps = if shown.keeps_top_row { ", keeps" } else { "" };
    let range = format!("{:?}{keeps}", (list, shown.first, shown.last));
    RecordedCall::new("people_list_view.set_visible", &range)
}

/// The indices in `len` rows of the positions `first` through `last`.
fn positions(len: usize, first: u64, last: u64) -> Range<usize> {
    let start = usize::try_from(first).map_or(len, |first| first.min(len));
    let end = usize::try_from(last).map_or(len, |last| last.saturating_add(1).min(len));
    start..end
}

impl WholeRows for BridgePeopleListRows {
    type View = BridgePeopleListView;

    fn window(&self, first: u64, last: u64) -> BridgePeopleListView {
        macro_rules! part {
            ($rows:ident, $variant:ident $(, $field:ident)*) => {{
                let shown = positions($rows.len(), first, last);
                let start = shown.start;
                let rows = $rows[shown].to_vec();
                (start, Self::$variant { rows $(, $field: Clone::clone($field))* })
            }};
        }
        let (start, rows) = match self {
            Self::PersonMembers { rows, count, discogs_pages } => {
                part!(rows, PersonMembers, count, discogs_pages)
            }
            Self::PersonMerge { rows } => part!(rows, PersonMerge),
            Self::ArtistSearch { rows } => part!(rows, ArtistSearch),
            _ => panic!("a test gives whole rows only for a person's members and the searches"),
        };
        BridgePeopleListView { start: start as u64, rows, top_row_moved_by: 0 }
    }

    fn top_row_moved_by(view: &BridgePeopleListView) -> i64 {
        view.top_row_moved_by
    }

    fn whole_view(self, top_row_moved_by: i64) -> BridgePeopleListView {
        BridgePeopleListView { start: 0, rows: self, top_row_moved_by }
    }

    fn count(&self) -> BridgePeopleListCount {
        let rows = match self {
            Self::PersonMembers { count, .. } => *count,
            Self::PersonMerge { rows } => rows.len() as u64,
            Self::ArtistSearch { rows } => rows.len() as u64,
            _ => panic!("a test gives whole rows only for a person's members and the searches"),
        };
        BridgePeopleListCount { rows, items: rows }
    }

    fn given(fixtures: &mut FakePeopleFixtures) -> &mut FakeAnswers<String, Self> {
        &mut fixtures.lists
    }

    fn lists(people: &FakePeople) -> &Lists<Self> {
        &people.lists
    }

    fn answers(source: &PersonSectionSource) -> bool {
        matches!(source, PersonSectionSource::Membership(_))
    }
}

impl WholeRows for BridgeListedRows {
    type View = BridgePersonListingView;

    fn window(&self, first: u64, last: u64) -> BridgePersonListingView {
        let (start, rows) = match self {
            Self::Albums { rows, count, discogs_page } => {
                let shown = positions(rows.len(), first, last);
                let (start, rows) = (shown.start, rows[shown].to_vec());
                let discogs_page = discogs_page.clone();
                (start, Self::Albums { rows, count: *count, discogs_page })
            }
            Self::Works { rows, shown } => {
                let part = positions(rows.len(), first, last);
                (part.start, Self::Works { rows: rows[part].to_vec(), shown: *shown })
            }
        };
        BridgePersonListingView { start: start as u64, rows, top_row_moved_by: 0 }
    }

    fn top_row_moved_by(view: &BridgePersonListingView) -> i64 {
        view.top_row_moved_by
    }

    fn whole_view(self, top_row_moved_by: i64) -> BridgePersonListingView {
        BridgePersonListingView { start: 0, rows: self, top_row_moved_by }
    }

    /// A work's part is a row and no item of its own.
    fn count(&self) -> BridgePeopleListCount {
        match self {
            Self::Albums { count, .. } => BridgePeopleListCount { rows: *count, items: *count },
            Self::Works { rows, .. } => {
                let parts = rows
                    .iter()
                    .filter(|row| matches!(row, BridgeListedWork::Credited { work } if work.part));
                let (rows, parts) = (rows.len() as u64, parts.count() as u64);
                BridgePeopleListCount { rows, items: rows - parts }
            }
        }
    }

    fn given(fixtures: &mut FakePeopleFixtures) -> &mut FakeAnswers<String, Self> {
        &mut fixtures.listed
    }

    fn lists(people: &FakePeople) -> &Lists<Self> {
        &people.listed
    }

    fn answers(source: &PersonSectionSource) -> bool {
        matches!(source, PersonSectionSource::Catalogued(_))
    }
}

/// The key of the list of one section of the page of `person_id` with what the catalogs list.
fn listing_key(person_id: &str, section: &BridgeCataloguedSection) -> String {
    format!("listing of {person_id}, {section:?}")
}

/// The key of the list of the section `kind` of the page of `person_id`, by which a test gives
/// its rows.
pub fn section_key(person_id: &str, kind: &BridgePersonSectionKind) -> String {
    match person_section_source(kind) {
        PersonSectionSource::Catalogued(section) => listing_key(person_id, &section),
        PersonSectionSource::Membership(section) => {
            let list = BridgePeopleList::PersonSection { person_id: person_id.into(), section };
            format!("{list:?}")
        }
    }
}

/// The key of the list of the people that the merge sheet of `person_id` finds for `text`, by
/// which a test gives its rows.
pub fn merge_finder_key(person_id: &str, text: &str) -> String {
    let list = BridgePeopleList::PersonMerge { person_id: person_id.into(), text: text.into() };
    format!("{list:?}")
}

/// [`section_key`] for a test that gives the section rows of type `R`, which must be the type
/// that the section's read answers.
fn key_of_rows<R: WholeRows>(person_id: &str, kind: &BridgePersonSectionKind) -> String {
    assert!(
        R::answers(&person_section_source(kind)),
        "the read of the list of {kind:?} answers no {}",
        std::any::type_name::<R>()
    );
    section_key(person_id, kind)
}

impl FakePeopleFixtures {
    /// The list of the section `kind` on the page of `person_id` answers `answers`, whose rows
    /// are of the type that the section's read answers.
    pub fn set_section_list<R: WholeRows>(
        &mut self,
        person_id: &str,
        kind: &BridgePersonSectionKind,
        answers: Vec<Result<R, BridgeError>>,
    ) {
        R::given(self).set(key_of_rows::<R>(person_id, kind), answers);
    }
}

impl FakePeople {
    /// The count of a list that has `rows`.
    pub fn count_of<R: WholeRows>(rows: &R) -> BridgePeopleListCount {
        rows.count()
    }

    /// The reads of the list of key `list` that start from now on, and the ranges its windows ask
    /// for from now on, answer `answers`.
    pub fn set_list(&self, list: String, answers: ListAnswers) {
        self.lists.set(list, answers);
    }

    /// [`Self::set_list`] for the list of the section `kind` on the page of `person_id`.
    pub fn set_section_list<R: WholeRows>(
        &self,
        person_id: &str,
        kind: &BridgePersonSectionKind,
        answers: Vec<Result<R, BridgeError>>,
    ) {
        R::lists(self).set(key_of_rows::<R>(person_id, kind), answers);
    }

    /// Each live window of the list of key `list` hears `answer`.
    pub fn answer_window(&self, list: &str, answer: Result<BridgePeopleListView, BridgeError>) {
        self.lists.answer_window(list, answer);
    }

    /// Each live window of the list of the section `kind` on the page of `person_id` hears all
    /// of `rows`, its screen's top row moved `top_row_moved_by` rows further down.
    pub fn answer_section_window<R: WholeRows>(
        &self,
        person_id: &str,
        kind: &BridgePersonSectionKind,
        rows: R,
        top_row_moved_by: i64,
    ) {
        let key = key_of_rows::<R>(person_id, kind);
        R::lists(self).answer_window(&key, Ok(rows.whole_view(top_row_moved_by)));
    }

    /// Each live window of the list of the section `kind` on the page of `person_id` hears
    /// `error`.
    pub fn fail_section_window(
        &self,
        person_id: &str,
        kind: &BridgePersonSectionKind,
        error: BridgeError,
    ) {
        let key = section_key(person_id, kind);
        match person_section_source(kind) {
            PersonSectionSource::Catalogued(_) => self.listed.answer_window(&key, Err(error)),
            PersonSectionSource::Membership(_) => self.lists.answer_window(&key, Err(error)),
        }
    }

    /// Each live count of the list of key `list` hears `answer`.
    pub fn answer_count(&self, list: &str, answer: Result<BridgePeopleListCount, BridgeError>) {
        self.counts.lock().unwrap().owe_answer(&list.to_owned(), answer);
    }

    /// The window of the list of key `key`, asked for by the read `name`.
    fn window(
        &self,
        name: &str,
        key: String,
        rows: BridgeRowsOnScreen,
    ) -> Result<PeopleWindow, BridgeError> {
        let (first, last) = (rows.first, rows.last);
        let request = RecordedCall::new(name, &format!("{key}, {first}, {last}"));
        if let Ok(whole) = self.lists.rows(name, &key, &self.fixtures.lists) {
            return Ok(self.lists.open(&self.line, request, key, whole, rows));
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
        let Ok(whole) = self.lists.rows(name, &key, &self.fixtures.lists) else {
            return self.read(name, key, &self.fixtures.counts);
        };
        let counts = whole.into_iter().map(|answer| answer.map(|rows| rows.count()));
        self.counting(name, key, Ok(counts.collect()))
    }

    /// The live count of the list of key `key`, which hears [`Self::answer_count`].
    fn counting(
        &self,
        name: &str,
        key: String,
        answers: Result<Answers<BridgePeopleListCount>, BridgeError>,
    ) -> Result<Arc<PulledValues<BridgePeopleListCount>>, BridgeError> {
        let read = self.queue_answers(RecordedCall::new(name, &key), answers)?;
        self.counts.lock().unwrap().point(key, &read);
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
        let request = RecordedCall::new(name, &format!("{key}, {}, {}", rows.first, rows.last));
        match self.listed.rows(name, &key, &self.fixtures.listed) {
            Ok(whole) => Ok(self.listed.open(&self.line, request, key, whole, rows)),
            Err(error) => {
                self.line.record(&request)?;
                Err(error)
            }
        }
    }

    fn listing_count(
        &self,
        person_id: String,
        section: BridgeCataloguedSection,
    ) -> Result<Arc<PulledValues<BridgePeopleListCount>>, BridgeError> {
        let (name, key) = ("subscribe_person_listing_count", listing_key(&person_id, &section));
        let counts = self
            .listed
            .rows(name, &key, &self.fixtures.listed)
            .map(|whole| whole.into_iter().map(|answer| answer.map(|rows| rows.count())).collect());
        self.counting(name, key, counts)
    }
}
