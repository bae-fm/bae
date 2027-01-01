//! Libraries whose Storage Manager shots draw, with the releases, files and transfers of the
//! storage boards.

use std::{sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    bridge_media_terms, BridgeCountLabel, BridgeCoverImageSource, BridgeDownloadEntryStep,
    BridgeDownloadKind, BridgeDownloadOp, BridgeDownloadState, BridgeDownloadTransferProgress,
    BridgeError, BridgeErrorCategory, BridgeFile, BridgeFileDownload, BridgeFileKind,
    BridgeFileProblem, BridgeFileUpload, BridgeHeldStorageSelection, BridgeImageRef,
    BridgeInspectedRelease, BridgeLibraryImageType, BridgeMediaCount, BridgeMedium,
    BridgeMoveFailure, BridgeMoveToThisDeviceFileProgress, BridgeMoveToThisDeviceProgress,
    BridgeOriginalProblem, BridgeOtherDevice, BridgePictureFit, BridgeQueuedRelease,
    BridgeReleaseQueueRun, BridgeReleaseStorageAction, BridgeReleaseUpload,
    BridgeReleaseUploadTransfer, BridgeStorageInspector, BridgeStorageInspectorFile,
    BridgeStorageInspectorTransfer, BridgeStorageRow, BridgeStorageRowStatus,
    BridgeStorageSelection, BridgeStorageSoleRelease, BridgeTransferCount, BridgeTransferStage,
    BridgeTransfersFastValue, BridgeTransfersFastValueChange, BridgeUnavailableOriginals,
    BridgeUploadBar, BridgeUploadFileState, BridgeUploadQueueRun, BridgeUploadStep,
    BridgeUploadTransfer,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_fake_core::{
    fake_storage_row, FakeBridgeHost, FakeLibrary, FakeStorage, FakeTransferValues,
};
use bae_gpui_shots_harness::BaeShotLook;

use crate::{
    board_picture_bytes,
    settings::kept_library::{self, COMPUTER},
};

/// Where a board's row says its release's files are.
#[derive(Clone, Copy)]
enum At {
    Cloud,
    Local,
    Pinned,
    Uploading,
    UploadQueued,
    UploadBlocked,
    Pinning,
    PinQueued,
    PinFailed,
    Moving,
    MoveQueued,
    MoveToDeviceFailed,
    /// The move to the cloud failed.
    MoveFailed,
    /// This computer keeps the library.
    ThisComputer,
    /// This computer keeps the library, and its first original has this problem.
    Unavailable(BridgeOriginalProblem),
    /// A device of the household's has the files, and has not sent them yet.
    OtherDevice,
}

/// One release as a board lists it: its title, artist, medium, files' place, file count, size in
/// megabytes, and the day of 2026 it was added.
#[derive(Clone, Copy)]
struct Listed {
    title: &'static str,
    artist: &'static str,
    medium: (BridgeMedium, u32),
    at: At,
    files: i64,
    megabytes: u64,
    added: (u64, u64),
}

const CD: (BridgeMedium, u32) = (BridgeMedium::Cd, 1);
const TWO_CDS: (BridgeMedium, u32) = (BridgeMedium::Cd, 2);
const VINYL: (BridgeMedium, u32) = (BridgeMedium::Vinyl, 1);

const fn listed(
    title: &'static str,
    artist: &'static str,
    medium: (BridgeMedium, u32),
    at: At,
    files: i64,
    megabytes: u64,
    added: (u64, u64),
) -> Listed {
    Listed { title, artist, medium, at, files, megabytes, added }
}

/// The window boards' releases, by album title.
const RELEASES: [Listed; 12] = [
    listed("Blue Room Sessions", "Ines Varga Trio", CD, At::Cloud, 12, 412, (10, 2)),
    listed("Copper Sky", "Odile Fen", CD, At::Local, 11, 388, (10, 4)),
    listed("Driftwood", "Mara Quill", VINYL, At::Pinned, 8, 301, (9, 21)),
    listed("Field Recordings", "Mara Quill", TWO_CDS, At::Uploading, 24, 902, (11, 6)),
    listed("Glass Harbor", "Ines Varga Trio", CD, At::Cloud, 9, 356, (8, 30)),
    listed("Late Arrivals", "The Cold Assassins", CD, At::Pinning, 10, 344, (10, 12)),
    listed("Long Weekend", "The Cold Assassins", CD, At::Cloud, 11, 377, (5, 19)),
    listed("Low Tide Hours", "Mara Quill", CD, At::Cloud, 10, 402, (7, 14)),
    listed("Northbound", "Mara Quill", CD, At::Local, 12, 415, (11, 1)),
    listed("Paper Lanterns", "The Cold Assassins", VINYL, At::Cloud, 9, 288, (6, 3)),
    listed("Small Hours", "Tomas Brell", CD, At::Cloud, 8, 265, (4, 28)),
    listed("Winter Kitchen", "Odile Fen", CD, At::Pinned, 10, 331, (3, 2)),
];

fn release_id(title: &str) -> String {
    format!("rel-{}", title.to_lowercase().replace(' ', "-"))
}

/// Noon of the day `(month, day)` of 2026, in UTC.
fn noon((month, day): (u64, u64)) -> Duration {
    const BEFORE_MONTH: [u64; 12] = [0, 31, 59, 90, 120, 151, 181, 212, 243, 273, 304, 334];
    const DAYS_TO_2026: u64 = 20_454;
    let days = DAYS_TO_2026 + BEFORE_MONTH[month as usize - 1] + day - 1;
    Duration::from_secs(days * 86_400 + 43_200)
}

/// The cover of `release`'s row, whose picture is the board's of its title.
fn cover(release: &Listed) -> BridgeImageRef {
    BridgeImageRef {
        id: release_id(release.title),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    }
}

/// The failure of a read of a library that is busy.
fn unread() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "The library file is busy.")
}

/// The failure of a transfer that the storage provider refused.
fn refused() -> BridgeError {
    BridgeError::diagnostic(
        BridgeErrorCategory::Internal,
        "The storage provider refused the request",
    )
}

/// The original of the first file of `title`, which has `problem`.
fn unavailable(title: &str, problem: BridgeOriginalProblem) -> BridgeUnavailableOriginals {
    BridgeUnavailableOriginals { problem, file_name: format!("01 {title}.flac"), files: 1 }
}

fn row(release: &Listed) -> BridgeStorageRow {
    use BridgeReleaseStorageAction::{MoveToThisDevice, Pin, Unpin, Upload};
    let first_file = || format!("01 {}.flac", release.title);
    let (status, actions) = match release.at {
        At::Cloud => (BridgeStorageRowStatus::InStorage, vec![Pin, MoveToThisDevice]),
        At::Local => (BridgeStorageRowStatus::OnOneDevice, vec![Upload]),
        At::Pinned => (BridgeStorageRowStatus::Pinned, vec![Unpin, MoveToThisDevice]),
        At::Uploading => {
            (BridgeStorageRowStatus::Uploading { step: BridgeUploadStep::Sending }, Vec::new())
        }
        At::UploadQueued => {
            (BridgeStorageRowStatus::Uploading { step: BridgeUploadStep::Queued }, Vec::new())
        }
        At::UploadBlocked => {
            let step = BridgeUploadStep::WaitingForFile { file_name: first_file() };
            (BridgeStorageRowStatus::Uploading { step }, Vec::new())
        }
        At::Pinning => {
            let step = BridgeDownloadEntryStep::Running;
            (BridgeStorageRowStatus::Pinning { step }, Vec::new())
        }
        At::PinQueued => {
            let step = BridgeDownloadEntryStep::Queued;
            (BridgeStorageRowStatus::Pinning { step }, Vec::new())
        }
        At::PinFailed => (BridgeStorageRowStatus::DownloadFailed { error: refused() }, Vec::new()),
        At::Moving => {
            let step = BridgeDownloadEntryStep::Running;
            (BridgeStorageRowStatus::MovingToThisDevice { step }, Vec::new())
        }
        At::MoveQueued => {
            let step = BridgeDownloadEntryStep::Queued;
            (BridgeStorageRowStatus::MovingToThisDevice { step }, Vec::new())
        }
        At::MoveToDeviceFailed => {
            (BridgeStorageRowStatus::MoveToThisDeviceFailed { error: refused() }, Vec::new())
        }
        At::MoveFailed => {
            (BridgeStorageRowStatus::MoveFailed { file_name: first_file() }, Vec::new())
        }
        At::ThisComputer => {
            (BridgeStorageRowStatus::OnThisComputer { unavailable: None }, Vec::new())
        }
        At::Unavailable(problem) => {
            let unavailable = Some(unavailable(release.title, problem));
            (BridgeStorageRowStatus::OnThisComputer { unavailable }, Vec::new())
        }
        At::OtherDevice => {
            let device = BridgeOtherDevice::Active { name: "Ben’s MacBook".into() };
            (BridgeStorageRowStatus::OnOtherDevice { device }, Vec::new())
        }
    };
    let id = release_id(release.title);
    let mut row = fake_storage_row(&id, release.title, release.artist, status);
    row.release.cover = Some(cover(release));
    let (medium, count) = release.medium;
    row.release.media_terms = Some(bridge_media_terms(vec![BridgeMediaCount { medium, count }]));
    let rests = matches!(release.at, At::ThisComputer | At::Unavailable(_) | At::OtherDevice);
    row.cancel_only = actions.is_empty() && !rests;
    row.release.storage_actions = actions;
    row.release.file_count = release.files;
    row.release.total_size = release.megabytes * 1_000_000;
    row.date_added = std::time::UNIX_EPOCH + noon(release.added);
    row
}

/// Core's answer to a selection of `ids` of `rows`.
fn selection(rows: &[BridgeStorageRow], ids: &[String]) -> BridgeStorageSelection {
    let selected: Vec<&BridgeStorageRow> =
        rows.iter().filter(|row| ids.contains(&row.release.id)).collect();
    let held = selected.first().map(|first| BridgeHeldStorageSelection {
        release_ids: selected.iter().map(|row| row.release.id.clone()).collect(),
        release_count: selected.len().try_into().expect("a board selects a few releases"),
        sole: (selected.len() == 1).then(|| BridgeStorageSoleRelease {
            release_id: first.release.id.clone(),
            album_title: first.album.title.clone(),
        }),
        actions: first
            .release
            .storage_actions
            .iter()
            .copied()
            .filter(|action| {
                selected.iter().all(|row| row.release.storage_actions.contains(action))
            })
            .collect(),
        cancel_only: selected.iter().any(|row| row.cancel_only),
    });
    BridgeStorageSelection { asked: ids.to_vec(), held }
}

fn change(key: &str, value: BridgeTransfersFastValue) -> BridgeTransfersFastValueChange {
    BridgeTransfersFastValueChange { key: key.as_bytes().to_vec(), value: Some(value) }
}

/// The share of the file `file` being sent or downloaded.
fn share(file: &str, fraction: f64) -> BridgeTransfersFastValueChange {
    change(file, BridgeTransfersFastValue::FileShare { fraction })
}

/// The pin of `release` with `megabytes` of it done, a share of `fraction`.
fn pinned_so_far(
    release: &Listed,
    megabytes: u64,
    fraction: f64,
) -> BridgeTransfersFastValueChange {
    let progress = BridgeDownloadTransferProgress {
        bytes_done: megabytes * 1_000_000,
        bytes_total: release.megabytes * 1_000_000,
        fraction,
        throughput_bps: Some(3_100_000),
    };
    change(&release_id(release.title), BridgeTransfersFastValue::Download { progress })
}

/// One file of the inspector's list, and where its board says it stands.
#[derive(Clone, Copy)]
enum FileAt {
    Rest,
    Sending,
    UploadQueued,
    Pinning,
    PinQueued,
    Moving,
    MoveQueued,
    Changed,
    Missing,
    /// This computer keeps the library and cannot read the original.
    Unavailable(BridgeOriginalProblem),
}

/// A file's name and its size in bytes.
type Named = (&'static str, u64);

const fn kilobytes(count: u64) -> u64 {
    count * 1_000
}

const fn tenths(megabytes: u64) -> u64 {
    megabytes * 100_000
}

const BLUE_ROOM_SESSIONS: [Named; 12] = [
    ("01 Blue Room.flac", tenths(341)),
    ("02 Window Seat.flac", tenths(368)),
    ("03 Last Set.flac", tenths(315)),
    ("04 Quarter Past.flac", tenths(394)),
    ("05 Side Door.flac", tenths(372)),
    ("06 Coat Check.flac", tenths(401)),
    ("07 Slow Ferry.flac", tenths(426)),
    ("08 Upstairs.flac", tenths(358)),
    ("09 Two Lamps.flac", tenths(383)),
    ("10 Closing Time.flac", tenths(369)),
    ("11 Blue Room (Late Take).flac", tenths(381)),
    ("cover.jpg", tenths(12)),
];

const COPPER_SKY: [Named; 11] = [
    ("01 Copper Sky.flac", tenths(430)),
    ("02 Salt Road.flac", tenths(421)),
    ("03 Long Way Down.flac", tenths(418)),
    ("04 Slow Fire.flac", tenths(442)),
    ("05 Wire Fence.flac", tenths(409)),
    ("06 Open Water.flac", tenths(437)),
    ("07 Last Light.flac", tenths(425)),
    ("08 Paper Boats.flac", tenths(433)),
    ("09 Copper Sky (Reprise).flac", tenths(453)),
    ("cover.jpg", tenths(12)),
    ("Copper Sky.cue", kilobytes(2)),
];

const NORTHBOUND: [Named; 12] = [
    ("01 Northbound.flac", tenths(382)),
    ("02 Signal Fires.flac", tenths(410)),
    ("03 Mile Marker.flac", tenths(364)),
    ("04 Frost Line.flac", tenths(391)),
    ("05 Night Freight.flac", tenths(357)),
    ("06 Switchyard.flac", tenths(379)),
    ("07 Open Sidings.flac", tenths(348)),
    ("08 Last Platform.flac", tenths(403)),
    ("09 Cold Start.flac", tenths(362)),
    ("10 Headlamps.flac", tenths(386)),
    ("11 Terminus.flac", tenths(356)),
    ("cover.jpg", tenths(12)),
];

const GLASS_HARBOR: [Named; 9] = [
    ("01 Harbor Lights.flac", tenths(341)),
    ("02 The Long Way Home.flac", tenths(389)),
    ("03 Second Floor.flac", tenths(282)),
    ("04 Low Tide Hours.flac", tenths(376)),
    ("05 Salt Glass.flac", tenths(714)),
    ("06 Harbor Wall.flac", tenths(683)),
    ("07 Breakwater.flac", tenths(763)),
    ("cover.jpg", tenths(12)),
    ("Glass Harbor.cue", kilobytes(2)),
];

const LATE_ARRIVALS: [Named; 10] = [
    ("01 Weather Report Card.flac", tenths(362)),
    ("02 Old Dog.flac", tenths(220)),
    ("03 Night Ferry.flac", tenths(349)),
    ("04 Slow Morning.flac", tenths(718)),
    ("05 Amber Jetty.flac", tenths(190)),
    ("06 Late Passage.flac", tenths(300)),
    ("07 Harbour Steps.flac", tenths(412)),
    ("08 After the Gate.flac", tenths(448)),
    ("09 Upper Ferry.flac", tenths(431)),
    ("cover.jpg", tenths(10)),
];

const FIELD_RECORDINGS: [Named; 24] = [
    ("01 Harbor Lights.flac", tenths(412)),
    ("02 The Long Way Home.flac", tenths(468)),
    ("03 Second Floor.flac", tenths(435)),
    ("04 Low Tide Hours.flac", tenths(399)),
    ("05 Salt and Rope.flac", tenths(451)),
    ("06 Night Ferry.flac", tenths(447)),
    ("07 Quiet Engines.flac", tenths(426)),
    ("08 Lantern Row.flac", tenths(473)),
    ("09 Cold Water Song.flac", tenths(430)),
    ("10 Breakwater.flac", tenths(459)),
    ("11 Morning Static.flac", tenths(442)),
    ("12 Tin Roof.flac", tenths(440)),
    ("13 Slow Signal.flac", tenths(423)),
    ("14 The Last Tram.flac", tenths(482)),
    ("15 Gravel Road.flac", tenths(461)),
    ("16 Harvest Light.flac", tenths(479)),
    ("17 Distant Fields.flac", tenths(456)),
    ("18 Open Window.flac", tenths(493)),
    ("19 Winter Coast.flac", tenths(467)),
    ("20 Homecoming.flac", tenths(465)),
    ("cover.jpg", tenths(12)),
    ("Field Recordings 1.cue", kilobytes(2)),
    ("Field Recordings 2.cue", kilobytes(2)),
    ("Field Recordings.log", kilobytes(6)),
];

/// The inspector's rows of `files`, each standing where `at` says of its place.
fn files(files: &[Named], at: impl Fn(usize) -> FileAt) -> Vec<BridgeStorageInspectorFile> {
    files
        .iter()
        .enumerate()
        .map(|(place, &(name, size))| {
            let id = name.to_string();
            let upload =
                |state| Some(BridgeFileUpload { file_id: id.clone(), state, pending: None });
            let waiting = |kind| Some(BridgeFileDownload::Waiting { kind });
            let downloading =
                |kind| Some(BridgeFileDownload::Downloading { kind, file_id: id.clone() });
            let (upload, download, problem) = match at(place) {
                FileAt::Rest => (None, None, None),
                FileAt::Sending => (upload(BridgeUploadFileState::Uploading), None, None),
                FileAt::UploadQueued => (upload(BridgeUploadFileState::Waiting), None, None),
                FileAt::Pinning => (None, downloading(BridgeDownloadKind::Pin), None),
                FileAt::PinQueued => (None, waiting(BridgeDownloadKind::Pin), None),
                FileAt::Moving => (None, downloading(BridgeDownloadKind::MoveToThisDevice), None),
                FileAt::MoveQueued => (None, waiting(BridgeDownloadKind::MoveToThisDevice), None),
                FileAt::Changed => (None, None, Some(BridgeFileProblem::OriginalChanged)),
                FileAt::Missing => (None, None, Some(BridgeFileProblem::OriginalMissing)),
                FileAt::Unavailable(problem) => {
                    (None, None, Some(BridgeFileProblem::Unavailable { problem }))
                }
            };
            BridgeStorageInspectorFile {
                id: id.clone(),
                original_filename: id,
                file_size: size,
                upload,
                download,
                problem,
            }
        })
        .collect()
}

fn inspector(
    transfers: Vec<BridgeStorageInspectorTransfer>,
    files: Vec<BridgeStorageInspectorFile>,
) -> BridgeStorageInspector {
    // The fake core names the release that is selected.
    let release_id = String::new();
    BridgeStorageInspector {
        release_id,
        transfers,
        waiting_file: None,
        unavailable: None,
        has_files: true,
        files,
    }
}

fn counts(counts: &[(&str, u64, BridgeTransferStage)]) -> Vec<BridgeTransferCount> {
    counts
        .iter()
        .map(|&(key, count, stage)| BridgeTransferCount {
            label: BridgeCountLabel { key: format!("core.queue.{key}"), count },
            stage,
        })
        .collect()
}

fn inspected_release(release: &Listed) -> BridgeInspectedRelease {
    BridgeInspectedRelease {
        id: release_id(release.title),
        title: release.title.into(),
        file_count: release.files.try_into().expect("a release counts its files"),
        total_size: release.megabytes * 1_000_000,
    }
}

/// The upload of `release` at `step`, with its counts.
fn upload(
    release: &Listed,
    step: BridgeUploadStep,
    summary: Vec<BridgeTransferCount>,
) -> BridgeStorageInspectorTransfer {
    BridgeStorageInspectorTransfer::Upload {
        release: inspected_release(release),
        upload: BridgeReleaseUpload { summary, step },
    }
}

/// The download of `release` as `kind` in `state`, with its counts while it waits or runs.
fn download(
    release: &Listed,
    kind: BridgeDownloadKind,
    state: BridgeDownloadState,
    summary: Vec<BridgeTransferCount>,
) -> BridgeStorageInspectorTransfer {
    let summary = (!matches!(state, BridgeDownloadState::Failed { .. })).then_some(summary);
    let inspected = inspected_release(release);
    let operation = BridgeDownloadOp {
        release_id: inspected.id,
        kind,
        file_count: inspected.file_count,
        total_size: inspected.total_size,
        release: Some(BridgeQueuedRelease { title: inspected.title }),
        created_at: 0,
        state,
    };
    BridgeStorageInspectorTransfer::Download { operation, summary }
}

/// The names of the files of the release `title`.
fn files_of(title: &str) -> &'static [Named] {
    match title {
        "Blue Room Sessions" => &BLUE_ROOM_SESSIONS,
        "Copper Sky" => &COPPER_SKY,
        "Northbound" => &NORTHBOUND,
        "Late Arrivals" => &LATE_ARRIVALS,
        "Glass Harbor" => &GLASS_HARBOR,
        _ => panic!("the boards list no files of {title}"),
    }
}

/// What a storage board shows.
pub struct StorageBoard {
    releases: Vec<Listed>,
    /// How many of the last releases the list counts and has yet to read.
    unread: usize,
    inspected: Option<Result<BridgeStorageInspector, BridgeError>>,
    file_details: Option<Result<BridgeFile, BridgeError>>,
    /// The values the transfers push, beside the footer's two rates.
    transfers: FakeTransferValues,
    /// Whether the download queue runs a move, which reports no rate.
    moving: bool,
    /// Whether the footer shows the queues' rates.
    queues: bool,
    /// The computer that keeps the library, or this one with no name; none keeps a library in
    /// the cloud.
    kept_on: Option<Option<&'static str>>,
}

impl StorageBoard {
    fn of(releases: &[Listed]) -> Self {
        Self {
            releases: releases.to_vec(),
            unread: 0,
            inspected: None,
            file_details: None,
            transfers: FakeTransferValues::default(),
            moving: false,
            queues: true,
            kept_on: None,
        }
    }

    /// The window boards' twelve releases.
    pub fn releases() -> Self {
        Self::of(&RELEASES)
    }

    /// The component previews' three releases, whose footer shows no rate.
    pub fn preview() -> Self {
        let resting = inspector(Vec::new(), files(&GLASS_HARBOR, |_| FileAt::Rest));
        let mut board = Self::of(&[RELEASES[1], RELEASES[3], RELEASES[4]]).inspecting(resting);
        board.queues = false;
        board
    }

    /// The component preview's release that the Cloud filter and the search "harbor" keep,
    /// whose footer shows no rate.
    pub fn preview_filtered() -> Self {
        let mut board = Self::of(&[RELEASES[4]]);
        board.queues = false;
        board
    }

    /// The component preview of three rows and two that core has yet to answer.
    pub fn preview_loading() -> Self {
        let mut board = Self::preview();
        board.releases.extend([RELEASES[5], RELEASES[6]]);
        board.unread = 2;
        board
    }

    /// A library with no release.
    pub fn no_releases() -> Self {
        Self::of(&[])
    }

    /// The component previews of an empty list, a search that matches nothing and a filter with no
    /// releases, whose footer shows no rate.
    pub fn preview_empty() -> Self {
        let mut board = Self::no_releases();
        board.queues = false;
        board
    }

    /// The releases of the Cloud filter.
    pub fn cloud_only() -> Self {
        let cloud: Vec<Listed> = RELEASES
            .iter()
            .filter(|release| matches!(release.at, At::Cloud | At::Pinned | At::Pinning))
            .copied()
            .collect();
        Self::of(&cloud)
    }

    /// The releases with Long Weekend pinned, so that three pinned releases can be selected.
    pub fn unpin_several() -> Self {
        Self::with("Long Weekend", At::Pinned)
    }

    /// The releases on this computer, which keeps the library: one that Ben's MacBook has not sent
    /// yet, one whose original is missing and one whose original changed.
    pub fn kept_here() -> Self {
        let mut board = Self::at_rest("Blue Room Sessions");
        for release in &mut board.releases {
            release.at = match release.title {
                "Field Recordings" => At::OtherDevice,
                "Glass Harbor" => At::Unavailable(BridgeOriginalProblem::Missing),
                "Paper Lanterns" => At::Unavailable(BridgeOriginalProblem::Changed),
                _ => At::ThisComputer,
            };
        }
        board.queues = false;
        board.kept_on = Some(None);
        board
    }

    /// [`Self::kept_here`], where the inspector reads Glass Harbor, whose first original is
    /// missing.
    pub fn original_missing() -> Self {
        let problem = BridgeOriginalProblem::Missing;
        let files = files(&GLASS_HARBOR, |place| match place {
            0 => FileAt::Unavailable(problem),
            _ => FileAt::Rest,
        });
        let missing =
            BridgeUnavailableOriginals { problem, file_name: GLASS_HARBOR[0].0.into(), files: 1 };
        let inspected = inspector(Vec::new(), files);
        Self::kept_here()
            .inspecting(BridgeStorageInspector { unavailable: Some(missing), ..inspected })
    }

    /// The releases of a library on Ana's Mac, one of them on Ben's MacBook alone.
    pub fn kept_on() -> Self {
        let mut board = Self::at_rest("Blue Room Sessions");
        board.release("Northbound").at = At::OtherDevice;
        board.kept_on = Some(Some(COMPUTER));
        board
    }

    /// The list whose first five rows core has answered.
    pub fn loading() -> Self {
        let mut board = Self::releases();
        board.unread = 7;
        board
    }

    /// A release in every state a row names.
    pub fn every_row_state() -> Self {
        let mut board = Self::releases();
        board.release("Blue Room Sessions").at = At::MoveQueued;
        board.release("Glass Harbor").at = At::PinFailed;
        board.release("Long Weekend").at = At::MoveToDeviceFailed;
        board.release("Low Tide Hours").at = At::MoveQueued;
        board.release("Northbound").at = At::MoveFailed;
        board.release("Paper Lanterns").at = At::PinQueued;
        board.release("Small Hours").at = At::UploadBlocked;
        board.release("Winter Kitchen").at = At::Cloud;
        board
            .releases
            .insert(5, listed("Harbor Bells", "Odile Fen", CD, At::UploadQueued, 10, 342, (11, 2)));
        board.releases.insert(
            9,
            listed("Midnight Circuit", "Tomas Brell", CD, At::PinQueued, 11, 398, (9, 14)),
        );
        board
    }

    /// The releases where `title` stands at `at`.
    fn with(title: &str, at: At) -> Self {
        let mut board = Self::releases();
        board.release(title).at = at;
        board
    }

    fn release(&mut self, title: &str) -> &mut Listed {
        let release = self.releases.iter_mut().find(|release| release.title == title);
        release.expect("the board lists the release")
    }

    fn listed(&self, title: &str) -> Listed {
        *self
            .releases
            .iter()
            .find(|release| release.title == title)
            .expect("the board lists the release")
    }

    fn inspecting(mut self, inspected: BridgeStorageInspector) -> Self {
        self.inspected = Some(Ok(inspected));
        self
    }

    /// The inspector of each release at rest, which the boards with a release selected show.
    pub fn at_rest(title: &str) -> Self {
        Self::releases().inspecting(inspector(Vec::new(), files(files_of(title), |_| FileAt::Rest)))
    }

    /// The releases, where the inspector's read of each one fails.
    pub fn inspector_unread() -> Self {
        Self { inspected: Some(Err(unread())), ..Self::releases() }
    }

    /// [`Self::uploading`], where the read of a selected file's details fails.
    pub fn file_unread() -> Self {
        Self { file_details: Some(Err(unread())), ..Self::uploading() }
    }

    /// Field Recordings on its way to the cloud.
    pub fn uploading() -> Self {
        use BridgeTransferStage::{Done, Moving, Waiting};
        let board = Self::releases();
        let release = board.listed("Field Recordings");
        let summary = counts(&[
            ("uploading", 1, Moving),
            ("queued_to_upload", 7, Waiting),
            ("stored", 16, Done),
        ]);
        let files = files(&FIELD_RECORDINGS, |place| match place {
            12 => FileAt::Sending,
            13..=19 => FileAt::UploadQueued,
            _ => FileAt::Rest,
        });
        let transfers = vec![upload(&release, BridgeUploadStep::Sending, summary)];
        let mut board = board.inspecting(inspector(transfers, files));
        board.transfers.upload_files = vec![share("13 Slow Signal.flac", 0.7)];
        board.file_details = Some(Ok(BridgeFile {
            id: "Field Recordings.log".into(),
            original_filename: "Field Recordings.log".into(),
            name: "Field Recordings.log".into(),
            folder: None,
            kind: BridgeFileKind::RipLog,
            file_size: kilobytes(6),
            content_type: "text/plain".into(),
            is_image: false,
            audio_format: None,
        }));
        board
    }

    /// Glass Harbor's files wait their turn to upload.
    pub fn upload_queued() -> Self {
        let board = Self::with("Glass Harbor", At::UploadQueued);
        let release = board.listed("Glass Harbor");
        let summary = counts(&[("queued_to_upload", 9, BridgeTransferStage::Waiting)]);
        let transfers = vec![upload(&release, BridgeUploadStep::Queued, summary)];
        board.inspecting(inspector(transfers, files(&GLASS_HARBOR, |_| FileAt::UploadQueued)))
    }

    /// Glass Harbor's upload waits for a file that is gone.
    pub fn upload_waiting() -> Self {
        let board = Self::with("Glass Harbor", At::UploadBlocked);
        let release = board.listed("Glass Harbor");
        let missing = GLASS_HARBOR[0].0;
        let step = BridgeUploadStep::WaitingForFile { file_name: missing.into() };
        let transfers = vec![upload(&release, step, Vec::new())];
        let files = files(&GLASS_HARBOR, |place| match place {
            0 => FileAt::Missing,
            _ => FileAt::Rest,
        });
        let waiting_file = Some(missing.into());
        board.inspecting(BridgeStorageInspector { waiting_file, ..inspector(transfers, files) })
    }

    /// The move of `title` to the cloud failed: its first file changed since import.
    pub fn move_failed(title: &str) -> Self {
        let board = Self::with(title, At::MoveFailed);
        let release = board.listed(title);
        let names = files_of(title);
        let transfers = vec![BridgeStorageInspectorTransfer::MoveFailed {
            release: inspected_release(&release),
            failure: BridgeMoveFailure {
                changed: names[0].0.into(),
                detail: Some("The file is 33.9 MB now and was 34.1 MB at import".into()),
            },
        }];
        let files = files(names, |place| match place {
            0 => FileAt::Changed,
            _ => FileAt::Rest,
        });
        board.inspecting(inspector(transfers, files))
    }

    /// Glass Harbor's download as `kind` failed.
    fn download_failed(kind: BridgeDownloadKind, at: At) -> Self {
        let board = Self::with("Glass Harbor", at);
        let release = board.listed("Glass Harbor");
        let state = BridgeDownloadState::Failed { error: refused() };
        let transfers = vec![download(&release, kind, state, Vec::new())];
        board.inspecting(inspector(transfers, files(&GLASS_HARBOR, |_| FileAt::Rest)))
    }

    pub fn pin_failed() -> Self {
        Self::download_failed(BridgeDownloadKind::Pin, At::PinFailed)
    }

    pub fn move_to_this_device_failed() -> Self {
        Self::download_failed(BridgeDownloadKind::MoveToThisDevice, At::MoveToDeviceFailed)
    }

    /// Glass Harbor's download as `kind` waits its turn.
    fn download_queued(kind: BridgeDownloadKind, at: At, count: &str, waiting: FileAt) -> Self {
        let board = Self::with("Glass Harbor", at);
        let release = board.listed("Glass Harbor");
        let summary = counts(&[(count, 9, BridgeTransferStage::Waiting)]);
        let transfers = vec![download(&release, kind, BridgeDownloadState::Queued, summary)];
        board.inspecting(inspector(transfers, files(&GLASS_HARBOR, |_| waiting)))
    }

    pub fn pin_queued() -> Self {
        Self::download_queued(
            BridgeDownloadKind::Pin,
            At::PinQueued,
            "queued_to_pin",
            FileAt::PinQueued,
        )
    }

    pub fn move_to_this_device_queued() -> Self {
        Self::download_queued(
            BridgeDownloadKind::MoveToThisDevice,
            At::MoveQueued,
            "queued_to_move_to_this_device",
            FileAt::MoveQueued,
        )
    }

    /// Glass Harbor on its way to this computer, while Late Arrivals waits to pin.
    pub fn moving_to_this_device() -> Self {
        use BridgeTransferStage::{Done, Moving, Waiting};
        let mut board = Self::with("Glass Harbor", At::Moving);
        board.release("Late Arrivals").at = At::PinQueued;
        board.moving = true;
        let release = board.listed("Glass Harbor");
        let summary = counts(&[
            ("moving_to_this_device", 1, Moving),
            ("queued_behind_move", 5, Waiting),
            ("moved_to_this_device", 3, Done),
        ]);
        let kind = BridgeDownloadKind::MoveToThisDevice;
        let transfers = vec![download(&release, kind, BridgeDownloadState::Active, summary)];
        let files = files(&GLASS_HARBOR, |place| match place {
            0..=2 => FileAt::Rest,
            3 => FileAt::Moving,
            _ => FileAt::MoveQueued,
        });
        let file = BridgeMoveToThisDeviceFileProgress {
            bytes_done: tenths(150),
            bytes_total: tenths(376),
        };
        let progress = BridgeMoveToThisDeviceProgress {
            file: Some(file),
            bytes_done: tenths(1160),
            bytes_total: tenths(3560),
            fraction: 0.33,
        };
        let id = release_id(release.title);
        board.transfers.move_releases =
            vec![change(&id, BridgeTransfersFastValue::MoveToThisDevice { progress })];
        board.transfers.move_files = vec![share(GLASS_HARBOR[3].0, 0.4)];
        board.inspecting(inspector(transfers, files))
    }

    /// Late Arrivals on its way to being pinned.
    pub fn pinning() -> Self {
        use BridgeTransferStage::{Done, Moving, Waiting};
        let board = Self::releases();
        let release = board.listed("Late Arrivals");
        let summary =
            counts(&[("pinning", 1, Moving), ("queued_to_pin", 6, Waiting), ("pinned", 3, Done)]);
        let kind = BridgeDownloadKind::Pin;
        let transfers = vec![download(&release, kind, BridgeDownloadState::Active, summary)];
        let files = files(&LATE_ARRIVALS, |place| match place {
            0 => FileAt::Pinning,
            6..=8 => FileAt::Rest,
            _ => FileAt::PinQueued,
        });
        let mut board = board.inspecting(inspector(transfers, files));
        board.transfers.pin_releases = vec![pinned_so_far(&release, 140, 0.41)];
        board.transfers.pin_files = vec![share(LATE_ARRIVALS[0].0, 0.3)];
        board
    }

    /// Give `storage` the board's releases, its queues and the answers to each read.
    pub fn stock(&self, storage: &mut FakeStorage) {
        let mut rows: Vec<BridgeStorageRow> = self.releases.iter().map(row).collect();
        if self.kept_on.is_some() {
            // The one copy beside the keeping computer's is a pin.
            for row in &mut rows {
                let actions = &mut row.release.storage_actions;
                actions.retain(|action| *action != BridgeReleaseStorageAction::MoveToThisDevice);
            }
        }
        storage.total_size = rows.iter().map(|row| row.release.total_size).sum();
        storage.rows = rows[..rows.len() - self.unread].to_vec();
        storage.count = (self.unread > 0).then_some(rows.len());
        storage.selections = Some(Arc::new(move |ids| selection(&rows, ids)));
        storage.inspected.clone_from(&self.inspected);
        storage.file_details.clone_from(&self.file_details);
        storage.transfers = self.transfers.clone();
        if self.queues {
            self.stock_queues(storage);
        }
    }

    /// Give `storage` the two queues, which the footer words with their rates, and how far
    /// the running transfers have got.
    fn stock_queues(&self, storage: &mut FakeStorage) {
        let transfers = &mut storage.transfers;

        // The footer's two rates: every upload's together, and the running pin's.
        storage.upload_queue = Some(BridgeUploadQueueRun { wait: None, paused: false });
        let total = BridgeUploadTransfer { bar: None, throughput_bps: 6_400_000 };
        transfers
            .upload_total
            .push(change("", BridgeTransfersFastValue::UploadTotal { transfer: total }));
        // A search that lists no release leaves the queues running: Late Arrivals pins.
        let pinning = self.releases.iter().find(|release| matches!(release.at, At::Pinning));
        let pinning = pinning.or(self.releases.is_empty().then_some(&RELEASES[5]));
        let moving = self.releases.iter().find(|release| matches!(release.at, At::Moving));
        let running = if self.moving { moving } else { pinning };
        storage.download_queue = running.map(|release| BridgeReleaseQueueRun {
            active: Some(release_id(release.title)),
            wait: None,
            paused: false,
        });
        if let Some(release) = pinning.filter(|_| transfers.pin_releases.is_empty()) {
            transfers.pin_releases.push(pinned_so_far(release, 103, 0.3));
        }
        let uploading = self.releases.iter().find(|release| matches!(release.at, At::Uploading));
        if let Some(release) = uploading {
            let bar = BridgeUploadBar {
                bytes_done: tenths(5590),
                bytes_total: release.megabytes * 1_000_000,
                fraction: 0.62,
            };
            let transfer = BridgeReleaseUploadTransfer { bar, throughput_bps: 6_400_000 };
            let value = BridgeTransfersFastValue::ReleaseUpload { transfer };
            transfers.upload_releases.push(change(&release_id(release.title), value));
        }
    }

    /// A device whose open library has the board's releases.
    pub fn host(self) -> FakeBridgeHost {
        let mut library = FakeLibrary::new("library-1");
        // The side of the cover in a storage row.
        let pixels = ImageStore::<()>::pixel_width(24., BaeShotLook::SCALE);
        for release in &self.releases {
            let image = cover(release);
            let content = ImageContent::from(BridgeCoverImageSource::Library { image });
            library.images.answer_image(
                &content,
                pixels,
                BridgePictureFit::Cover,
                Ok(Some(board_picture_bytes(release.title))),
            );
        }
        if let Some(computer) = self.kept_on {
            kept_library::keep_on(computer, &mut library);
        }
        library.storage = Some(Arc::new(move |storage| self.stock(storage)));
        FakeBridgeHost::with_library(library)
    }
}
