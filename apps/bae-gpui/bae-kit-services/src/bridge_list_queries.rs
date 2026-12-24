use std::{ops::Range, sync::Arc};

use bae_gpui_bae_kit::{BridgeAlbumGridWindowGroup, BridgeError, BugReporter};
use bae_gpui_bae_kit_store::PulledValues;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListViewDelivery<Row, Mark = ()> {
    pub start: usize,
    pub rows: Vec<Row>,
    /// Each mark the read of these rows answers for, with the marked row, none
    /// when the rows don't contain it.
    pub marked: Vec<(Mark, Option<MarkedRow<Mark>>)>,
    /// The artists' groups `rows` are in, which only the window of the album
    /// grid grouped by artist names.
    pub groups: Vec<BridgeAlbumGridWindowGroup>,
}

/// A marked row of a window, as the read of its rows says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MarkedRow<Mark> {
    /// The row's index in the window's rows.
    pub index: usize,
    /// The mark that row is, which the asked mark need not be: a card asked
    /// for in a group that lacks its album is the album's first card.
    pub shown: Mark,
}

impl<Row, Mark> ListViewDelivery<Row, Mark> {
    pub fn row(&self, position: usize) -> Option<&Row> {
        self.rows.get(position.checked_sub(self.start)?)
    }

    /// The row this delivery gives `mark`, none within when the rows don't
    /// contain it, and none at all when it doesn't answer for it.
    pub(crate) fn answer(&self, mark: &Mark) -> Option<Option<&MarkedRow<Mark>>>
    where
        Mark: PartialEq,
    {
        self.marked.iter().find(|(marked, _)| marked == mark).map(|(_, row)| row.as_ref())
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryListCount<Extra> {
    pub rows: usize,
    pub items: usize,
    pub extra: Extra,
}

pub struct ListViewQuery<Row, Mark = ()> {
    pub set_visible: Box<dyn Fn(u64, u64)>,
    /// Say which rows each window's read marks from now on.
    pub set_marks: Box<dyn Fn(Vec<Mark>)>,
    pub values: Arc<PulledValues<ListViewDelivery<Row, Mark>>>,
}

impl<Row, Mark> ListViewQuery<Row, Mark> {
    pub(crate) fn report(&self, range: &Range<usize>) {
        (self.set_visible)(range.start as u64, (range.end - 1) as u64);
    }
}

type Open<V> = Box<dyn Fn() -> Result<Arc<PulledValues<V>>, BridgeError>>;
type OpenView<Row, Mark> = Box<dyn Fn(u64, u64) -> Result<ListViewQuery<Row, Mark>, BridgeError>>;

pub struct BridgeListQueries<Row, Extra = (), Sections = (), Mark = ()> {
    pub view: OpenView<Row, Mark>,
    pub count: Open<LibraryListCount<Extra>>,
    pub sections: Option<Open<Sections>>,
}

use bae_bridge::{AppHandle, BridgeList, BridgeListRows};
use bae_bridge_albums::{
    AlbumsListViewSubscription, BridgeAlbumCard, BridgeAlbumMarkedRow, BridgeAlbumWindowRow,
    BridgeAlbums, BridgeAlbumsList, BridgeAlbumsListCountExtra, BridgeAlbumsListRows,
    BridgeAlbumsListView, BridgeLibraryBrowseSection,
};
use bae_bridge_playback::{BridgePlayback, BridgeQueueEntry};
use bae_bridge_transfers::{
    BridgeTransfers, BridgeTransfersList, BridgeTransfersListCountExtra, BridgeTransfersListRows,
};
use bae_gpui_bae_kit::{
    BridgeImportListCount, BridgeImportListItem, BridgeImportListRequest, ImportList,
};

use crate::list_answers::{counts_transfers, own_answer};
use crate::{AlbumCard, HistoryCountExtra};

macro_rules! values {
    ($source:expr, $map:expr) => {{
        let map = $map;
        crate::bridge_list_queries::checked_values!($source, move |value| Ok(map(value)))
    }};
}
pub(crate) use values;

/// `values!` with a `map` that can fail the read.
macro_rules! checked_values {
    ($source:expr, $map:expr) => {{
        let source = $source;
        let cancel = source.clone();
        let map = Arc::new($map);
        PulledValues::new(
            move || {
                let read = source.clone();
                let map = map.clone();
                async move { read.next().await.and_then(|value| map(value)) }
            },
            move || cancel.clone().cancel(),
        )
    }};
}
pub(crate) use checked_values;

/// `rows` answers the rows of a window, or why the read fails. A list whose
/// reads mark rows also takes `marked`, a function that answers a window's
/// marked rows, `groups`, one that answers the artists' groups its rows are
/// in, and `set_marks`, one that tells the read what to mark.
macro_rules! window {
    ($source:expr, $view:ty, $rows:expr) => {
        window!(
            $source,
            $view,
            $rows,
            crate::bridge_list_queries::unmarked,
            crate::bridge_list_queries::ungrouped,
            crate::bridge_list_queries::mark_nothing
        )
    };
    ($source:expr, $view:ty, $rows:expr, $marked:expr, $groups:expr, $set_marks:expr) => {{
        let source = $source;
        let visible = source.clone();
        let marks = source.clone();
        let rows = $rows;
        let values = checked_values!(source, move |mut value: $view| Ok(ListViewDelivery {
            start: value.start as usize,
            marked: $marked(&mut value),
            groups: $groups(&mut value),
            rows: rows(value.rows)?,
        }));
        ListViewQuery {
            set_visible: Box::new(move |first, last| visible.set_visible(first, last)),
            set_marks: Box::new(move |asked| $set_marks(&marks, asked)),
            values,
        }
    }};
}

fn unmarked<View>(_: &mut View) -> Vec<((), Option<MarkedRow<()>>)> {
    Vec::new()
}

fn ungrouped<View>(_: &mut View) -> Vec<BridgeAlbumGridWindowGroup> {
    Vec::new()
}

fn mark_nothing<View>(_: &View, _: Vec<()>) {}

/// The artists' groups an album list's window says its rows are in.
fn window_groups(view: &mut BridgeAlbumsListView) -> Vec<BridgeAlbumGridWindowGroup> {
    std::mem::take(&mut view.groups)
}

/// The rows an album list's window says for the cards it was asked about.
fn marked_rows(view: &mut BridgeAlbumsListView) -> Vec<(AlbumCard, Option<MarkedRow<AlbumCard>>)> {
    std::mem::take(&mut view.marked_rows)
        .into_iter()
        .map(|BridgeAlbumMarkedRow { card, row }| {
            let BridgeAlbumCard { album_id, section_id: asked } = card;
            let row = row.map(|BridgeAlbumWindowRow { index, section_id }| MarkedRow {
                index: index as usize,
                shown: AlbumCard { album_id: album_id.clone(), section_id },
            });
            (AlbumCard { album_id, section_id: asked }, row)
        })
        .collect()
}

/// Have the album list's window say which of its rows are `cards`.
fn set_marked_cards(view: &Arc<AlbumsListViewSubscription>, cards: Vec<AlbumCard>) {
    let cards = cards
        .into_iter()
        .map(|AlbumCard { album_id, section_id }| BridgeAlbumCard { album_id, section_id });
    view.set_marked_cards(cards.collect());
}

impl<Row: 'static> BridgeListQueries<Row, HistoryCountExtra> {
    pub fn history(
        handle: Arc<AppHandle>,
        member: Option<String>,
        reporter: Arc<dyn BugReporter>,
        rows: fn(BridgeListRows) -> Option<Vec<Row>>,
    ) -> Self {
        let count_handle = handle.clone();
        let count_reporter = reporter.clone();
        let list = BridgeList::History { member: member.clone() };
        let count_list = list.clone();
        Self {
            view: Box::new(move |first, last| {
                let reporter = reporter.clone();
                Ok(window!(
                    handle.subscribe_list_view(list.clone(), first, last)?,
                    bae_bridge::BridgeListView,
                    move |value| own_answer(rows(value), "Read History", reporter.as_ref())
                ))
            }),
            count: Box::new(move || {
                let reporter = count_reporter.clone();
                let member = member.clone();
                Ok(checked_values!(
                    count_handle.subscribe_list_count(count_list.clone())?,
                    move |count: bae_bridge::BridgeListCount| {
                        let own = HistoryCountExtra::read_for(member.as_deref(), count.extra).map(
                            |extra| LibraryListCount {
                                rows: count.rows as usize,
                                items: count.items as usize,
                                extra,
                            },
                        );
                        own_answer(own, "Read History", reporter.as_ref())
                    }
                ))
            }),
            sections: None,
        }
    }
}

impl<Row: 'static, Extra: 'static>
    BridgeListQueries<Row, Extra, Vec<BridgeLibraryBrowseSection>, AlbumCard>
{
    /// `facts` takes the list's own facts out of its count's.
    pub fn albums(
        albums: Arc<BridgeAlbums>,
        list: BridgeAlbumsList,
        reporter: Arc<dyn BugReporter>,
        rows: fn(BridgeAlbumsListRows) -> Option<Vec<Row>>,
        facts: fn(BridgeAlbumsListCountExtra) -> Option<Extra>,
    ) -> Self {
        let operation = match &list {
            BridgeAlbumsList::AlbumGrid { .. } => "Read the album grid",
            BridgeAlbumsList::Artists { .. } => "Read the artist list",
            BridgeAlbumsList::Composers { .. } => "Read the composer list",
        };
        let sections: Option<Open<Vec<BridgeLibraryBrowseSection>>> = match &list {
            BridgeAlbumsList::AlbumGrid { sort, group_by_artist: true } => {
                let albums = albums.clone();
                let sort = sort.clone();
                Some(Box::new(move || {
                    Ok(values!(
                        albums.subscribe_album_sections(sort.clone()),
                        std::convert::identity
                    ))
                }))
            }
            _ => None,
        };
        let count_albums = albums.clone();
        let count_reporter = reporter.clone();
        let count_list = list.clone();
        Self {
            view: Box::new(move |first, last| {
                let reporter = reporter.clone();
                Ok(window!(
                    albums.subscribe_list_view(list.clone(), first, last),
                    BridgeAlbumsListView,
                    move |value| own_answer(rows(value), operation, reporter.as_ref()),
                    marked_rows,
                    window_groups,
                    set_marked_cards
                ))
            }),
            count: Box::new(move || {
                let reporter = count_reporter.clone();
                Ok(checked_values!(
                    count_albums.subscribe_list_count(count_list.clone()),
                    move |count: bae_bridge_albums::BridgeAlbumsListCount| {
                        let own = facts(count.extra).map(|extra| LibraryListCount {
                            rows: count.rows as usize,
                            items: count.items as usize,
                            extra,
                        });
                        own_answer(own, operation, reporter.as_ref())
                    }
                ))
            }),
            sections,
        }
    }
}

impl<Row: 'static> BridgeListQueries<Row, BridgeTransfersListCountExtra> {
    pub fn transfers(
        transfers: Arc<BridgeTransfers>,
        list: BridgeTransfersList,
        reporter: Arc<dyn BugReporter>,
        rows: fn(BridgeTransfersListRows) -> Option<Vec<Row>>,
    ) -> Self {
        let operation = match &list {
            BridgeTransfersList::Downloads => "Read the download list",
            BridgeTransfersList::Storage { .. } => "Read the storage list",
            BridgeTransfersList::PhoneReleases { .. } => "Read the release list",
        };
        let count_transfers = transfers.clone();
        let count_reporter = reporter.clone();
        let count_list = list.clone();
        Self {
            view: Box::new(move |first, last| {
                let reporter = reporter.clone();
                Ok(window!(
                    transfers.subscribe_list_view(list.clone(), first, last),
                    bae_bridge_transfers::BridgeTransfersListView,
                    move |value| own_answer(rows(value), operation, reporter.as_ref())
                ))
            }),
            count: Box::new(move || {
                let reporter = count_reporter.clone();
                let list = count_list.clone();
                Ok(checked_values!(
                    count_transfers.subscribe_list_count(count_list.clone()),
                    move |count: bae_bridge_transfers::BridgeTransfersListCount| {
                        let own =
                            counts_transfers(&list, &count.extra).then_some(LibraryListCount {
                                rows: count.rows as usize,
                                items: count.items as usize,
                                extra: count.extra,
                            });
                        own_answer(own, operation, reporter.as_ref())
                    }
                ))
            }),
            sections: None,
        }
    }
}

impl BridgeListQueries<BridgeImportListItem, BridgeImportListCount> {
    pub fn importing(list: Arc<ImportList>, request: BridgeImportListRequest) -> Self {
        let count_list = list.clone();
        let count_request = request.clone();
        Self {
            view: Box::new(move |first, last| {
                Ok(window!(
                    list.subscribe_list_view(request.clone(), first, last)?,
                    bae_gpui_bae_kit::BridgeImportListWindow,
                    Ok::<_, BridgeError>
                ))
            }),
            count: Box::new(move || {
                Ok(values!(
                    count_list.subscribe_list_count(count_request.clone())?,
                    |count: BridgeImportListCount| {
                        LibraryListCount {
                            rows: count.rows as usize,
                            items: count.rows as usize,
                            extra: count,
                        }
                    }
                ))
            }),
            sections: None,
        }
    }
}

impl BridgeListQueries<BridgeQueueEntry> {
    pub fn upcoming(playback: Arc<BridgePlayback>, shuffled: bool) -> Self {
        let count_playback = playback.clone();
        Self {
            view: Box::new(move |first, last| {
                Ok(window!(
                    playback.subscribe_upcoming_view(shuffled, first, last),
                    bae_bridge_playback::BridgeUpcomingView,
                    Ok::<_, BridgeError>
                ))
            }),
            count: Box::new(move || {
                Ok(values!(count_playback.subscribe_upcoming_count(shuffled), |count: u64| {
                    LibraryListCount { rows: count as usize, items: count as usize, extra: () }
                }))
            }),
            sections: None,
        }
    }
}
