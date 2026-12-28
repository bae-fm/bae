use std::sync::{Arc, Mutex};

use bae_bridge::{
    BridgeList, BridgeListCount, BridgeListCountExtra, BridgeListRows, BridgeListView,
};
use bae_bridge_albums::{
    BridgeAlbumsList, BridgeAlbumsListCount, BridgeAlbumsListCountExtra, BridgeAlbumsListRows,
    BridgeAlbumsListView, BridgeLibraryBrowseSection,
};
use bae_bridge_people::{
    BridgeCataloguedSection, BridgeListedRows, BridgePeopleList, BridgePeopleListCount,
    BridgePeopleListRows, BridgePeopleListView,
};
use bae_bridge_shared::{BridgeSortCriterion, BridgeSortDirection};
use bae_bridge_transfers::{
    BridgeStorageFilter, BridgeStorageSort, BridgeStorageSortField, BridgeTransfersList,
    BridgeTransfersListCount, BridgeTransfersListCountExtra, BridgeTransfersListRows,
    BridgeTransfersListView,
};
use bae_gpui_bae_kit::{
    diagnostics::BugReports, BridgeError, BridgeErrorCategory, BridgeRowsOnScreen, BugReporter,
    ErrorFields, PanicDetails,
};
use bae_gpui_bae_kit_store::{PulledSubscription, PulledValues, UnansweredCount};
use gpui::{block_on, AppContext, TestAppContext};

use super::*;
use crate::bridge_list_queries::{
    AlbumLists, AlbumsWindow, HistoryLists, ListWindow, TransferLists,
};
use crate::people_reads::{
    merge_candidates as merge_finder, people_list, ListingWindow, PeopleLists, PeopleWindow,
};
use crate::{BridgeListQueries, HistoryCountExtra, PaginatedList};

#[derive(Default)]
struct Reports(Mutex<Vec<String>>);

impl BugReporter for Reports {
    fn report(&self, operation: &str, _: &str, _: &ErrorFields) {
        self.0.lock().unwrap().push(operation.to_owned());
    }

    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>) {
        self.report(operation, &panic.upload_description(), &ErrorFields::default());
    }
}

impl Reports {
    fn operations(&self) -> Vec<String> {
        self.0.lock().unwrap().clone()
    }
}

fn assert_bug<T>(answer: Result<T, BridgeError>) {
    assert!(matches!(
        answer,
        Err(BridgeError::Diagnostic { category: BridgeErrorCategory::Internal, .. })
    ));
}

/// Another list's answer fails the read, and the reporter hears of it once.
fn assert_refused<Row>(rows: Option<Vec<Row>>) {
    let reports = Arc::new(Reports::default());
    assert_bug(own_answer(rows, "Read a list", &BugReports::new(reports.clone())));
    assert_eq!(reports.operations(), ["Read a list"]);
}

/// A read whose every pull answers `value`.
fn answers<Value: 'static>(value: fn() -> Value) -> Arc<PulledValues<Value>> {
    PulledValues::new(move || async move { Ok(value()) }, || async { Ok(()) })
}

/// The rows from `first` to `last` of a screen that keeps no top row.
fn on_screen(first: u64, last: u64) -> BridgeRowsOnScreen {
    BridgeRowsOnScreen { first, last, keeps_top_row: false }
}

fn window_of<View: 'static>(view: fn() -> View) -> ListWindow<View> {
    ListWindow { set_visible: Box::new(|_| {}), values: answers(view) }
}

/// The list's window is a failed read, reported under `operation`.
fn assert_window_refused<Row: 'static, Extra, Sections, Mark: 'static>(
    queries: &BridgeListQueries<Row, Extra, Sections, Mark>,
    reports: &Reports,
    operation: &'static str,
) {
    let window = (queries.view)(on_screen(0, 1)).unwrap();
    assert_bug(block_on(PulledSubscription::next(window.values)));
    assert_eq!(reports.operations(), [operation]);
}

/// The list's window and its count are both failed reads, each reported under
/// `operation`.
fn assert_both_reads_refused<Row: 'static, Extra: 'static, Sections, Mark: 'static>(
    queries: &BridgeListQueries<Row, Extra, Sections, Mark>,
    reports: &Reports,
    operation: &'static str,
) {
    assert_window_refused(queries, reports, operation);
    assert_bug(block_on(PulledSubscription::next((queries.count)().unwrap())));
    assert_eq!(reports.operations(), [operation, operation]);
}

#[test]
fn a_list_takes_its_own_rows_without_a_report() {
    let reports = Arc::new(Reports::default());
    let rows = storage(BridgeTransfersListRows::Storage { rows: Vec::new() });

    let answer = own_answer(rows, "Read a list", &BugReports::new(reports.clone()));

    assert_eq!(answer, Ok(Vec::new()));
    assert!(reports.operations().is_empty());
}

/// A library whose History answers the album search's rows, and a count of no
/// person's plays.
struct OtherHistory;

impl HistoryLists for OtherHistory {
    fn history_window(
        &self,
        _: BridgeList,
        _: BridgeRowsOnScreen,
    ) -> Result<ListWindow<BridgeListView>, BridgeError> {
        Ok(window_of(|| BridgeListView {
            start: 0,
            rows: BridgeListRows::SearchAlbums { rows: Vec::new() },
            top_row_moved_by: 0,
        }))
    }

    fn history_count(
        &self,
        _: BridgeList,
    ) -> Result<Arc<PulledValues<BridgeListCount>>, BridgeError> {
        Ok(answers(|| BridgeListCount { rows: 0, items: 0, extra: BridgeListCountExtra::None }))
    }
}

#[test]
fn history_refuses_another_lists_rows() {
    let reports = Arc::new(Reports::default());
    let queries = BridgeListQueries::history(
        Arc::new(OtherHistory),
        None,
        BugReports::new(reports.clone()),
        history,
    );

    assert_both_reads_refused(&queries, &reports, "Read History");
}

/// A library whose albums lists answer the artists' rows, and a count of a
/// list that isn't the album grid.
struct OtherAlbums;

impl AlbumLists for OtherAlbums {
    fn albums_window(&self, _: BridgeAlbumsList, _: BridgeRowsOnScreen) -> AlbumsWindow {
        AlbumsWindow {
            window: window_of(|| BridgeAlbumsListView {
                start: 0,
                rows: BridgeAlbumsListRows::Artists { rows: Vec::new() },
                groups: Vec::new(),
                marked_rows: Vec::new(),
                top_row_moved_by: 0,
            }),
            set_marked_cards: Box::new(|_| {}),
        }
    }

    fn albums_count(&self, _: BridgeAlbumsList) -> Arc<PulledValues<BridgeAlbumsListCount>> {
        answers(|| BridgeAlbumsListCount {
            rows: 0,
            items: 0,
            extra: BridgeAlbumsListCountExtra::None,
        })
    }

    fn album_sections(
        &self,
        _: Vec<BridgeSortCriterion>,
    ) -> Arc<PulledValues<Vec<BridgeLibraryBrowseSection>>> {
        panic!("the test reads no sections")
    }
}

#[test]
fn the_albums_lists_refuse_another_lists_rows() {
    let reports = Arc::new(Reports::default());
    let queries = BridgeListQueries::albums(
        Arc::new(OtherAlbums),
        BridgeAlbumsList::AlbumGrid { sort: Vec::new(), group_by_artist: false },
        BugReports::new(reports.clone()),
        albums,
        album_grid_facts,
    );

    assert_both_reads_refused(&queries, &reports, "Read the album grid");
    assert_refused(artists(BridgeAlbumsListRows::Composers { rows: Vec::new() }));
    assert_refused(composers(BridgeAlbumsListRows::Albums { rows: Vec::new() }));
}

/// A library whose transfers' lists answer the downloads' rows and count.
struct OtherTransfers;

impl TransferLists for OtherTransfers {
    fn transfers_window(
        &self,
        _: BridgeTransfersList,
        _: BridgeRowsOnScreen,
    ) -> ListWindow<BridgeTransfersListView> {
        window_of(|| BridgeTransfersListView {
            start: 0,
            rows: BridgeTransfersListRows::Downloads { rows: Vec::new() },
            top_row_moved_by: 0,
        })
    }

    fn transfers_count(
        &self,
        _: BridgeTransfersList,
    ) -> Arc<PulledValues<BridgeTransfersListCount>> {
        answers(|| BridgeTransfersListCount {
            rows: 0,
            items: 0,
            extra: BridgeTransfersListCountExtra::None,
        })
    }
}

/// The Storage Manager's list of each release, by album title.
fn storage_list() -> BridgeTransfersList {
    BridgeTransfersList::Storage {
        sort: BridgeStorageSort {
            field: BridgeStorageSortField::AlbumTitle,
            direction: BridgeSortDirection::Ascending,
        },
        filter: BridgeStorageFilter::All,
        search: String::new(),
    }
}

#[test]
fn the_storage_list_refuses_another_lists_rows() {
    let reports = Arc::new(Reports::default());
    let queries = BridgeListQueries::transfers(
        Arc::new(OtherTransfers),
        storage_list(),
        BugReports::new(reports.clone()),
        storage,
    );

    assert_both_reads_refused(&queries, &reports, "Read the storage list");
}

/// A read that answers `value` once, and then nothing.
fn answers_once<Value: Send + 'static>(value: Value) -> Arc<PulledValues<Value>> {
    let value = Mutex::new(Some(value));
    PulledValues::new(
        move || {
            let value = value.lock().unwrap().take();
            async move {
                match value {
                    Some(value) => Ok(value),
                    None => std::future::pending().await,
                }
            }
        },
        || async { Ok(()) },
    )
}

/// A library whose Storage Manager list has its own rows, none, and a count without its total
/// size.
struct CountWithoutTotal;

impl TransferLists for CountWithoutTotal {
    fn transfers_window(
        &self,
        _: BridgeTransfersList,
        _: BridgeRowsOnScreen,
    ) -> ListWindow<BridgeTransfersListView> {
        let view = BridgeTransfersListView {
            start: 0,
            rows: BridgeTransfersListRows::Storage { rows: Vec::new() },
            top_row_moved_by: 0,
        };
        ListWindow { set_visible: Box::new(|_| {}), values: answers_once(view) }
    }

    fn transfers_count(
        &self,
        _: BridgeTransfersList,
    ) -> Arc<PulledValues<BridgeTransfersListCount>> {
        let extra = BridgeTransfersListCountExtra::None;
        answers_once(BridgeTransfersListCount { rows: 0, items: 0, extra })
    }
}

#[gpui::test]
fn a_count_without_its_total_shows_as_failed(cx: &mut TestAppContext) {
    let reports = Arc::new(Reports::default());
    let queries = BridgeListQueries::transfers(
        Arc::new(CountWithoutTotal),
        storage_list(),
        BugReports::new(reports.clone()),
        storage,
    );
    let list = cx.new(|_| {
        PaginatedList::new(queries, UnansweredCount::default(), |error| panic!("{error}"))
    });

    list.update(cx, |list, cx| list.open(cx));
    cx.run_until_parked();

    list.read_with(cx, |list, _| {
        assert_bug(list.initial_error().cloned().map_or(Ok(()), Err));
        // The count carries the total size, so the list has none.
        assert!(list.count().is_none());
    });
    assert_eq!(reports.operations(), ["Read the storage list"]);
}

#[test]
fn the_people_lists_refuse_another_lists_rows() {
    let other = || BridgePeopleListRows::ComposerPage { rows: Vec::new() };
    assert_refused(artist_search(other()));
    assert_refused(person_members(other()));
    assert_refused(merge_candidates(other()));
    // A person's albums and works answer in a listing's rows.
    let albums = BridgeListedRows::Albums { rows: Vec::new(), count: 0, discogs_page: None };
    assert_refused(listed_works(albums));
    let works = BridgeListedRows::Works { rows: Vec::new(), shown: 0 };
    assert_refused(listed_albums(works));

    let reports = Arc::new(Reports::default());
    let queries = people_list(
        Arc::new(PeopleRows(|| BridgePeopleListRows::ComposerPage { rows: Vec::new() })),
        BridgePeopleList::ArtistSearch { text: String::new() },
        BugReports::new(reports.clone()),
        artist_search,
    );
    assert_window_refused(&queries, &reports, "Read the artist search");
}

#[test]
fn another_lists_count_is_not_a_lists_own() {
    assert_eq!(HistoryCountExtra::read_for(None, BridgeListCountExtra::None), None);
    assert_eq!(no_facts(BridgeAlbumsListCountExtra::None), Some(()));
    assert_eq!(album_grid_facts(BridgeAlbumsListCountExtra::None), None);
    let grid = BridgeAlbumsListCountExtra::AlbumGrid {
        can_shuffle: true,
        grouped: false,
        every_card_shows_artist_line: true,
    };
    assert_eq!(no_facts(grid), None);
    let downloads = BridgeTransfersList::Downloads;
    assert!(counts_transfers(&downloads, &BridgeTransfersListCountExtra::None));
    let storage = BridgeTransfersListCountExtra::Storage { total_size: 0, searching: false };
    assert!(!counts_transfers(&downloads, &storage));
}

/// A people bridge whose every window holds the same rows.
struct PeopleRows(fn() -> BridgePeopleListRows);

impl PeopleLists for PeopleRows {
    fn people_window(
        &self,
        _: BridgePeopleList,
        _: BridgeRowsOnScreen,
    ) -> Result<PeopleWindow, BridgeError> {
        let rows = self.0;
        Ok(PeopleWindow {
            set_visible: Box::new(|_| {}),
            values: PulledValues::new(
                move || async move {
                    Ok(BridgePeopleListView { start: 0, rows: rows(), top_row_moved_by: 0 })
                },
                || async { Ok(()) },
            ),
        })
    }

    fn people_count(
        &self,
        _: BridgePeopleList,
    ) -> Result<Arc<PulledValues<BridgePeopleListCount>>, BridgeError> {
        panic!("the test reads no count")
    }

    fn listing_window(
        &self,
        _: String,
        _: BridgeCataloguedSection,
        _: BridgeRowsOnScreen,
    ) -> Result<ListingWindow, BridgeError> {
        panic!("the test reads no listing")
    }

    fn listing_count(
        &self,
        _: String,
        _: BridgeCataloguedSection,
    ) -> Result<Arc<PulledValues<BridgePeopleListCount>>, BridgeError> {
        panic!("the test reads no listing")
    }
}

#[test]
fn a_window_of_another_lists_rows_is_a_failed_read_and_a_reported_bug() {
    let reports = Arc::new(Reports::default());
    let rows = || BridgePeopleListRows::ArtistSearch { rows: Vec::new() };
    let reads = merge_finder(
        Arc::new(PeopleRows(rows)),
        "person".into(),
        "text".into(),
        BugReports::new(reports.clone()),
    );

    let window = (reads.view)(on_screen(0, 10)).unwrap();
    assert_bug(block_on(PulledSubscription::next(window.values)));
    assert_eq!(reports.operations(), ["Read the merge finder"]);
}
