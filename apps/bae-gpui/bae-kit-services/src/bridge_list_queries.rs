use std::{ops::Range, sync::Arc};

use bae_gpui_bae_kit::{BridgeError, BugReporter};
use bae_gpui_bae_kit_store::PulledValues;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListViewDelivery<Row> {
    pub start: usize,
    pub rows: Vec<Row>,
}

impl<Row> ListViewDelivery<Row> {
    pub fn row(&self, position: usize) -> Option<&Row> {
        self.rows.get(position.checked_sub(self.start)?)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryListCount<Extra> {
    pub rows: usize,
    pub items: usize,
    pub extra: Extra,
}

pub struct ListViewQuery<Row> {
    pub set_visible: Box<dyn Fn(u64, u64)>,
    pub values: Arc<PulledValues<ListViewDelivery<Row>>>,
}

impl<Row> ListViewQuery<Row> {
    pub(crate) fn report(&self, range: &Range<usize>) {
        (self.set_visible)(range.start as u64, (range.end - 1) as u64);
    }
}

type Open<V> = Box<dyn Fn() -> Result<Arc<PulledValues<V>>, BridgeError>>;
type OpenView<Row> = Box<dyn Fn(u64, u64) -> Result<ListViewQuery<Row>, BridgeError>>;

pub struct BridgeListQueries<Row, Extra = (), Sections = ()> {
    pub view: OpenView<Row>,
    pub count: Open<LibraryListCount<Extra>>,
    pub sections: Option<Open<Sections>>,
}

use bae_bridge::{AppHandle, BridgeList, BridgeListCountExtra, BridgeListRows};
use bae_bridge_albums::{
    BridgeAlbums, BridgeAlbumsList, BridgeAlbumsListCountExtra, BridgeAlbumsListRows,
    BridgeLibraryBrowseSection,
};
use bae_bridge_playback::{BridgePlayback, BridgeQueueEntry};
use bae_bridge_transfers::{
    BridgeTransfers, BridgeTransfersList, BridgeTransfersListCountExtra, BridgeTransfersListRows,
};
use bae_gpui_bae_kit::{
    BridgeImportListCount, BridgeImportListItem, BridgeImportListRequest, ImportList,
};

use crate::list_answers::{counts_albums, counts_history, counts_transfers, own_answer};

macro_rules! values {
    ($source:expr, $map:expr) => {{
        let source = $source;
        let cancel = source.clone();
        let map = Arc::new($map);
        PulledValues::new(
            move || {
                let read = source.clone();
                let map = map.clone();
                async move { read.next().await.map(|value| map(value)) }
            },
            move || cancel.clone().cancel(),
        )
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

/// `rows` answers the rows of a window, or why the read fails.
macro_rules! window {
    ($source:expr, $view:ty, $rows:expr) => {{
        let source = $source;
        let visible = source.clone();
        let rows = $rows;
        let values = checked_values!(source, move |value: $view| Ok(ListViewDelivery {
            start: value.start as usize,
            rows: rows(value.rows)?,
        }));
        ListViewQuery {
            set_visible: Box::new(move |first, last| visible.set_visible(first, last)),
            values,
        }
    }};
}

impl<Row: 'static> BridgeListQueries<Row, BridgeListCountExtra> {
    pub fn history(
        handle: Arc<AppHandle>,
        list: BridgeList,
        reporter: Arc<dyn BugReporter>,
        rows: fn(BridgeListRows) -> Option<Vec<Row>>,
    ) -> Self {
        let count_handle = handle.clone();
        let count_reporter = reporter.clone();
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
                let list = count_list.clone();
                Ok(checked_values!(
                    count_handle.subscribe_list_count(count_list.clone())?,
                    move |count: bae_bridge::BridgeListCount| {
                        let own = counts_history(&list, &count.extra).then_some(LibraryListCount {
                            rows: count.rows as usize,
                            items: count.items as usize,
                            extra: count.extra,
                        });
                        own_answer(own, "Read History", reporter.as_ref())
                    }
                ))
            }),
            sections: None,
        }
    }
}

impl<Row: 'static>
    BridgeListQueries<Row, BridgeAlbumsListCountExtra, Vec<BridgeLibraryBrowseSection>>
{
    pub fn albums(
        albums: Arc<BridgeAlbums>,
        list: BridgeAlbumsList,
        reporter: Arc<dyn BugReporter>,
        rows: fn(BridgeAlbumsListRows) -> Option<Vec<Row>>,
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
                    bae_bridge_albums::BridgeAlbumsListView,
                    move |value| own_answer(rows(value), operation, reporter.as_ref())
                ))
            }),
            count: Box::new(move || {
                let reporter = count_reporter.clone();
                let list = count_list.clone();
                Ok(checked_values!(
                    count_albums.subscribe_list_count(count_list.clone()),
                    move |count: bae_bridge_albums::BridgeAlbumsListCount| {
                        let own = counts_albums(&list, &count.extra).then_some(LibraryListCount {
                            rows: count.rows as usize,
                            items: count.items as usize,
                            extra: count.extra,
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
