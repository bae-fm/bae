macro_rules! detail {
    ($source:expr, $id:expr) => {{
        let source = $source;
        source.set_id($id)?;
        let control = source.clone();
        let cancel = source.clone();
        Ok(crate::KeyedDetailQuery {
            set_id: Box::new(move |id| control.set_id(id)),
            values: bae_gpui_bae_kit_store::PulledValues::new(
                move || {
                    let read = source.clone();
                    async move {
                        let answer = read.next().await?;
                        Ok(crate::KeyedDetailDelivery { id: answer.id, value: answer.value })
                    }
                },
                move || cancel.clone().cancel(),
            ),
        })
    }};
}

pub(crate) use detail;

use std::sync::Arc;

use bae_bridge_people::{
    BridgeArtistSearchResult, BridgeMergeCandidate, BridgePeople, BridgePeopleList,
    BridgePeopleListCount, BridgePeopleListRows, BridgePeopleListView, BridgePersonHead,
    BridgePersonMember, BridgePersonSectionKind, BridgePersonSections, BridgePersonShownText,
    BridgePersonWork,
};
use bae_bridge_shared::{BridgeAlbumAppearance, BridgeError};
use bae_gpui_bae_kit::{diagnostics::BugReports, BridgeRowsOnScreen};
use bae_gpui_bae_kit_store::{pulled, PulledValues};

use crate::{
    bridge_list_queries::{list_window, unmarked_query, ListWindow},
    list_answers::{self, own_answer},
    BesideRows, BridgeListQueries, KeyedDetailQuery, LibraryListCount, ListViewDelivery,
    PersonSectionEnd,
};

pub trait PersonReads: PeopleLists {
    fn person_head(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgePersonHead>, BridgeError>;
    fn person_sections(
        &self,
        id: String,
        tiles_per_row: u64,
    ) -> Result<Arc<PulledValues<BridgePersonSections>>, BridgeError>;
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

    fn person_albums(
        self: Arc<Self>,
        person_id: String,
        section: BridgePersonSectionKind,
        reporter: BugReports,
    ) -> BridgeListQueries<BridgeAlbumAppearance> {
        people_list(
            self,
            BridgePeopleList::PersonSection { person_id, section },
            reporter,
            list_answers::person_albums,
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

    fn person_works(
        self: Arc<Self>,
        person_id: String,
        reporter: BugReports,
    ) -> BridgeListQueries<BridgePersonWork> {
        people_list(
            self,
            BridgePeopleList::PersonSection { person_id, section: BridgePersonSectionKind::Works },
            reporter,
            list_answers::person_works,
        )
    }
}

impl PersonReads for BridgePeople {
    fn person_head(
        &self,
        id: String,
    ) -> Result<KeyedDetailQuery<String, BridgePersonHead>, BridgeError> {
        detail!(self.subscribe_person_head(), id)
    }

    fn person_sections(
        &self,
        id: String,
        tiles_per_row: u64,
    ) -> Result<Arc<PulledValues<BridgePersonSections>>, BridgeError> {
        Ok(pulled!(self.subscribe_person_sections(id, tiles_per_row)))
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
}

pub type PeopleWindow = ListWindow<BridgePeopleListView>;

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

/// What a window of `rows` says beside them: where the section ends, when they are a section of
/// a person's page.
fn beside_rows(rows: &BridgePeopleListRows) -> BesideRows {
    let end = match rows {
        BridgePeopleListRows::Albums { count, .. } => PersonSectionEnd::Listed(*count as usize),
        BridgePeopleListRows::PersonMembers { count, discogs_pages, .. } => {
            PersonSectionEnd::Members {
                rows: *count as usize,
                discogs_pages: discogs_pages.clone(),
            }
        }
        BridgePeopleListRows::PersonWorks { shown, .. } => PersonSectionEnd::Shown(*shown as usize),
        BridgePeopleListRows::ComposerPage { .. }
        | BridgePeopleListRows::ArtistSearch { .. }
        | BridgePeopleListRows::PersonMerge { .. }
        | BridgePeopleListRows::WorkChildren { .. } => return BesideRows::Nothing,
    };
    BesideRows::PersonSection(end)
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
