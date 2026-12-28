use std::sync::Arc;

use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeAlbumGridWindowGroup, BridgeError, BridgeMembershipDiscogsPages,
    BridgeRowsOnScreen,
};
use bae_gpui_bae_kit_store::{pulled, PulledSubscription, PulledValues};

/// Where a section of a person's page ends, as a delivery of its list's rows says.
#[derive(Clone, Debug, PartialEq)]
pub enum PersonSectionEnd {
    /// The page shows the list's first rows, this many.
    Shown(usize),
    /// An album or role section of `rows` albums, the library's and then the catalogs', with
    /// where the Discogs data notice under its whole list leads.
    ListedAlbums { rows: usize, discogs_page: Option<url::Url> },
    /// A membership section of `rows` people, with where its Discogs data notice leads.
    Members { rows: usize, discogs_pages: BridgeMembershipDiscogsPages },
}

/// What a delivery of a list's rows says beside them, by the kind of list.
#[derive(Clone, Debug, PartialEq)]
pub enum BesideRows<Mark = ()> {
    /// A list whose window says nothing beside its rows.
    Nothing,
    /// A section of a person's page, and where it ends.
    PersonSection(PersonSectionEnd),
    /// The upcoming list, and the play that filled what's playing from.
    Upcoming { play: Option<i64> },
    /// The album grid.
    AlbumGrid {
        /// Each mark the read of these rows answers for, with the index among the rows of the
        /// marked one, none when they don't contain it.
        marked: Vec<(Mark, Option<usize>)>,
        /// The artists' groups the rows are in, which only the album grid grouped by artist
        /// has.
        groups: Vec<BridgeAlbumGridWindowGroup>,
    },
}

#[derive(Clone, Debug, PartialEq)]
pub struct ListViewDelivery<Row, Mark = ()> {
    pub start: usize,
    pub rows: Vec<Row>,
    /// How many rows further down the list the row the screen keeps on top is
    /// than in the value the screen has; 0 when core has not moved it since.
    pub top_row_moved_by: i64,
    pub beside: BesideRows<Mark>,
}

impl<Row> ListViewDelivery<Row> {
    /// The delivery of a list whose window says nothing beside its rows.
    pub(crate) fn rows_alone(start: usize, rows: Vec<Row>, top_row_moved_by: i64) -> Self {
        Self { start, rows, top_row_moved_by, beside: BesideRows::Nothing }
    }
}

impl<Row, Mark> ListViewDelivery<Row, Mark> {
    pub fn row(&self, position: usize) -> Option<&Row> {
        self.rows.get(position.checked_sub(self.start)?)
    }

    /// The index in `rows` this delivery gives `mark`, none within when the
    /// rows don't contain it, and none at all when it doesn't answer for it.
    pub(crate) fn answer(&self, mark: &Mark) -> Option<Option<usize>>
    where
        Mark: PartialEq,
    {
        let BesideRows::AlbumGrid { marked, .. } = &self.beside else { return None };
        marked.iter().find(|(marked, _)| marked == mark).map(|(_, row)| *row)
    }

    /// The artists' groups `rows` are in, none in a list with no groups.
    pub(crate) fn groups(&self) -> &[BridgeAlbumGridWindowGroup] {
        match &self.beside {
            BesideRows::AlbumGrid { groups, .. } => groups,
            BesideRows::Nothing | BesideRows::PersonSection(_) | BesideRows::Upcoming { .. } => &[],
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LibraryListCount<Extra> {
    pub rows: usize,
    pub items: usize,
    pub extra: Extra,
}

pub struct ListViewQuery<Row, Mark = ()> {
    pub set_visible: Box<dyn Fn(BridgeRowsOnScreen)>,
    /// Say which rows each window's read marks from now on.
    pub set_marks: Box<dyn Fn(Vec<Mark>)>,
    pub values: Arc<PulledValues<ListViewDelivery<Row, Mark>>>,
}

type Open<V> = Box<dyn Fn() -> Result<Arc<PulledValues<V>>, BridgeError>>;
type OpenView<Row, Mark> =
    Box<dyn Fn(BridgeRowsOnScreen) -> Result<ListViewQuery<Row, Mark>, BridgeError>>;

pub struct BridgeListQueries<Row, Extra = (), Sections = (), Mark = ()> {
    pub view: OpenView<Row, Mark>,
    pub count: Open<LibraryListCount<Extra>>,
    pub sections: Option<Open<Sections>>,
}

use bae_bridge::{AppHandle, BridgeList, BridgeListCount, BridgeListRows, BridgeListView};
use bae_bridge_albums::{
    AlbumsListViewSubscription, BridgeAlbumCard, BridgeAlbumMarkedRow, BridgeAlbums,
    BridgeAlbumsList, BridgeAlbumsListCount, BridgeAlbumsListCountExtra, BridgeAlbumsListRows,
    BridgeAlbumsListView, BridgeLibraryBrowseSection,
};
use bae_bridge_playback::{BridgePlayback, BridgeQueueEntry, BridgeUpcomingView};
use bae_bridge_shared::BridgeSortCriterion;
use bae_bridge_transfers::{
    BridgeTransfers, BridgeTransfersList, BridgeTransfersListCount, BridgeTransfersListCountExtra,
    BridgeTransfersListRows, BridgeTransfersListView,
};
use bae_gpui_bae_kit::{
    BridgeImportListCount, BridgeImportListItem, BridgeImportListRequest, BridgeImportListWindow,
    ImportList,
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

/// A list's read of one window of its rows, as core answers it.
pub struct ListWindow<View> {
    pub set_visible: Box<dyn Fn(BridgeRowsOnScreen)>,
    pub values: Arc<PulledValues<View>>,
}

/// The window of one of the bridge's live subscriptions of a list's rows.
macro_rules! list_window {
    ($source:expr) => {{
        let read = $source;
        let visible = read.clone();
        crate::bridge_list_queries::ListWindow {
            set_visible: Box::new(move |rows| visible.set_visible(rows)),
            values: bae_gpui_bae_kit_store::pulled!(read),
        }
    }};
}
pub(crate) use list_window;

/// The app's query of a window of a list whose reads mark no row. `part`
/// answers what core's answer delivers, or why the read fails.
pub(crate) fn unmarked_query<View: 'static, Row: 'static>(
    window: ListWindow<View>,
    part: impl Fn(View) -> Result<ListViewDelivery<Row>, BridgeError> + Send + Sync + 'static,
) -> ListViewQuery<Row> {
    ListViewQuery {
        set_visible: window.set_visible,
        set_marks: Box::new(|_| {}),
        values: checked_values!(window.values, part),
    }
}

/// Core's reads of the History list.
pub(crate) trait HistoryLists: Send + Sync + 'static {
    fn history_window(
        &self,
        list: BridgeList,
        rows: BridgeRowsOnScreen,
    ) -> Result<ListWindow<BridgeListView>, BridgeError>;
    fn history_count(
        &self,
        list: BridgeList,
    ) -> Result<Arc<PulledValues<BridgeListCount>>, BridgeError>;
}

impl HistoryLists for AppHandle {
    fn history_window(
        &self,
        list: BridgeList,
        rows: BridgeRowsOnScreen,
    ) -> Result<ListWindow<BridgeListView>, BridgeError> {
        Ok(list_window!(self.subscribe_list_view(list, rows)?))
    }

    fn history_count(
        &self,
        list: BridgeList,
    ) -> Result<Arc<PulledValues<BridgeListCount>>, BridgeError> {
        Ok(pulled!(self.subscribe_list_count(list)?))
    }
}

/// A window of an albums list, whose read also marks rows.
pub(crate) struct AlbumsWindow {
    pub window: ListWindow<BridgeAlbumsListView>,
    /// Say which cards the window's read marks from now on.
    pub set_marked_cards: Box<dyn Fn(Vec<AlbumCard>)>,
}

/// Core's reads of the albums lists: the album grid, the artists and the
/// composers.
pub(crate) trait AlbumLists: Send + Sync + 'static {
    fn albums_window(&self, list: BridgeAlbumsList, rows: BridgeRowsOnScreen) -> AlbumsWindow;
    fn albums_count(&self, list: BridgeAlbumsList) -> Arc<PulledValues<BridgeAlbumsListCount>>;
    fn album_sections(
        &self,
        sort: Vec<BridgeSortCriterion>,
    ) -> Arc<PulledValues<Vec<BridgeLibraryBrowseSection>>>;
}

impl AlbumLists for BridgeAlbums {
    fn albums_window(&self, list: BridgeAlbumsList, rows: BridgeRowsOnScreen) -> AlbumsWindow {
        let read = self.subscribe_list_view(list, rows);
        let marks = read.clone();
        AlbumsWindow {
            window: list_window!(read),
            set_marked_cards: Box::new(move |cards| set_marked_cards(&marks, cards)),
        }
    }

    fn albums_count(&self, list: BridgeAlbumsList) -> Arc<PulledValues<BridgeAlbumsListCount>> {
        pulled!(self.subscribe_list_count(list))
    }

    fn album_sections(
        &self,
        sort: Vec<BridgeSortCriterion>,
    ) -> Arc<PulledValues<Vec<BridgeLibraryBrowseSection>>> {
        pulled!(self.subscribe_album_sections(sort))
    }
}

/// Core's reads of the transfers' lists: downloads, storage and a phone's
/// releases.
pub(crate) trait TransferLists: Send + Sync + 'static {
    fn transfers_window(
        &self,
        list: BridgeTransfersList,
        rows: BridgeRowsOnScreen,
    ) -> ListWindow<BridgeTransfersListView>;
    fn transfers_count(
        &self,
        list: BridgeTransfersList,
    ) -> Arc<PulledValues<BridgeTransfersListCount>>;
}

impl TransferLists for BridgeTransfers {
    fn transfers_window(
        &self,
        list: BridgeTransfersList,
        rows: BridgeRowsOnScreen,
    ) -> ListWindow<BridgeTransfersListView> {
        list_window!(self.subscribe_list_view(list, rows))
    }

    fn transfers_count(
        &self,
        list: BridgeTransfersList,
    ) -> Arc<PulledValues<BridgeTransfersListCount>> {
        pulled!(self.subscribe_list_count(list))
    }
}

/// What the album grid's window says beside its rows: the rows of the cards it was asked
/// about, and the artists' groups its rows are in.
fn album_grid_beside(view: &mut BridgeAlbumsListView) -> BesideRows<AlbumCard> {
    let marked = std::mem::take(&mut view.marked_rows)
        .into_iter()
        .map(|BridgeAlbumMarkedRow { card, row }| {
            let BridgeAlbumCard { album_id, section_id } = card;
            (AlbumCard { album_id, section_id }, row.map(|row| row.index as usize))
        })
        .collect();
    BesideRows::AlbumGrid { marked, groups: std::mem::take(&mut view.groups) }
}

/// Have the album list's window say which of its rows are `cards`.
fn set_marked_cards(view: &Arc<AlbumsListViewSubscription>, cards: Vec<AlbumCard>) {
    let cards = cards
        .into_iter()
        .map(|AlbumCard { album_id, section_id }| BridgeAlbumCard { album_id, section_id });
    view.set_marked_cards(cards.collect());
}

impl<Row: 'static> BridgeListQueries<Row, HistoryCountExtra> {
    pub(crate) fn history(
        handle: Arc<impl HistoryLists>,
        member: Option<String>,
        reporter: BugReports,
        rows: fn(BridgeListRows) -> Option<Vec<Row>>,
    ) -> Self {
        let count_handle = handle.clone();
        let list = BridgeList::History { member: member.clone() };
        let count_list = list.clone();
        Self::unmarked(
            "Read History",
            reporter,
            move |on_screen| handle.history_window(list.clone(), on_screen),
            move |value: BridgeListView| (value.start, rows(value.rows), value.top_row_moved_by),
            move || count_handle.history_count(count_list.clone()),
            move |count: BridgeListCount| {
                let own = HistoryCountExtra::read_for(member.as_deref(), count.extra);
                (count.rows, count.items, own)
            },
        )
    }
}

impl<Row: 'static, Extra: 'static>
    BridgeListQueries<Row, Extra, Vec<BridgeLibraryBrowseSection>, AlbumCard>
{
    /// `facts` takes the list's own facts out of its count's.
    pub(crate) fn albums(
        albums: Arc<impl AlbumLists>,
        list: BridgeAlbumsList,
        reporter: BugReports,
        rows: fn(BridgeAlbumsListRows) -> Option<Vec<Row>>,
        facts: fn(BridgeAlbumsListCountExtra) -> Option<Extra>,
    ) -> Self {
        type Beside = fn(&mut BridgeAlbumsListView) -> BesideRows<AlbumCard>;
        let (operation, beside): (_, Beside) = match &list {
            BridgeAlbumsList::AlbumGrid { .. } => ("Read the album grid", album_grid_beside),
            BridgeAlbumsList::Artists { .. } => ("Read the artist list", |_| BesideRows::Nothing),
            BridgeAlbumsList::Composers { .. } => {
                ("Read the composer list", |_| BesideRows::Nothing)
            }
        };
        let sections: Option<Open<Vec<BridgeLibraryBrowseSection>>> = match &list {
            BridgeAlbumsList::AlbumGrid { sort, group_by_artist: true } => {
                let albums = albums.clone();
                let sort = sort.clone();
                Some(Box::new(move || Ok(albums.album_sections(sort.clone()))))
            }
            _ => None,
        };
        let count_albums = albums.clone();
        let count_reporter = reporter.clone();
        let count_list = list.clone();
        Self {
            view: Box::new(move |on_screen| {
                let reporter = reporter.clone();
                let AlbumsWindow { window, set_marked_cards } =
                    albums.albums_window(list.clone(), on_screen);
                Ok(ListViewQuery {
                    set_visible: window.set_visible,
                    set_marks: set_marked_cards,
                    values: checked_values!(
                        window.values,
                        move |mut value: BridgeAlbumsListView| Ok(ListViewDelivery {
                            start: value.start as usize,
                            top_row_moved_by: value.top_row_moved_by,
                            beside: beside(&mut value),
                            rows: own_answer(rows(value.rows), operation, &reporter)?,
                        })
                    ),
                })
            }),
            count: Box::new(move || {
                Ok(own_count(
                    count_albums.albums_count(count_list.clone()),
                    operation,
                    count_reporter.clone(),
                    move |count: BridgeAlbumsListCount| {
                        (count.rows, count.items, facts(count.extra))
                    },
                ))
            }),
            sections,
        }
    }
}

impl<Row: 'static> BridgeListQueries<Row, BridgeTransfersListCountExtra> {
    pub(crate) fn transfers(
        transfers: Arc<impl TransferLists>,
        list: BridgeTransfersList,
        reporter: BugReports,
        rows: fn(BridgeTransfersListRows) -> Option<Vec<Row>>,
    ) -> Self {
        let operation = match &list {
            BridgeTransfersList::Downloads => "Read the download list",
            BridgeTransfersList::Storage { .. } => "Read the storage list",
            BridgeTransfersList::PhoneReleases { .. } => "Read the release list",
        };
        let count_transfers = transfers.clone();
        let count_list = list.clone();
        let counted_list = list.clone();
        Self::unmarked(
            operation,
            reporter,
            move |on_screen| Ok(transfers.transfers_window(list.clone(), on_screen)),
            move |value: BridgeTransfersListView| {
                (value.start, rows(value.rows), value.top_row_moved_by)
            },
            move || Ok(count_transfers.transfers_count(count_list.clone())),
            move |count: BridgeTransfersListCount| {
                let own = counts_transfers(&counted_list, &count.extra).then_some(count.extra);
                (count.rows, count.items, own)
            },
        )
    }
}

impl<Row: 'static, Extra: 'static> BridgeListQueries<Row, Extra> {
    /// A list whose reads mark no row and answer in records that each list of their component
    /// shares, out of which `shown` takes a window's start, its rows and how far its top row
    /// moved, and `counted` the count's rows, items and facts. A read that answered another list's
    /// rows or facts fails, and `reporter` hears of it as `operation`.
    fn unmarked<View: 'static, Count: 'static>(
        operation: &'static str,
        reporter: BugReports,
        window: impl Fn(BridgeRowsOnScreen) -> Result<ListWindow<View>, BridgeError> + 'static,
        shown: impl Fn(View) -> (u64, Option<Vec<Row>>, i64) + Clone + Send + Sync + 'static,
        counts: impl Fn() -> Result<Arc<PulledValues<Count>>, BridgeError> + 'static,
        counted: impl Fn(Count) -> (u64, u64, Option<Extra>) + Clone + Send + Sync + 'static,
    ) -> Self {
        let count_reporter = reporter.clone();
        Self {
            view: Box::new(move |on_screen| {
                let (reporter, shown) = (reporter.clone(), shown.clone());
                Ok(unmarked_query(window(on_screen)?, move |value: View| {
                    let (start, rows, top_row_moved_by) = shown(value);
                    let rows = own_answer(rows, operation, &reporter)?;
                    Ok(ListViewDelivery::rows_alone(start as usize, rows, top_row_moved_by))
                }))
            }),
            count: Box::new(move || {
                let reporter = count_reporter.clone();
                Ok(own_count(counts()?, operation, reporter, counted.clone()))
            }),
            sections: None,
        }
    }
}

/// A list's count read as the app counts it, out of core's rows, items and the list's own facts,
/// which `counted` takes from each answer. The read fails when the answer has another list's facts.
fn own_count<Count: 'static, Extra: 'static>(
    counts: Arc<PulledValues<Count>>,
    operation: &'static str,
    reporter: BugReports,
    counted: impl Fn(Count) -> (u64, u64, Option<Extra>) + Send + Sync + 'static,
) -> Arc<PulledValues<LibraryListCount<Extra>>> {
    checked_values!(counts, move |count: Count| {
        let (rows, items, extra) = counted(count);
        let own = extra.map(|extra| LibraryListCount {
            rows: rows as usize,
            items: items as usize,
            extra,
        });
        own_answer(own, operation, &reporter)
    })
}

impl BridgeListQueries<BridgeImportListItem, BridgeImportListCount> {
    pub fn importing(list: Arc<ImportList>, request: BridgeImportListRequest) -> Self {
        let count_list = list.clone();
        let count_request = request.clone();
        Self {
            view: Box::new(move |on_screen| {
                let window = list_window!(list.subscribe_list_view(request.clone(), on_screen)?);
                Ok(unmarked_query(window, |value: BridgeImportListWindow| {
                    let start = value.start as usize;
                    Ok(ListViewDelivery::rows_alone(start, value.rows, value.top_row_moved_by))
                }))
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
            view: Box::new(move |on_screen| {
                let window = list_window!(playback.subscribe_upcoming_view(shuffled, on_screen));
                Ok(unmarked_query(window, |value: BridgeUpcomingView| {
                    let BridgeUpcomingView { start, play, rows, top_row_moved_by } = value;
                    let beside = BesideRows::Upcoming { play };
                    Ok(ListViewDelivery { start: start as usize, rows, top_row_moved_by, beside })
                }))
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
