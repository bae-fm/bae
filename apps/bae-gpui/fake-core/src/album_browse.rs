use std::{
    collections::BTreeSet,
    future::Future,
    ops::Range,
    sync::{Arc, Mutex},
};

use bae_gpui_bae_kit::{
    BridgeAlbumAppearance, BridgeAlbumGridWindowGroup, BridgeAlbumPlace, BridgeAlbumsList,
    BridgeAlbumsListRows, BridgeArtistSortCriterion, BridgeArtistSummary,
    BridgeComposerSortCriterion, BridgeComposerSummary, BridgeError, BridgeLibraryBrowseSection,
    BridgeSortCriterion,
};
use bae_gpui_bae_kit_services::{
    AlbumCard, AlbumGridFacts, AlbumGridQueries, AlbumGrouping, BesideRows, BrowseQueries,
    KeyedDetailDelivery, KeyedDetailQuery, LibraryListCount,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{
    list_reads::{live, live_list_reads, Changes},
    pull_queue::detail_values,
    OwedAnswers, PullQueue, RecordedCall,
};

type Rows = dyn Fn(BridgeAlbumsList) -> BridgeAlbumsListRows + Send + Sync;

/// What a fake library's album reads list. A test keeps a clone and changes it
/// as a write does, and each open read then owes its new answer.
#[derive(Clone)]
pub struct FakeAlbumListing {
    lists: Arc<Mutex<Lists>>,
    /// The albums whose cards core's reads can't place.
    unplaced: Arc<Mutex<BTreeSet<String>>>,
    changes: Changes,
}

struct Lists {
    rows: Arc<Rows>,
    sections: Vec<BridgeLibraryBrowseSection>,
    /// The error each read of a list's rows answers with.
    rows_failure: Option<BridgeError>,
    /// The error each read of a list's count answers with.
    count_failure: Option<BridgeError>,
}

impl FakeAlbumListing {
    /// List `rows` and `sections` from now on.
    pub fn change(
        &self,
        rows: impl Fn(BridgeAlbumsList) -> BridgeAlbumsListRows + Send + Sync + 'static,
        sections: Vec<BridgeLibraryBrowseSection>,
    ) {
        *self.lists.lock().unwrap() =
            Lists { rows: Arc::new(rows), sections, rows_failure: None, count_failure: None };
        self.changes.changed();
    }

    /// Fail each list read made from now on with `failure`, or answer them again with `None`.
    /// The reads already open owe nothing new for this.
    pub fn fail_lists(&self, failure: Option<BridgeError>) {
        self.fail_rows(failure.clone());
        self.fail_counts(failure);
    }

    /// [`Self::fail_lists`], of the reads of a list's rows alone.
    pub fn fail_rows(&self, failure: Option<BridgeError>) {
        self.lists.lock().unwrap().rows_failure = failure;
    }

    /// [`Self::fail_lists`], of the reads of a list's count alone.
    pub fn fail_counts(&self, failure: Option<BridgeError>) {
        self.lists.lock().unwrap().count_failure = failure;
    }

    /// Fail each list read with `failure`, the open ones included, until the listing next
    /// changes.
    pub fn fail_open_lists(&self, failure: BridgeError) {
        self.fail_lists(Some(failure));
        self.changes.changed();
    }

    /// Fail each read of where a card of `album_id` is made from now on. The reads already open
    /// owe nothing new for this.
    pub fn fail_new_places(&self, album_id: &str) {
        self.unplaced.lock().unwrap().insert(album_id.into());
    }

    /// Fail each read of where a card of `album_id` is, the open ones included.
    pub fn fail_places(&self, album_id: &str) {
        self.fail_new_places(album_id);
        self.changes.changed();
    }

    fn rows(&self, list: BridgeAlbumsList) -> BridgeAlbumsListRows {
        let rows = self.lists.lock().unwrap().rows.clone();
        rows(list)
    }

    fn sections(&self) -> Vec<BridgeLibraryBrowseSection> {
        self.lists.lock().unwrap().sections.clone()
    }
}

/// The albums a fake library has, which its selection read finds. A test keeps a clone and
/// changes them as a write does, and each open selection read then owes its new answer.
#[derive(Clone, Default)]
pub struct FakeSelectableAlbums {
    albums: Arc<Mutex<BTreeSet<String>>>,
    changes: Changes,
}

impl FakeSelectableAlbums {
    /// Have `albums` from now on.
    pub fn change(&self, albums: &[&str]) {
        *self.albums.lock().unwrap() = albums.iter().map(|id| id.to_string()).collect();
        self.changes.changed();
    }

    /// Those of `requested` that the library doesn't have.
    fn gone(&self, requested: &[String]) -> Vec<String> {
        let albums = self.albums.lock().unwrap();
        requested.iter().filter(|id| !albums.contains(*id)).cloned().collect()
    }
}

/// What a grid list's reads answer from: its rows, how many items they hold and
/// its count's extra.
struct Listed<Row, Extra> {
    rows: Vec<Row>,
    items: usize,
    extra: Extra,
}

/// The test supplies ordered list rows, sections and the results of range and play commands.
pub struct FakeAlbumBrowse {
    line: OwedAnswers,
    pub listing: FakeAlbumListing,
    pub selectable: FakeSelectableAlbums,
    pub release_order: Vec<String>,
    pub range: Vec<String>,
}

impl FakeAlbumBrowse {
    pub fn new(
        line: OwedAnswers,
        rows: impl Fn(BridgeAlbumsList) -> BridgeAlbumsListRows + Send + Sync + 'static,
        sections: Vec<BridgeLibraryBrowseSection>,
    ) -> Self {
        let lists =
            Lists { rows: Arc::new(rows), sections, rows_failure: None, count_failure: None };
        Self {
            line,
            listing: FakeAlbumListing {
                lists: Arc::new(Mutex::new(lists)),
                unplaced: Arc::default(),
                changes: Changes::default(),
            },
            selectable: FakeSelectableAlbums::default(),
            release_order: Vec::new(),
            range: Vec::new(),
        }
    }

    /// The same rows and answers, over `line`.
    pub(super) fn for_session(&self, line: OwedAnswers) -> Arc<Self> {
        Arc::new(Self {
            line,
            listing: self.listing.clone(),
            selectable: self.selectable.clone(),
            release_order: self.release_order.clone(),
            range: self.range.clone(),
        })
    }

    /// The grid's window and count over what `listed` answers, with what
    /// `beside` says of each window, and with its sections while it is grouped.
    /// The sections' read records the sort it asks for.
    fn grid_reads<Row: Clone + PartialEq + Send + Sync + 'static, Extra: Send + 'static>(
        &self,
        list: BridgeAlbumsList,
        listed: impl Fn() -> Result<Listed<Row, Extra>, BridgeError> + Send + Sync + 'static,
        beside: impl Fn(&[Row], Range<usize>, &[AlbumCard]) -> BesideRows<AlbumCard>
            + Send
            + Sync
            + 'static,
    ) -> BrowseQueries<Row, Extra> {
        let sections = match &list {
            BridgeAlbumsList::AlbumGrid { sort, group_by_artist: true } => {
                let sort = format!("{sort:?}");
                let line = self.line.clone();
                let listing = self.listing.clone();
                Some(Box::new(move || {
                    let read = listing.clone();
                    let operation = "subscribe_album_sections";
                    Ok(live(&line, &listing.changes, operation, &sort, move || Ok(read.sections())))
                }) as Box<dyn Fn() -> _>)
            }
            _ => None,
        };
        let listed = Arc::new(listed);
        let counted = listed.clone();
        let (rows_listing, count_listing) = (self.listing.clone(), self.listing.clone());
        live_list_reads(
            &self.line,
            &self.listing.changes,
            "albums_list_view",
            format!("{list:?}"),
            move || {
                // `listed` locks the lists again.
                let failure = rows_listing.lists.lock().unwrap().rows_failure.clone();
                failure.map_or_else(|| listed(), Err).map(|listed| listed.rows.into())
            },
            beside,
            move || {
                let failure = count_listing.lists.lock().unwrap().count_failure.clone();
                failure.map_or_else(|| counted(), Err).map(|listed| LibraryListCount {
                    rows: listed.rows.len(),
                    items: listed.items,
                    extra: listed.extra,
                })
            },
            sections,
            None,
            Some(PartialEq::eq),
        )
    }

    pub fn album_list(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
    ) -> AlbumGridQueries {
        let list = BridgeAlbumsList::AlbumGrid { sort, group_by_artist: grouping.by_artist };
        let (listing, read) = (self.listing.clone(), list.clone());
        let listed = move || -> Result<_, BridgeError> {
            let rows = albums(listing.rows(read.clone()))?;
            let items = rows.iter().map(|row| &row.album.id).collect::<BTreeSet<_>>().len();
            let extra = AlbumGridFacts {
                grouped: grouping.by_artist,
                every_card_shows_artist_line: !grouping.by_artist,
                can_shuffle: items > 0,
            };
            Ok(Listed { rows, items, extra })
        };
        let listing = self.listing.clone();
        let beside =
            move |rows: &[BridgeAlbumAppearance], window: Range<usize>, cards: &[AlbumCard]| {
                let sections = listing.sections();
                let row_of = |card: &AlbumCard| {
                    let position = place(rows, &sections, grouping, card)?.position as usize;
                    window.contains(&position).then(|| position - window.start)
                };
                let marked = cards.iter().map(|card| (card.clone(), row_of(card))).collect();
                let groups =
                    if grouping.by_artist { window_groups(&sections, &window) } else { Vec::new() };
                BesideRows::Albums { marked, groups }
            };
        self.grid_reads(list, listed, beside)
    }

    pub fn artist_list(
        &self,
        sort: Vec<BridgeArtistSortCriterion>,
    ) -> BrowseQueries<BridgeArtistSummary> {
        let list = BridgeAlbumsList::Artists { sort };
        let (listing, read) = (self.listing.clone(), list.clone());
        let listed = move || match listing.rows(read.clone()) {
            BridgeAlbumsListRows::Artists { rows } => Ok(uncounted(rows)),
            _ => Err(wrong_rows()),
        };
        self.grid_reads(list, listed, |_, _, _| no_cards_or_groups())
    }

    pub fn composer_list(
        &self,
        sort: Vec<BridgeComposerSortCriterion>,
    ) -> BrowseQueries<BridgeComposerSummary> {
        let list = BridgeAlbumsList::Composers { sort };
        let (listing, read) = (self.listing.clone(), list.clone());
        let listed = move || match listing.rows(read.clone()) {
            BridgeAlbumsListRows::Composers { rows } => Ok(uncounted(rows)),
            _ => Err(wrong_rows()),
        };
        self.grid_reads(list, listed, |_, _, _| no_cards_or_groups())
    }

    pub fn album_place_reads(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        card: AlbumCard,
    ) -> Arc<PulledValues<Option<BridgeAlbumPlace>>> {
        let list = BridgeAlbumsList::AlbumGrid { sort, group_by_artist: grouping.by_artist };
        let arguments = format!("{list:?}, {card:?}");
        let listing = self.listing.clone();
        let answer = move || {
            if listing.unplaced.lock().unwrap().contains(&card.album_id) {
                return Err(BridgeError::internal("The list fixture can't place this card"));
            }
            albums(listing.rows(list.clone()))
                .map(|rows| place(&rows, &listing.sections(), grouping, &card))
        };
        live(&self.line, &self.listing.changes, "subscribe_album_place", &arguments, answer)
    }

    pub fn album_selection(&self) -> KeyedDetailQuery<Vec<String>, Vec<String>> {
        let read = PullQueue::new(&self.line, "subscribe_album_selection");
        let changed = read.clone();
        let line = self.line.clone();
        let asked = Arc::new(Mutex::new(Vec::<String>::new()));
        let answer = {
            let (read, asked) = (Arc::downgrade(&read), asked.clone());
            let selectable = self.selectable.clone();
            Arc::new(move || {
                if let Some(read) = read.upgrade() {
                    let requested = asked.lock().unwrap().clone();
                    let gone = selectable.gone(&requested);
                    let delivery = KeyedDetailDelivery { id: Some(requested), value: Some(gone) };
                    read.owe(Ok(delivery));
                }
            })
        };
        let again = answer.clone();
        self.selectable.changes.follow(move || again());
        let awaiting = Arc::new(Mutex::new(None::<Vec<String>>));
        let requests = awaiting.clone();
        KeyedDetailQuery {
            set_id: Box::new(move |requested: Vec<String>| {
                line.record(&RecordedCall::new(
                    "album_selection.set_albums",
                    &format!("{requested:?}"),
                ))?;
                *asked.lock().unwrap() = requested.clone();
                *requests.lock().unwrap() = Some(requested);
                changed.expect_answer();
                answer();
                Ok(())
            }),
            values: detail_values(read, awaiting),
        }
    }

    pub fn album_ids_between(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        from: AlbumCard,
        to: AlbumCard,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static {
        let line = self.line.clone();
        let range = self.range.clone();
        async move {
            line.call(
                "album_ids_between",
                &format!("{sort:?}, {grouping:?}, {from:?}, {to:?}"),
                || Ok(range),
            )
            .await
        }
    }

    pub fn release_ids_in_browse_order(
        &self,
        sort: Vec<BridgeSortCriterion>,
        grouping: AlbumGrouping,
        albums: Vec<String>,
    ) -> impl Future<Output = Result<Vec<String>, BridgeError>> + 'static {
        let line = self.line.clone();
        let releases = self.release_order.clone();
        async move {
            line.call(
                "release_ids_in_browse_order",
                &format!("{sort:?}, {grouping:?}, {albums:?}"),
                || Ok(releases),
            )
            .await
        }
    }
}

/// What the window of an albums list says beside its rows when it marks no card and groups none.
fn no_cards_or_groups() -> BesideRows<AlbumCard> {
    BesideRows::Albums { marked: Vec::new(), groups: Vec::new() }
}

/// The artists' groups the rows at the positions `window` are in, as core's
/// album window names them: each of `sections` that has one of those rows.
fn window_groups(
    sections: &[BridgeLibraryBrowseSection],
    window: &Range<usize>,
) -> Vec<BridgeAlbumGridWindowGroup> {
    sections
        .iter()
        .filter(|section| {
            let end = section.first_position + section.album_count;
            section.first_position.max(window.start as u64) < end.min(window.end as u64)
        })
        .map(|section| BridgeAlbumGridWindowGroup {
            section_id: section.id.clone(),
            first_position: section.first_position,
        })
        .collect()
}

/// Where core places `card` among `rows`: its card in its section when that
/// section holds one, else its album's first card.
fn place(
    rows: &[BridgeAlbumAppearance],
    sections: &[BridgeLibraryBrowseSection],
    grouping: AlbumGrouping,
    card: &AlbumCard,
) -> Option<BridgeAlbumPlace> {
    let section_at = |position: u64| {
        grouping
            .by_artist
            .then(|| {
                sections.iter().find(|section| {
                    (section.first_position..section.first_position + section.album_count)
                        .contains(&position)
                })
            })
            .flatten()
            .map(|section| section.id.clone())
    };
    let matches: Vec<_> = rows
        .iter()
        .zip(0..)
        .filter(|(row, _)| row.album.id == card.album_id)
        .map(|(_, position)| BridgeAlbumPlace { position, section_id: section_at(position) })
        .collect();
    let in_section = |place: &&BridgeAlbumPlace| {
        card.section_id.is_some() && place.section_id == card.section_id
    };
    matches.iter().find(in_section).or(matches.first()).cloned()
}

fn albums(rows: BridgeAlbumsListRows) -> Result<Vec<BridgeAlbumAppearance>, BridgeError> {
    match rows {
        BridgeAlbumsListRows::Albums { rows } => Ok(rows),
        _ => Err(wrong_rows()),
    }
}

/// The listed rows of a list whose count carries no facts.
fn uncounted<Row>(rows: Vec<Row>) -> Listed<Row, ()> {
    Listed { items: rows.len(), rows, extra: () }
}

fn wrong_rows() -> BridgeError {
    BridgeError::internal("The list fixture supplied the wrong row type")
}
