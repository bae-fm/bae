use std::sync::{Arc, Mutex};

use bae_bridge::{BridgeListCountExtra, BridgeListRows};
use bae_bridge_albums::{BridgeAlbumsListCountExtra, BridgeAlbumsListRows};
use bae_bridge_people::{
    BridgePeopleList, BridgePeopleListCount, BridgePeopleListRows, BridgePeopleListView,
};
use bae_bridge_transfers::{
    BridgeTransfersList, BridgeTransfersListCountExtra, BridgeTransfersListRows,
};
use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory, BugReporter, PanicDetails};
use bae_gpui_bae_kit_store::{PulledSubscription, PulledValues};
use gpui::block_on;

use super::*;
use crate::people_reads::{merge_candidates as merge_finder, PeopleLists, PeopleWindow};
use crate::HistoryCountExtra;

#[derive(Default)]
struct Reports(Mutex<Vec<String>>);

impl BugReporter for Reports {
    fn report(&self, operation: &str, _: &str) {
        self.0.lock().unwrap().push(operation.to_owned());
    }

    fn report_panic(&self, operation: &str, panic: PanicDetails<'_>) {
        self.report(operation, &panic.upload_description());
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
    let reports = Reports::default();
    assert_bug(own_answer(rows, "Read a list", &reports));
    assert_eq!(reports.operations(), ["Read a list"]);
}

#[test]
fn a_list_takes_its_own_rows_without_a_report() {
    let reports = Reports::default();
    let rows = storage(BridgeTransfersListRows::Storage { rows: Vec::new() });

    assert_eq!(own_answer(rows, "Read a list", &reports), Ok(Vec::new()));
    assert!(reports.operations().is_empty());
}

#[test]
fn history_refuses_another_lists_rows() {
    assert_refused(history(BridgeListRows::SearchAlbums { rows: Vec::new() }));
}

#[test]
fn the_albums_lists_refuse_another_lists_rows() {
    assert_refused(albums(BridgeAlbumsListRows::Artists { rows: Vec::new() }));
    assert_refused(artists(BridgeAlbumsListRows::Composers { rows: Vec::new() }));
    assert_refused(composers(BridgeAlbumsListRows::Albums { rows: Vec::new() }));
}

#[test]
fn the_storage_list_refuses_another_lists_rows() {
    assert_refused(storage(BridgeTransfersListRows::Downloads { rows: Vec::new() }));
}

#[test]
fn the_people_lists_refuse_another_lists_rows() {
    let other = || BridgePeopleListRows::ComposerPage { rows: Vec::new() };
    assert_refused(artist_search(other()));
    assert_refused(person_albums(other()));
    assert_refused(person_members(other()));
    assert_refused(person_works(other()));
    assert_refused(merge_candidates(other()));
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

/// A people bridge whose every window holds the artist search's rows.
struct ArtistSearchRows;

impl PeopleLists for ArtistSearchRows {
    fn people_window(
        &self,
        _: BridgePeopleList,
        _: u64,
        _: u64,
    ) -> Result<PeopleWindow, BridgeError> {
        Ok(PeopleWindow {
            set_visible: Box::new(|_, _| {}),
            values: PulledValues::new(
                || async {
                    Ok(BridgePeopleListView {
                        start: 0,
                        rows: BridgePeopleListRows::ArtistSearch { rows: Vec::new() },
                    })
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
}

#[test]
fn a_window_of_another_lists_rows_is_a_failed_read_and_a_reported_bug() {
    let reports = Arc::new(Reports::default());
    let reads =
        merge_finder(Arc::new(ArtistSearchRows), "person".into(), "text".into(), reports.clone());

    let window = (reads.view)(0, 10).unwrap();
    assert_bug(block_on(PulledSubscription::next(window.values)));
    assert_eq!(reports.operations(), ["Read the merge finder"]);
}
