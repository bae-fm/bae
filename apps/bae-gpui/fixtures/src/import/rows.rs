//! The rows of the Import list as the boards draw them.

use bae_gpui_bae_kit::{
    BridgeAlbumLine, BridgeBadgeTone, BridgeCandidateAction, BridgeCandidateActionGroup,
    BridgeCatalog, BridgeCoverImageSource, BridgeError, BridgeErrorCategory,
    BridgeFolderReleaseDecisionKey, BridgeIdentifyingStep, BridgeImportGroupHeader,
    BridgeImportGroupMember, BridgeImportListItem, BridgeImportPhase, BridgeImportStep,
    BridgeImportedRelease, BridgeInvalidCandidate, BridgeInvalidReason, BridgeNeedsYouReason,
    BridgePendingBadge, BridgePrepareStep, BridgeReleaseRecord, BridgeRowBadge,
    BridgeSelectionOffer, BridgeSkippedTags, BridgeTriageGroup, BridgeTriageImportStatus,
    BridgeTriageListLiveState, BridgeTriagePlacement, BridgeTriageReading, BridgeTriageRow,
    BridgeTriageRowStatus, BridgeTriageStateLine,
};

use crate::main_window::credit;

/// The one folder that the library watches.
pub(super) const WATCHED: &str = "/Users/ana/Music";

/// The folders the boards list or open.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Folder {
    FieldRecordings,
    FieldRecordingsDisc2,
    LowTideHours,
    CopperSky,
    Untitled,
    SmallHours,
    WinterKitchen,
    Northbound,
    LongWeekend,
    PaperLanterns,
    Driftwood,
    GlassHarbor,
    LateArrivals,
    Empty,
    HarborWaltz,
}

const FIELD_RECORDINGS_GROUP: &str = "Mara Quill - Field Recordings (1979)";

impl Folder {
    /// Where the folder is below the watched folder.
    fn path(self) -> String {
        match self {
            Self::FieldRecordings => return format!("{FIELD_RECORDINGS_GROUP}/Disc 1"),
            Self::FieldRecordingsDisc2 => return format!("{FIELD_RECORDINGS_GROUP}/Disc 2"),
            Self::LowTideHours => "Mara Quill - Low Tide Hours (1992) [FLAC]",
            Self::CopperSky => "Odile Fen - Copper Sky",
            Self::Untitled => "2024-rips/untitled 07",
            Self::SmallHours => "Tomas Brell - Small Hours",
            Self::WinterKitchen => "Odile Fen - Winter Kitchen",
            Self::Northbound => "Mara Quill - Northbound (1974)",
            Self::LongWeekend => "The Cold Assassins - Long Weekend (1976)",
            Self::PaperLanterns => "The Cold Assassins - Paper Lanterns",
            Self::Driftwood => "Mara Quill - Driftwood",
            Self::GlassHarbor => "Ines Varga Trio - Glass Harbor",
            Self::LateArrivals => "The Cold Assassins - Late Arrivals",
            Self::Empty => "old/empty folder",
            Self::HarborWaltz => "Ada Lindqvist - Harbor Waltz",
        }
        .into()
    }

    /// The name the pane's folder line and an unidentified row give the folder.
    pub(super) fn name(self) -> String {
        match self {
            Self::FieldRecordings => FIELD_RECORDINGS_GROUP.into(),
            Self::FieldRecordingsDisc2 => "Disc 2".into(),
            _ => self.path(),
        }
    }

    /// The candidate's key, which is its folder's path.
    pub fn key(self) -> Vec<u8> {
        format!("{WATCHED}/{}", self.path()).into_bytes()
    }
}

/// How Northbound stands in Found.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Northbound {
    /// Its import is measuring loudness.
    Importing,
    /// Its import waits on a MusicBrainz that turns everyone away.
    WaitingOnMusicBrainz,
    /// Identified, waiting for its import.
    Identified,
}

/// What the Found list shows of the folders that a lookup or a selection changes.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FoundList {
    /// As most boards draw it: Low Tide Hours waits on the person.
    Matches,
    /// Low Tide Hours is open on its draft, so it waits on nothing.
    LowTideHoursOpen,
    /// Low Tide Hours' identification is running.
    LowTideHoursSearching,
    /// Low Tide Hours' identification waits on a MusicBrainz that turns everyone away.
    LowTideHoursBusy,
    /// Low Tide Hours' identification ended with a lookup that failed.
    LowTideHoursLookupFailed,
    /// Identify runs over the selected folders.
    Identifying,
}

impl Northbound {
    /// The step that Northbound's import is at, when it has one.
    pub(super) fn step(self) -> Option<BridgeImportStep> {
        match self {
            Self::Importing => {
                Some(BridgeImportStep::Running { phase: BridgeImportPhase::MeasuringLoudness })
            }
            Self::WaitingOnMusicBrainz => {
                Some(BridgeImportStep::Preparing { step: BridgePrepareStep::MusicBrainzBusy })
            }
            Self::Identified => None,
        }
    }
}

/// The offers of `actions`, each for one candidate.
pub(super) fn offers(actions: &[BridgeCandidateAction]) -> Vec<BridgeSelectionOffer> {
    actions.iter().map(|&action| offer(action, 1)).collect()
}

/// The offer of `action` to `count` of the selected candidates.
pub(super) fn offer(action: BridgeCandidateAction, count: u64) -> BridgeSelectionOffer {
    use BridgeCandidateAction as Action;
    let group = match action {
        Action::Import | Action::CancelImport | Action::Combine | Action::Separate => {
            BridgeCandidateActionGroup::Importing
        }
        Action::Identify
        | Action::CancelIdentification
        | Action::RetryIdentification
        | Action::ResetToFileMetadata
        | Action::ClearMetadata => BridgeCandidateActionGroup::Metadata,
        Action::Skip | Action::Restore => BridgeCandidateActionGroup::Placement,
        Action::RevealFolder => BridgeCandidateActionGroup::Folder,
    };
    BridgeSelectionOffer { action, count, enabled: count > 0, group }
}

/// What a folder with a draft offers.
pub(super) fn draft_offers() -> Vec<BridgeSelectionOffer> {
    use BridgeCandidateAction as Action;
    offers(&[
        Action::Import,
        Action::Combine,
        Action::ResetToFileMetadata,
        Action::ClearMetadata,
        Action::Skip,
        Action::RevealFolder,
    ])
}

/// What a folder that the lookups left to the person offers.
pub(super) fn needs_you_offers() -> Vec<BridgeSelectionOffer> {
    use BridgeCandidateAction as Action;
    offers(&[
        Action::Identify,
        Action::ResetToFileMetadata,
        Action::ClearMetadata,
        Action::Skip,
        Action::RevealFolder,
    ])
}

/// The file that the scan read the picture named `art` from.
pub(super) fn scanned(art: &str) -> bae_gpui_bae_kit::BridgeFileVersion {
    bae_gpui_bae_kit::BridgeFileVersion {
        path: format!("{art}.jpg").into_bytes(),
        size: 1,
        modified_at_ns: 0,
    }
}

/// The picture `art` of a folder.
pub(super) fn folder_picture(art: &str) -> BridgeCoverImageSource {
    BridgeCoverImageSource::Local { file: scanned(art) }
}

/// The MusicBrainz record of a release.
pub(super) fn music_brainz_record(key: &str) -> BridgeReleaseRecord {
    BridgeReleaseRecord {
        catalog: BridgeCatalog::MusicBrainz,
        url: format!("https://musicbrainz.org/release/{key}")
            .parse()
            .expect("a catalog's page is a web address"),
    }
}

/// A title credited to `artist`.
pub(super) fn album_line(title: &str, artist: &str) -> BridgeAlbumLine {
    BridgeAlbumLine::TitleAndPeople { title: title.into(), artist_line: credit(artist) }
}

/// What the row of a folder states besides the folder.
struct Row {
    folder: Folder,
    reading: BridgeTriageReading,
    cover: Option<&'static str>,
    live: BridgeTriageListLiveState,
    placement: BridgeTriagePlacement,
    import_status: Option<BridgeTriageImportStatus>,
}

impl Row {
    fn pending(
        folder: Folder,
        reading: BridgeTriageReading,
        cover: Option<&'static str>,
        live: BridgeTriageListLiveState,
    ) -> Self {
        Self {
            folder,
            reading,
            cover,
            live,
            placement: BridgeTriagePlacement::Pending,
            import_status: None,
        }
    }

    fn row(self) -> BridgeTriageRow {
        BridgeTriageRow {
            candidate_key: self.folder.key(),
            folder_name: self.folder.name(),
            watched_folder_path: WATCHED.into(),
            actionable: true,
            placement: self.placement,
            live: self.live,
            cover: self.cover.map(folder_picture),
            import_status: self.import_status,
            metadata_provenance: None,
            reading: self.reading,
        }
    }

    fn item(self) -> BridgeImportListItem {
        member(self, None)
    }
}

fn member(row: Row, group: Option<BridgeImportGroupMember>) -> BridgeImportListItem {
    let row = row.row();
    let stable_key = String::from_utf8(row.candidate_key.clone()).expect("a board's path");
    BridgeImportListItem::Candidate { stable_key, row, group }
}

/// A title whose release was read from a catalog's record.
fn identified(title: &str, artist: &str) -> BridgeTriageReading {
    BridgeTriageReading::Identified {
        album: album_line(title, artist),
        records: vec![music_brainz_record(title)],
    }
}

/// A title read from the files' tags.
fn prefilled(title: &str, artist: &str) -> BridgeTriageReading {
    BridgeTriageReading::Prefilled { album: album_line(title, artist) }
}

fn live(offers: Vec<BridgeSelectionOffer>) -> BridgeTriageListLiveState {
    BridgeTriageListLiveState { identifying: None, offers, badge: None, status: None }
}

fn badged(
    offers: Vec<BridgeSelectionOffer>,
    says: BridgePendingBadge,
    tone: BridgeBadgeTone,
) -> BridgeTriageListLiveState {
    BridgeTriageListLiveState { badge: Some(BridgeRowBadge { says, tone }), ..live(offers) }
}

fn needs_you(reason: BridgeNeedsYouReason) -> BridgeTriageListLiveState {
    let says = BridgePendingBadge::NeedsYou { reason };
    badged(needs_you_offers(), says, BridgeBadgeTone::Attention)
}

fn identifying(step: BridgeIdentifyingStep) -> BridgeTriageListLiveState {
    use BridgeCandidateAction as Action;
    let offers = offers(&[Action::Skip, Action::RevealFolder]);
    BridgeTriageListLiveState { identifying: Some(step), ..live(offers) }
}

fn with_status(status: BridgeTriageRowStatus) -> BridgeTriageListLiveState {
    BridgeTriageListLiveState { status: Some(status), ..live(Vec::new()) }
}

/// Field Recordings' two discs, under their folder's header.
fn group() -> [BridgeImportListItem; 3] {
    let header = BridgeImportGroupHeader {
        stable_key: FIELD_RECORDINGS_GROUP.into(),
        group: BridgeTriageGroup {
            key: BridgeFolderReleaseDecisionKey {
                watched_folder_path: WATCHED.into(),
                relative_folder: FIELD_RECORDINGS_GROUP.into(),
            },
            name: "Mara Quill \u{2014} Field Recordings (1979)".into(),
            combinable: true,
        },
        watched_folder_path: WATCHED.into(),
        expanded: true,
        entry_count: 2,
        shows_no_member: false,
    };
    let under = |last| Some(BridgeImportGroupMember { header: header.clone(), last });
    let first = Row::pending(
        Folder::FieldRecordings,
        identified("Field Recordings", "Mara Quill"),
        Some("Field Recordings"),
        live(draft_offers()),
    );
    let second = Row::pending(
        Folder::FieldRecordingsDisc2,
        BridgeTriageReading::Unidentified,
        None,
        identifying(BridgeIdentifyingStep::Running),
    );
    [
        BridgeImportListItem::GroupHeader { header: header.clone() },
        member(first, under(false)),
        member(second, under(true)),
    ]
}

/// The Found tab's rows.
pub(super) fn found(northbound: Northbound, list: FoundList) -> Vec<BridgeImportListItem> {
    use BridgeCandidateAction as Action;
    let identifying_run = list == FoundList::Identifying;
    let low_tide_hours = match list {
        FoundList::Matches => needs_you(BridgeNeedsYouReason::Matches { count: 3 }),
        FoundList::LowTideHoursOpen => live(draft_offers()),
        FoundList::LowTideHoursSearching => identifying(BridgeIdentifyingStep::Running),
        FoundList::LowTideHoursLookupFailed => {
            badged(draft_offers(), BridgePendingBadge::LookupError, BridgeBadgeTone::Failure)
        }
        FoundList::LowTideHoursBusy => BridgeTriageListLiveState {
            status: Some(BridgeTriageRowStatus::Line {
                line: BridgeTriageStateLine::MusicBrainzBusy,
            }),
            ..identifying(BridgeIdentifyingStep::Running)
        },
        FoundList::Identifying => identifying(BridgeIdentifyingStep::Running),
    };
    // A lookup that is still out, or that failed, has named no record for the folder.
    let low_tide_hours_reading = match list {
        FoundList::Matches | FoundList::LowTideHoursOpen => {
            identified("Low Tide Hours", "Mara Quill")
        }
        FoundList::LowTideHoursSearching
        | FoundList::LowTideHoursBusy
        | FoundList::LowTideHoursLookupFailed
        | FoundList::Identifying => prefilled("Low Tide Hours", "Mara Quill"),
    };
    let copper_sky = if identifying_run {
        identifying(BridgeIdentifyingStep::Queued)
    } else {
        needs_you(BridgeNeedsYouReason::NotFound)
    };
    let small_hours = if identifying_run {
        live(draft_offers())
    } else {
        identifying(BridgeIdentifyingStep::Queued)
    };
    let winter_kitchen = if identifying_run {
        live(draft_offers())
    } else {
        needs_you(BridgeNeedsYouReason::NotFound)
    };
    let northbound_live = match northbound.step() {
        Some(step) => with_status(BridgeTriageRowStatus::Line {
            line: BridgeTriageStateLine::Importing { step },
        }),
        None => live(draft_offers()),
    };
    let (long_weekend_reading, long_weekend_live) = if identifying_run {
        (prefilled("Long Weekend", "The Cold Assassins"), live(draft_offers()))
    } else {
        (
            identified("Long Weekend", "The Cold Assassins"),
            with_status(BridgeTriageRowStatus::QueuedToImport),
        )
    };
    let failed = Row {
        placement: BridgeTriagePlacement::Failed,
        import_status: Some(BridgeTriageImportStatus::Error {
            error: BridgeError::diagnostic(
                BridgeErrorCategory::Import,
                "Could not read 03 Second Floor.flac",
            ),
        }),
        ..Row::pending(
            Folder::PaperLanterns,
            prefilled("Paper Lanterns", "The Cold Assassins"),
            Some("Paper Lanterns"),
            badged(
                offers(&[Action::ResetToFileMetadata, Action::ClearMetadata]),
                BridgePendingBadge::ImportError,
                BridgeBadgeTone::Failure,
            ),
        )
    };
    let rows = [
        Row::pending(
            Folder::LowTideHours,
            low_tide_hours_reading,
            Some("Low Tide Hours"),
            low_tide_hours,
        ),
        Row::pending(
            Folder::CopperSky,
            prefilled("Copper Sky", "Odile Fen"),
            Some("Copper Sky"),
            copper_sky,
        ),
        Row::pending(
            Folder::Untitled,
            BridgeTriageReading::Unidentified,
            None,
            needs_you(BridgeNeedsYouReason::NothingToLookUp),
        ),
        Row::pending(
            Folder::SmallHours,
            prefilled("Small Hours", "Tomas Brell"),
            Some("Small Hours"),
            small_hours,
        ),
        Row::pending(
            Folder::WinterKitchen,
            prefilled("Winter Kitchen", "Odile Fen"),
            Some("Winter Kitchen"),
            winter_kitchen,
        ),
        Row::pending(
            Folder::Northbound,
            identified("Northbound", "Mara Quill"),
            Some("Northbound"),
            northbound_live,
        ),
        Row::pending(
            Folder::LongWeekend,
            long_weekend_reading,
            Some("Long Weekend"),
            long_weekend_live,
        ),
        failed,
    ];
    group().into_iter().chain(rows.map(Row::item)).collect()
}

/// The release a Done row's folder became.
pub(super) fn imported_release(folder: Folder) -> BridgeImportedRelease {
    BridgeImportedRelease {
        release_id: format!("release-{}", folder.path()),
        album_id: format!("album-{}", folder.path()),
    }
}

/// The Imported tab's rows, with Northbound uploading.
pub(super) fn imported() -> Vec<BridgeImportListItem> {
    let row = |folder: Folder, title: &'static str, artist, status| {
        let offers = offers(&[BridgeCandidateAction::RevealFolder]);
        Row {
            placement: BridgeTriagePlacement::Done,
            import_status: Some(BridgeTriageImportStatus::Complete {
                release: imported_release(folder),
            }),
            ..Row::pending(
                folder,
                identified(title, artist),
                Some(title),
                BridgeTriageListLiveState { status, ..live(offers) },
            )
        }
        .item()
    };
    let release_id = imported_release(Folder::Northbound).release_id;
    let uploading =
        BridgeTriageRowStatus::Line { line: BridgeTriageStateLine::Uploading { release_id } };
    vec![
        row(Folder::Northbound, "Northbound", "Mara Quill", Some(uploading)),
        row(Folder::Driftwood, "Driftwood", "Mara Quill", None),
        row(Folder::GlassHarbor, "Glass Harbor", "Ines Varga Trio", None),
        row(Folder::LateArrivals, "Late Arrivals", "The Cold Assassins", None),
    ]
}

fn invalid(
    folder: Folder,
    reason: BridgeInvalidReason,
    tags: Option<BridgeSkippedTags>,
    cover: Option<&str>,
) -> BridgeInvalidCandidate {
    BridgeInvalidCandidate {
        candidate_key: folder.key(),
        folder_path: folder.key(),
        source_folder_name: folder.name(),
        watched_folder_path: WATCHED.into(),
        separable: false,
        reason,
        tags,
        cover: cover.map(folder_picture),
    }
}

/// Harbor Waltz, two of whose audio files are damaged.
pub(super) fn harbor_waltz() -> BridgeInvalidCandidate {
    let tags = BridgeSkippedTags {
        album_title: "Harbor Waltz".into(),
        artist: Some(credit("Ada Lindqvist")),
    };
    let reason = BridgeInvalidReason::DamagedAudio { count: 2 };
    invalid(Folder::HarborWaltz, reason, Some(tags), Some("Glass Harbor"))
}

/// The Skipped tab's rows: the folder with no audio and Harbor Waltz.
pub(super) fn skipped() -> Vec<BridgeImportListItem> {
    let empty = invalid(Folder::Empty, BridgeInvalidReason::NoValidAudio, None, None);
    [empty, harbor_waltz()]
        .into_iter()
        .map(|invalid_candidate| BridgeImportListItem::Invalid {
            stable_key: String::from_utf8(invalid_candidate.candidate_key.clone())
                .expect("a board's path"),
            invalid_candidate,
        })
        .collect()
}
