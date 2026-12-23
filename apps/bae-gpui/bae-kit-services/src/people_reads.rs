/// The pulled values of one of the bridge's live subscriptions, which dropping them cancels.
#[macro_export]
macro_rules! pulled {
    ($source:expr) => {{
        let source = $source;
        let cancel = source.clone();
        bae_gpui_bae_kit_store::PulledValues::new(
            move || source.clone().next(),
            move || cancel.clone().cancel(),
        )
    }};
}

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

pub(crate) use {detail, pulled};

use std::sync::Arc;

use bae_bridge_people::{
    BridgeArtistSearchResult, BridgeMergeCandidate, BridgePeople, BridgePeopleList,
    BridgePeopleListCount, BridgePeopleListRows, BridgePeopleListView, BridgePersonHead,
    BridgePersonMember, BridgePersonSectionKind, BridgePersonSections, BridgePersonShownText,
    BridgePersonWork,
};
use bae_bridge_shared::{BridgeAlbumAppearance, BridgeError};
use bae_gpui_bae_kit::BugReporter;
use bae_gpui_bae_kit_store::{PulledSubscription, PulledValues};

use crate::{
    list_answers::{self, own_answer},
    BridgeListQueries, KeyedDetailQuery, LibraryListCount, ListViewDelivery, ListViewQuery,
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
        reporter: Arc<dyn BugReporter>,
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
        reporter: Arc<dyn BugReporter>,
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
        reporter: Arc<dyn BugReporter>,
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
        reporter: Arc<dyn BugReporter>,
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
        first: u64,
        last: u64,
    ) -> Result<PeopleWindow, BridgeError>;
    fn people_count(
        &self,
        list: BridgePeopleList,
    ) -> Result<Arc<PulledValues<BridgePeopleListCount>>, BridgeError>;
}

pub struct PeopleWindow {
    pub set_visible: Box<dyn Fn(u64, u64)>,
    pub values: Arc<PulledValues<BridgePeopleListView>>,
}

impl PeopleLists for BridgePeople {
    fn people_window(
        &self,
        list: BridgePeopleList,
        first: u64,
        last: u64,
    ) -> Result<PeopleWindow, BridgeError> {
        let read = self.subscribe_list_view(list, first, last)?;
        let visible = read.clone();
        Ok(PeopleWindow {
            set_visible: Box::new(move |first, last| visible.set_visible(first, last)),
            values: pulled!(read),
        })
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
    reporter: Arc<dyn BugReporter>,
) -> BridgeListQueries<BridgeMergeCandidate> {
    people_list(
        people,
        BridgePeopleList::PersonMerge { person_id, text },
        reporter,
        list_answers::merge_candidates,
    )
}

pub(crate) fn people_list<Row: 'static>(
    people: Arc<impl PeopleLists>,
    list: BridgePeopleList,
    reporter: Arc<dyn BugReporter>,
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
        view: Box::new(move |first, last| {
            let window = people.people_window(list.clone(), first, last)?;
            let cancel = window.values.clone();
            let reporter = reporter.clone();
            let values = PulledValues::new(
                move || {
                    let read = window.values.clone();
                    let reporter = reporter.clone();
                    async move {
                        let value = read.next().await?;
                        Ok(ListViewDelivery {
                            start: value.start as usize,
                            rows: own_answer(rows(value.rows), operation, reporter.as_ref())?,
                            marked: Vec::new(),
                        })
                    }
                },
                move || cancel.clone().cancel(),
            );
            Ok(ListViewQuery {
                set_visible: window.set_visible,
                set_marks: Box::new(|_| {}),
                values,
            })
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
