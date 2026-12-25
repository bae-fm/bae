//! The libraries of the Import boards: the main window's library that syncs to S3, with the
//! watched folder's releases and what the pane reads of the folders that a board opens.

mod find_online;
mod panes;
mod rows;

use std::sync::{Arc, Mutex};

use bae_gpui_bae_kit::{
    BridgeCandidateAction, BridgeCoverImageSource, BridgeDiscogsTokenStatus, BridgeError,
    BridgeErrorCategory, BridgeFolderScanStatus, BridgeFolderScans, BridgeImportCounts,
    BridgeImportFastValue, BridgeImportFastValueChange, BridgeImportListCount,
    BridgeImportListFolds, BridgeImportListItem, BridgeImportListOpening, BridgeImportListOrder,
    BridgeImportListRequest, BridgeImportListView, BridgeImportListViewChange,
    BridgeImportQueueSummary, BridgeLookupCatalog, BridgeLookupCatalogSetting, BridgePendingFilter,
    BridgePendingFilterEntry, BridgePictureFit, BridgeRecordedStorage, BridgeReleaseUploadTransfer,
    BridgeSelectionActionProgress, BridgeSelectionOffer, BridgeSelectionSummary,
    BridgeSingleSelection, BridgeSourceAvailability, BridgeStorageLocation, BridgeSyncIndicator,
    BridgeTransfersFastValue, BridgeTransfersFastValueChange, BridgeTriageTab,
    BridgeTriageTabCounts, BridgeUnwatchedCause, BridgeUnwatchedReason, BridgeUploadBar,
    BridgeWatchedFolder, BridgeWatchedFolderScanStatus,
};
use bae_gpui_fake_core::{
    with_storage, FakeBridgeHost, FakeCandidate, FakeCandidates, FakeImportListPage, FakeLibrary,
};

use crate::{board_picture_bytes, main_window};

pub use find_online::{copper_sky, low_tide_hours_matches, winter_kitchen, Matches};
pub use panes::{
    field_recordings, low_tide_hours_in_library, northbound, northbound_imported, untitled,
};
pub use rows::{Folder, FoundList, Northbound};

/// The pictures of the folders that the list and the pane draw, each with the board picture it
/// is.
const PICTURES: [(&str, &str); 12] = [
    ("Field Recordings", "Field Recordings"),
    ("Low Tide Hours", "Low Tide Hours"),
    ("Copper Sky", "Copper Sky"),
    ("Small Hours", "Small Hours"),
    ("Winter Kitchen", "Winter Kitchen"),
    ("Northbound", "Northbound"),
    ("Northbound back", "Northbound"),
    ("Long Weekend", "Long Weekend"),
    ("Paper Lanterns", "Paper Lanterns"),
    ("Driftwood", "Driftwood"),
    ("Glass Harbor", "Glass Harbor"),
    ("Late Arrivals", "Late Arrivals"),
];

/// What the Found tab counts.
const TABS: BridgeTriageTabCounts = BridgeTriageTabCounts { pending: 10, done: 4, skipped: 2 };

/// The list on `tab` as the app first asks it.
fn request(tab: BridgeTriageTab) -> BridgeImportListRequest {
    BridgeImportListRequest {
        view: BridgeImportListView {
            tab,
            filter_text: String::new(),
            pending_filter: BridgePendingFilter::All,
            order: BridgeImportListOrder::NewestFirst,
        },
        folds: BridgeImportListFolds::Only { groups: Vec::new() },
    }
}

/// The keys of `folders` in the order the app sends a selection.
fn keys(folders: &[Folder]) -> Vec<Vec<u8>> {
    let mut keys: Vec<_> = folders.iter().map(|folder| folder.key()).collect();
    keys.sort();
    keys
}

fn page(rows: Vec<BridgeImportListItem>) -> FakeImportListPage {
    let count = BridgeImportListCount { rows: rows.len() as u64, narrowed: None, tabs: TABS };
    FakeImportListPage { rows, count }
}

/// The main window's library, which syncs to S3 and asks both catalogs, with every picture of
/// the boards.
fn library() -> FakeLibrary {
    let mut library = main_window::library();
    library.seed = Ok(with_storage(BridgeRecordedStorage {
        location: Some(BridgeStorageLocation::S3 {
            bucket: "my-bucket".into(),
            region: "us-east-1".into(),
            endpoint: None,
            profile: None,
        }),
        access: None,
    }));
    let config = library.config.as_mut().expect("the fixture has settings");
    config.lookup_catalogs = [BridgeLookupCatalog::MusicBrainz, BridgeLookupCatalog::Discogs]
        .map(|catalog| BridgeLookupCatalogSetting {
            catalog,
            availability: BridgeSourceAvailability::On,
            can_change: true,
        })
        .into();
    config.discogs_token_status = BridgeDiscogsTokenStatus::Valid;
    config.discogs_usable = true;
    for (name, art) in PICTURES {
        let source = BridgeCoverImageSource::Local { file: rows::scanned(name) };
        library.images.answer_picture_at_every_size(&source, Ok(Some(board_picture_bytes(art))));
    }
    for art in ["Low Tide Hours", "Copper Sky"] {
        let source = panes::catalog_cover(art);
        library.images.answer_picture_at_every_size(&source, Ok(Some(board_picture_bytes(art))));
    }
    library
}

/// The library of `library` that watches a folder, whose tabs list `found`, `imported` and
/// `skipped`, and whose pane reads `candidates`. `selections` are the sets of folders a scene
/// selects on its way, each of which the selection read answers.
fn watching(
    library: &mut FakeLibrary,
    found: Vec<BridgeImportListItem>,
    candidates: FakeCandidates,
    selections: &[(Vec<Folder>, Vec<BridgeSelectionOffer>)],
) {
    let list = &mut library.import_list;
    list.summary = Some(BridgeImportQueueSummary { has_watched_folders: true, has_groups: true });
    let entry = |filter, count| BridgePendingFilterEntry { filter, count, selectable: count > 0 };
    use BridgePendingFilter as Filter;
    list.filters = Some(vec![
        entry(Filter::All, 10),
        entry(Filter::NeedsYou, 5),
        entry(Filter::InProgress, 3),
        entry(Filter::Identified, 2),
        entry(Filter::Unmatched, 0),
        entry(Filter::NotLookedUp, 0),
    ]);
    let pending = request(BridgeTriageTab::Pending);
    list.pages.set(pending.clone(), vec![Ok(page(found))]);
    let others =
        [(BridgeTriageTab::Done, rows::imported()), (BridgeTriageTab::Skipped, rows::skipped())];
    for (tab, rows) in others {
        let other = request(tab);
        list.pages.set(other.clone(), vec![Ok(page(rows))]);
        let change =
            BridgeImportListViewChange { opening: BridgeImportListOpening::Top, left: Vec::new() };
        list.change.set((pending.clone(), other, Vec::new()), vec![Ok(change)]);
    }
    let none = [(Vec::new(), Vec::new())];
    for (folders, offers) in none.iter().chain(selections) {
        let single = match folders.as_slice() {
            [Folder::Empty | Folder::HarborWaltz] => {
                Some(BridgeSingleSelection::InvalidCandidate { key: folders[0].key() })
            }
            [folder] => Some(BridgeSingleSelection::Candidate { key: folder.key() }),
            _ => None,
        };
        let summary =
            BridgeSelectionSummary { count: folders.len() as u64, single, offers: offers.clone() };
        list.selection.set(keys(folders), vec![Ok(summary)]);
    }
    library.candidates = Arc::new(candidates);
}

/// A scene that opens `candidate`, the folder `folder`, over the Found list that `list` and
/// `northbound` state.
pub fn open_folder(
    northbound: Northbound,
    list: FoundList,
    folder: Folder,
    candidate: FakeCandidate,
) -> FakeLibrary {
    let mut library = library();
    let offers = candidate.head.live.offers.clone();
    let candidates = FakeCandidates { found: vec![candidate], invalid: Vec::new() };
    let found = rows::found(northbound, list);
    watching(&mut library, found, candidates, &[(vec![folder], offers)]);
    library
}

/// The Found tab as `northbound` and `list` state it, with nothing open.
pub fn found(northbound: Northbound, list: FoundList) -> FakeLibrary {
    let mut library = library();
    let found = rows::found(northbound, list);
    watching(&mut library, found, FakeCandidates::default(), &[]);
    library
}

/// The Imported tab, which opens Northbound while it uploads, with its release.
pub fn imported() -> FakeLibrary {
    let folder = Folder::Northbound;
    let candidate = panes::northbound_imported();
    let mut library = open_folder(Northbound::Identified, FoundList::Matches, folder, candidate);
    let release = rows::imported_release(folder);
    let cover = main_window::cover("Northbound");
    let source = BridgeCoverImageSource::Library { image: cover.clone() };
    library
        .images
        .answer_picture_at_every_size(&source, Ok(Some(board_picture_bytes("Northbound"))));
    library.release_edit =
        Mutex::new(Some((release.release_id.clone(), panes::northbound_release(cover))));
    let bar = BridgeUploadBar { bytes_done: 10_900_000, bytes_total: 36_400_000, fraction: 0.3 };
    let transfer = BridgeReleaseUploadTransfer { bar, throughput_bps: 3_200_000 };
    let upload = BridgeTransfersFastValueChange {
        key: release.release_id.into_bytes(),
        value: Some(BridgeTransfersFastValue::ReleaseUpload { transfer }),
    };
    library.storage = Some(Arc::new(move |storage| {
        storage.transfers.upload_releases = vec![upload.clone()];
    }));
    library
}

/// The Skipped tab, which opens Harbor Waltz.
pub fn skipped() -> FakeLibrary {
    let mut library = library();
    let candidates =
        FakeCandidates { found: Vec::new(), invalid: vec![panes::harbor_waltz_folder()] };
    let found = rows::found(Northbound::Importing, FoundList::Matches);
    watching(&mut library, found, candidates, &[(vec![Folder::HarborWaltz], Vec::new())]);
    library
}

/// The five folders that the several-selected boards choose, in the order a person picks them.
pub const SEVERAL: [Folder; 5] = [
    Folder::LowTideHours,
    Folder::CopperSky,
    Folder::SmallHours,
    Folder::WinterKitchen,
    Folder::LongWeekend,
];

/// The five folders of [`SEVERAL`] selected together, which offer `offers`; with `progress`,
/// Identify then runs over them and stands at it.
pub fn several(
    list: FoundList,
    offers: Vec<BridgeSelectionOffer>,
    progress: Option<BridgeSelectionActionProgress>,
) -> FakeLibrary {
    let mut library = library();
    let mut selections: Vec<_> =
        (1..SEVERAL.len()).map(|count| (SEVERAL[..count].to_vec(), Vec::new())).collect();
    selections.push((SEVERAL.to_vec(), offers));
    let found = rows::found(Northbound::Importing, list);
    // Selecting the first folder alone opens its pane.
    let candidates = FakeCandidates { found: vec![panes::low_tide_hours()], invalid: Vec::new() };
    watching(&mut library, found, candidates, &selections);
    if let Some(progress) = progress {
        library.import_list.bulk_progress = Some(progress);
        let asked = (request(BridgeTriageTab::Pending), BridgeCandidateAction::Identify);
        library.import_list.action.set((asked.0, asked.1, keys(&SEVERAL)), vec![Ok(Vec::new())]);
    }
    library
}

/// The offers of the several-selected boards, each with how many of the five folders it takes.
pub fn selection_offers(counts: &[(BridgeCandidateAction, u64)]) -> Vec<BridgeSelectionOffer> {
    counts.iter().map(|&(action, count)| rows::offer(action, count)).collect()
}

/// A library whose import list cannot be read.
pub fn unreadable_list() -> FakeLibrary {
    let mut library = library();
    watching(&mut library, Vec::new(), FakeCandidates::default(), &[]);
    let failure = BridgeError::Diagnostic {
        category: BridgeErrorCategory::DatabaseBusy,
        detail: "database is locked".into(),
    };
    library.import_list.pages.set(request(BridgeTriageTab::Pending), vec![Err(failure)]);
    library
}

/// Takes the Discogs key away, so that the library asks MusicBrainz alone.
pub fn remove_discogs_key(library: &mut FakeLibrary) {
    let config = library.config.as_mut().expect("the fixture has settings");
    config.discogs_token_status = BridgeDiscogsTokenStatus::NotConfigured;
    config.discogs_usable = false;
    for setting in &mut config.lookup_catalogs {
        if setting.catalog == BridgeLookupCatalog::Discogs {
            setting.availability = BridgeSourceAvailability::NotConfigured;
        }
    }
}

/// Has core refuse the read of Northbound's cover at the size the lightbox of a window `width`
/// points wide asks for, at a scale of two, as a file that it may not open.
pub fn refuse_cover(host: &FakeBridgeHost, width: u32) {
    let failure = BridgeError::Diagnostic {
        category: BridgeErrorCategory::Import,
        detail: "opening cover.jpg failed: permission denied".into(),
    };
    let source = BridgeCoverImageSource::Local { file: rows::scanned("Northbound") };
    let images = &host.libraries[0].images;
    images.answer_picture(source, width * 2, BridgePictureFit::Contain, Err(failure));
}

/// Has core leave the read of Northbound's cover unanswered at the size the lightbox of a
/// window `width` points wide asks for, at a scale of two.
pub fn hold_lightbox_cover(host: &FakeBridgeHost, width: u32) {
    let source = BridgeCoverImageSource::Local { file: rows::scanned("Northbound") };
    host.libraries[0].images.never_answer_whole_picture(source, width * 2);
}

/// Has core say how far identification and Northbound's import have got: 4 of 10 folders
/// identified, two imports in flight and Northbound's at 60 percent.
pub fn publish_progress(host: &FakeBridgeHost) {
    let session = host.opened_library();
    let desktop = session.desktop();
    desktop.owe_import_counts(BridgeImportCounts {
        identified: 4,
        admitted: 10,
        identified_fraction: 0.4,
        imports_in_flight: 2,
    });
    desktop.import_percents().owe(Ok(vec![BridgeImportFastValueChange {
        key: Folder::Northbound.key(),
        value: Some(BridgeImportFastValue::ImportPercent { percent: 60 }),
    }]));
}

/// Has core say that bytes are moving, as they do while an imported release uploads.
pub fn publish_upload(host: &FakeBridgeHost) {
    let moving = BridgeSyncIndicator { moving: true, held: false, failure: None };
    host.opened_library().sync().indicator.owe(Ok(moving));
}

/// Has core say that it watches Music, and Downloads past the system's limit on watched
/// folders.
pub fn publish_unwatched_folder(host: &FakeBridgeHost) {
    let watched = |name: &str, status| {
        let path = format!("/Users/ana/{name}");
        BridgeWatchedFolderScanStatus {
            folder: BridgeWatchedFolder {
                path: path.clone().into_bytes(),
                path_text: path,
                name: name.into(),
            },
            status,
        }
    };
    let reason = BridgeUnwatchedReason {
        directory: b"/Users/ana/Downloads/Albums/2024".to_vec(),
        shown_directory: "Downloads/Albums/2024".into(),
        cause: BridgeUnwatchedCause::LimitReached,
        message: String::new(),
    };
    host.opened_library().desktop().owe_scans(BridgeFolderScans {
        statuses: vec![
            watched("Music", BridgeFolderScanStatus::Complete { on_network_volume: false }),
            watched(
                "Downloads",
                BridgeFolderScanStatus::NotWatched { reason, on_network_volume: false },
            ),
        ],
        has_problem: true,
        scanning: false,
        alerts: Vec::new(),
    });
}
