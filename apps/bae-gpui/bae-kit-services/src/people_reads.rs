use std::sync::Arc;

use bae_bridge_people::{
    BridgeAlbumLayout, BridgeArtistSearchResult, BridgeCataloguedSection, BridgeListedAlbum,
    BridgeListedRows, BridgeListedWork, BridgeMergeCandidate, BridgePeople, BridgePeopleList,
    BridgePeopleListCount, BridgePeopleListRows, BridgePeopleListView, BridgePersonHead,
    BridgePersonListing, BridgePersonListingView, BridgePersonMember, BridgePersonSectionKind,
    BridgePersonShownText,
};
use bae_bridge_shared::BridgeError;
use bae_gpui_bae_kit::{diagnostics::BugReports, BridgeRowsOnScreen};
use bae_gpui_bae_kit_store::{pulled, PulledValues};

use crate::{
    bridge_list_queries::{list_window, unmarked_query, ListWindow},
    detail_reader::detail,
    list_answers::{self, own_answer},
    BesideRows, BridgeListQueries, KeyedDetailQuery, LibraryListCount, ListViewDelivery,
    PersonSectionEnd,
};

pub trait PersonReads: PeopleLists {
    /// Say that the page of the person `id` is open while the returned value lives, so that
    /// core downloads the data the library lacks of them.
    fn open_person_page(&self, id: String) -> Box<dyn Send>;
    fn person_head(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgePersonHead>, BridgeError>;
    /// The sections the person's page lists, each counting what the catalogs list beyond the
    /// library's, and whether each of those lists is saved whole.
    fn person_listing(
        &self,
        id: String,
        album_layout: BridgeAlbumLayout,
    ) -> Result<Arc<PulledValues<BridgePersonListing>>, BridgeError>;
    fn person_shown_text(
        &self,
        id: String,
        language: String,
    ) -> Result<Arc<PulledValues<BridgePersonShownText>>, BridgeError>;

    fn artist_search(
        self: Arc<Self>,
        text: String,
        reporter: BugReports,
    ) -> BridgeListQueries<BridgeArtistSearchResult> {
        people_list(
            self,
            BridgePeopleList::ArtistSearch { text },
            reporter,
            list_answers::artist_search,
        )
    }

    fn person_members(
        self: Arc<Self>,
        person_id: String,
        section: BridgePersonSectionKind,
        reporter: BugReports,
    ) -> BridgeListQueries<BridgePersonMember> {
        people_list(
            self,
            BridgePeopleList::PersonSection { person_id, section },
            reporter,
            list_answers::person_members,
        )
    }

    /// The albums of one section's list on the page of `person_id`: the library's, then what
    /// the catalogs list beyond them.
    fn person_listed_albums(
        self: Arc<Self>,
        person_id: String,
        section: BridgeCataloguedSection,
        reporter: BugReports,
    ) -> BridgeListQueries<BridgeListedAlbum> {
        listed(self, person_id, section, reporter, list_answers::listed_albums)
    }

    /// The rows of the *Works* list on the page of `person_id`: the library's, then what the
    /// catalogs list beyond them.
    fn person_listed_works(
        self: Arc<Self>,
        person_id: String,
        reporter: BugReports,
    ) -> BridgeListQueries<BridgeListedWork> {
        let works = BridgeCataloguedSection::Works;
        listed(self, person_id, works, reporter, list_answers::listed_works)
    }
}

impl PersonReads for BridgePeople {
    fn open_person_page(&self, id: String) -> Box<dyn Send> {
        Box::new(BridgePeople::open_person_page(self, id))
    }

    fn person_head(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgePersonHead>, BridgeError> {
        detail!(self.subscribe_person_head(), id)
    }

    fn person_listing(
        &self,
        id: String,
        album_layout: BridgeAlbumLayout,
    ) -> Result<Arc<PulledValues<BridgePersonListing>>, BridgeError> {
        Ok(pulled!(self.subscribe_person_listing(id, album_layout)))
    }

    fn person_shown_text(
        &self,
        id: String,
        language: String,
    ) -> Result<Arc<PulledValues<BridgePersonShownText>>, BridgeError> {
        Ok(pulled!(self.subscribe_person_shown_text(id, language)?))
    }
}

pub trait PeopleLists: Sized + Send + Sync + 'static {
    fn people_window(
        &self,
        list: BridgePeopleList,
        rows: BridgeRowsOnScreen,
    ) -> Result<PeopleWindow, BridgeError>;
    fn people_count(
        &self,
        list: BridgePeopleList,
    ) -> Result<Arc<PulledValues<BridgePeopleListCount>>, BridgeError>;
    /// The window of a section's list with what the catalogs list beyond the library's.
    fn listing_window(
        &self,
        person_id: String,
        section: BridgeCataloguedSection,
        rows: BridgeRowsOnScreen,
    ) -> Result<ListingWindow, BridgeError>;
    fn listing_count(
        &self,
        person_id: String,
        section: BridgeCataloguedSection,
    ) -> Result<Arc<PulledValues<BridgePeopleListCount>>, BridgeError>;
}

pub type PeopleWindow = ListWindow<BridgePeopleListView>;
pub type ListingWindow = ListWindow<BridgePersonListingView>;

impl PeopleLists for BridgePeople {
    fn people_window(
        &self,
        list: BridgePeopleList,
        rows: BridgeRowsOnScreen,
    ) -> Result<PeopleWindow, BridgeError> {
        Ok(list_window!(self.subscribe_list_view(list, rows)?))
    }

    fn people_count(
        &self,
        list: BridgePeopleList,
    ) -> Result<Arc<PulledValues<BridgePeopleListCount>>, BridgeError> {
        Ok(pulled!(self.subscribe_list_count(list)?))
    }

    fn listing_window(
        &self,
        person_id: String,
        section: BridgeCataloguedSection,
        rows: BridgeRowsOnScreen,
    ) -> Result<ListingWindow, BridgeError> {
        Ok(list_window!(self.subscribe_person_listing_view(person_id, section, rows)?))
    }

    fn listing_count(
        &self,
        person_id: String,
        section: BridgeCataloguedSection,
    ) -> Result<Arc<PulledValues<BridgePeopleListCount>>, BridgeError> {
        Ok(pulled!(self.subscribe_person_listing_count(person_id, section)?))
    }
}

/// The list of one section of a person's page, whose window also says where the page ends it.
/// `rows` takes the section's own kind of row out of a window.
fn listed<Row: 'static>(
    people: Arc<impl PeopleLists>,
    person_id: String,
    section: BridgeCataloguedSection,
    reporter: BugReports,
    rows: fn(BridgeListedRows) -> Option<Vec<Row>>,
) -> BridgeListQueries<Row> {
    let (count_people, count_person, count_section) =
        (people.clone(), person_id.clone(), section.clone());
    BridgeListQueries {
        view: Box::new(move |on_screen| {
            let window = people.listing_window(person_id.clone(), section.clone(), on_screen)?;
            let reporter = reporter.clone();
            Ok(unmarked_query(window, move |value: BridgePersonListingView| {
                let beside = BesideRows::PersonSection(listed_end(&value.rows));
                let rows = own_answer(rows(value.rows), "Read a person's section", &reporter)?;
                let start = value.start as usize;
                let top_row_moved_by = value.top_row_moved_by;
                Ok(ListViewDelivery { start, rows, top_row_moved_by, beside })
            }))
        }),
        count: Box::new(move || {
            let count = count_people.listing_count(count_person.clone(), count_section.clone())?;
            Ok(PulledValues::map(count, |count| LibraryListCount {
                rows: count.rows as usize,
                items: count.items as usize,
                extra: (),
            }))
        }),
        sections: None,
    }
}

/// Where a person's page ends a section whose list the catalogs add to.
fn listed_end(rows: &BridgeListedRows) -> PersonSectionEnd {
    match rows {
        BridgeListedRows::Albums { count, discogs_page, .. } => PersonSectionEnd::ListedAlbums {
            rows: *count as usize,
            discogs_page: discogs_page.clone(),
        },
        BridgeListedRows::Works { shown, .. } => PersonSectionEnd::Shown(*shown as usize),
    }
}

pub(crate) fn merge_candidates(
    people: Arc<impl PeopleLists>,
    person_id: String,
    text: String,
    reporter: BugReports,
) -> BridgeListQueries<BridgeMergeCandidate> {
    people_list(
        people,
        BridgePeopleList::PersonMerge { person_id, text },
        reporter,
        list_answers::merge_candidates,
    )
}

/// What a window of `rows` says beside them: where the section ends, when they are a membership
/// section of a person's page.
fn beside_rows(rows: &BridgePeopleListRows) -> BesideRows {
    match rows {
        BridgePeopleListRows::PersonMembers { count, discogs_pages, .. } => {
            BesideRows::PersonSection(PersonSectionEnd::Members {
                rows: *count as usize,
                discogs_pages: discogs_pages.clone(),
            })
        }
        // A person's albums and works are read with what the catalogs list, by `listed`.
        BridgePeopleListRows::Albums { .. }
        | BridgePeopleListRows::PersonWorks { .. }
        | BridgePeopleListRows::ComposerPage { .. }
        | BridgePeopleListRows::ArtistSearch { .. }
        | BridgePeopleListRows::PersonMerge { .. }
        | BridgePeopleListRows::WorkChildren { .. } => BesideRows::Nothing,
    }
}

pub(crate) fn people_list<Row: 'static>(
    people: Arc<impl PeopleLists>,
    list: BridgePeopleList,
    reporter: BugReports,
    rows: fn(BridgePeopleListRows) -> Option<Vec<Row>>,
) -> BridgeListQueries<Row> {
    let operation = match &list {
        BridgePeopleList::ComposerPage { .. } => "Read the composer page",
        BridgePeopleList::PersonSection { .. } => "Read a person's section",
        BridgePeopleList::ArtistSearch { .. } => "Read the artist search",
        BridgePeopleList::PersonMerge { .. } => "Read the merge finder",
    };
    let count_people = people.clone();
    let count_list = list.clone();
    BridgeListQueries {
        view: Box::new(move |on_screen| {
            let window = people.people_window(list.clone(), on_screen)?;
            let reporter = reporter.clone();
            Ok(unmarked_query(window, move |value: BridgePeopleListView| {
                let beside = beside_rows(&value.rows);
                let rows = own_answer(rows(value.rows), operation, &reporter)?;
                let start = value.start as usize;
                let top_row_moved_by = value.top_row_moved_by;
                Ok(ListViewDelivery { start, rows, top_row_moved_by, beside })
            }))
        }),
        count: Box::new(move || {
            Ok(PulledValues::map(count_people.people_count(count_list.clone())?, |count| {
                LibraryListCount {
                    rows: count.rows as usize,
                    items: count.items as usize,
                    extra: (),
                }
            }))
        }),
        sections: None,
    }
}
