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
use bae_gpui_bae_kit_store::{PulledSubscription, PulledValues};

use crate::{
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

    fn artist_search(self: Arc<Self>, text: String) -> BridgeListQueries<BridgeArtistSearchResult> {
        people_list(self, BridgePeopleList::ArtistSearch { text }, |value| match value {
            BridgePeopleListRows::ArtistSearch { rows } => Ok(rows),
            _ => Err(BridgeError::internal("An artist search returned a different kind of row")),
        })
    }

    fn person_albums(
        self: Arc<Self>,
        person_id: String,
        section: BridgePersonSectionKind,
    ) -> BridgeListQueries<BridgeAlbumAppearance> {
        people_list(self, BridgePeopleList::PersonSection { person_id, section }, |value| {
            match value {
                BridgePeopleListRows::Albums { rows } => Ok(rows),
                _ => Err(BridgeError::internal(
                    "A person albums read returned a different kind of row",
                )),
            }
        })
    }

    fn person_members(
        self: Arc<Self>,
        person_id: String,
        section: BridgePersonSectionKind,
    ) -> BridgeListQueries<BridgePersonMember> {
        people_list(self, BridgePeopleList::PersonSection { person_id, section }, |value| {
            match value {
                BridgePeopleListRows::PersonMembers { rows } => Ok(rows),
                _ => Err(BridgeError::internal(
                    "A person members read returned a different kind of row",
                )),
            }
        })
    }

    fn person_works(self: Arc<Self>, person_id: String) -> BridgeListQueries<BridgePersonWork> {
        people_list(
            self,
            BridgePeopleList::PersonSection { person_id, section: BridgePersonSectionKind::Works },
            |value| match value {
                BridgePeopleListRows::PersonWorks { rows } => Ok(rows),
                _ => Err(BridgeError::internal(
                    "A person works read returned a different kind of row",
                )),
            },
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
) -> BridgeListQueries<BridgeMergeCandidate> {
    people_list(people, BridgePeopleList::PersonMerge { person_id, text }, |value| match value {
        BridgePeopleListRows::PersonMerge { rows } => Ok(rows),
        _ => Err(BridgeError::internal("A merge finder read returned a different kind of row")),
    })
}

pub(crate) fn people_list<Row: 'static>(
    people: Arc<impl PeopleLists>,
    list: BridgePeopleList,
    rows: impl Fn(BridgePeopleListRows) -> Result<Vec<Row>, BridgeError> + Send + Sync + 'static,
) -> BridgeListQueries<Row> {
    let rows = Arc::new(rows);
    let count_people = people.clone();
    let count_list = list.clone();
    BridgeListQueries {
        view: Box::new(move |first, last| {
            let window = people.people_window(list.clone(), first, last)?;
            let cancel = window.values.clone();
            let rows = rows.clone();
            let values = PulledValues::new(
                move || {
                    let read = window.values.clone();
                    let rows = rows.clone();
                    async move {
                        let value = read.next().await?;
                        Ok(ListViewDelivery {
                            start: value.start as usize,
                            rows: rows(value.rows)?,
                        })
                    }
                },
                move || cancel.clone().cancel(),
            );
            Ok(ListViewQuery { set_visible: window.set_visible, values })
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
