//! What the pane reads of each folder that the boards open.

use bae_gpui_bae_kit::{
    bridge_edition_terms, bridge_media_terms, BridgeAlbumLine, BridgeArtistField, BridgeAudioFile,
    BridgeAudioFormat, BridgeBarcodeRow, BridgeCandidateAction, BridgeCandidateDraftSummary,
    BridgeCandidateImages, BridgeCandidateImportStatus, BridgeCandidateLiveState,
    BridgeCandidatePanePlacement, BridgeCandidateStage, BridgeCandidateTracks,
    BridgeCandidateUnplayedFiles, BridgeCoverImageSource, BridgeCredited, BridgeDraftAlbum,
    BridgeDraftReleaseLines, BridgeDurationClock, BridgeDurationUnits, BridgeEditionLabel,
    BridgeExistingPerson, BridgeFactTerm, BridgeFileAudition, BridgeFolderCandidate,
    BridgeFolderCheck, BridgeFolderImageFocus, BridgeFolderImageNeighbors, BridgeFolderImages,
    BridgeImportCandidateHead, BridgeImportStep, BridgeInvalidCandidateFiles, BridgeLabelRow,
    BridgeLeftOutAudio, BridgeLibraryAlbumLinks, BridgeLibraryAlbumMatch, BridgeLibraryStatus,
    BridgeListPlace, BridgeLookupCatalog, BridgeLookupRef, BridgeMappingContainer,
    BridgeMappingFile, BridgeMappingFileRow, BridgeMappingImage, BridgeMappingRole,
    BridgeMediaCount, BridgeMedium, BridgeMediumSide, BridgeMetadataPresentation,
    BridgeMetadataProvenance, BridgeNeedsYouReason, BridgePackaging, BridgePeopleStanding,
    BridgePersonAssignment, BridgePersonStanding, BridgePressingFacts, BridgePressingLink,
    BridgePressingOffers, BridgePreviewTarget, BridgeRawLabelEdit, BridgeRawPressingEdit,
    BridgeRawReleaseEdit, BridgeRawTrackEdit, BridgeReleaseArea, BridgeReleaseEditHead,
    BridgeReleaseLink, BridgeReleaseRecord, BridgeReleaseStatus, BridgeSheetBound,
    BridgeSheetGroup, BridgeSheetLines, BridgeSheetReferenceOptions, BridgeSheetSideChoice,
    BridgeSourceAudioDescriptor, BridgeSourceAudioLayout, BridgeSourceAudioSummary,
    BridgeStandingCredit, BridgeTrackArtistDisplay, BridgeTrackAudition,
    BridgeTrackPersonAssignments, BridgeTrackSide, BridgeTrackSource, BridgeTrackTableRow,
    BridgeTrackTableRun, BridgeTrackTableSide,
};
use bae_gpui_fake_core::{FakeCandidate, FakeInvalidFolder, FakeReleaseEditSnapshot};

use super::rows::{
    album_line, draft_offers, folder_picture, harbor_waltz, imported_release, music_brainz_record,
    needs_you_offers, offers, scanned, Folder, Northbound, WATCHED,
};

/// The picture file `name` of a folder, drawn as the artwork `art`.
pub(super) fn image(name: &str, art: &str) -> BridgeMappingImage {
    BridgeMappingImage { file_id: name.into(), name: name.into(), file: scanned(art) }
}

/// Northbound's two pictures.
pub(super) fn northbound_images() -> Vec<BridgeMappingImage> {
    vec![image("cover.jpg", "Northbound"), image("back.jpg", "Northbound back")]
}

/// The lightbox over Northbound's pictures, on its cover.
fn northbound_lightbox() -> BridgeFolderImages {
    let images = northbound_images();
    let neighbors = BridgeFolderImageNeighbors {
        previous: images[1].file_id.clone(),
        next: images[1].file_id.clone(),
    };
    let focus = BridgeFolderImageFocus { image: images[0].clone(), neighbors: Some(neighbors) };
    BridgeFolderImages { images, focus: Some(focus) }
}

fn flac(layout: BridgeSourceAudioLayout) -> BridgeSourceAudioSummary {
    BridgeSourceAudioSummary::Uniform {
        descriptor: BridgeSourceAudioDescriptor {
            layout,
            format: BridgeAudioFormat {
                codec: "FLAC".into(),
                sample_rate_hz: 44_100,
                bits_per_sample: Some(16),
                bitrate_kbps: None,
                channels: 2,
            },
        },
    }
}

fn clock(seconds: u32) -> BridgeDurationClock {
    BridgeDurationClock {
        negative: false,
        hours: None,
        minutes: seconds / 60,
        seconds: seconds % 60,
    }
}

/// The library artist `name`, as the pane's read answers its field of one.
fn library_artist(name: &str) -> BridgeArtistField {
    let artist = BridgeExistingPerson {
        person_id: name.into(),
        name: name.into(),
        sort_name: None,
        musicbrainz_artist_id: None,
        discogs_artist_id: None,
    };
    let artist = BridgePersonAssignment::Picked { artist, credit_name: None };
    BridgeArtistField {
        standing: BridgePeopleStanding::Library,
        credits: vec![BridgeStandingCredit {
            credited: BridgeCredited { artist, join: None },
            standing: BridgePersonStanding::Library { image: None },
        }],
    }
}

/// What a pressing states in its fields.
struct Pressing {
    year: &'static str,
    label: &'static str,
    catalog_number: &'static str,
    barcode: Option<&'static str>,
    discs: u32,
    packaging: Option<BridgePackaging>,
}

/// A CD on `label`, pressed in the US, with no barcode.
fn cd(year: &'static str, label: &'static str, catalog_number: &'static str) -> Pressing {
    Pressing { year, label, catalog_number, barcode: None, discs: 1, packaging: None }
}

impl Pressing {
    fn facts(&self) -> BridgePressingFacts {
        BridgePressingFacts {
            area: Some(BridgeReleaseArea::Country { code: "US".into() }),
            media: vec![BridgeMediaCount { medium: BridgeMedium::Cd, count: self.discs }],
            status: Some(BridgeReleaseStatus::Official),
            packaging: self.packaging,
            discogs_details: Vec::new(),
        }
    }

    fn edit(&self) -> BridgeRawPressingEdit {
        let place = BridgeListPlace { labelled: true, adds_row: true };
        let label = BridgeLabelRow {
            label: BridgeRawLabelEdit {
                name: self.label.into(),
                catalog_number: self.catalog_number.into(),
            },
            place: place.clone(),
            removal_name: self.label.into(),
        };
        let barcodes = self
            .barcode
            .map(|barcode| BridgeBarcodeRow { barcode: barcode.into(), place: place.clone() });
        BridgeRawPressingEdit {
            year: self.year.into(),
            labels: vec![label],
            barcodes: barcodes.into_iter().collect(),
            facts: self.facts(),
            media_is_empty: false,
            discogs_details_are_empty: true,
        }
    }

    /// The edition and copy lines of the draft, whose tracks play for `minutes`.
    fn lines(&self, minutes: u64) -> BridgeDraftReleaseLines {
        let facts = self.facts();
        let year = self.year.parse().expect("a board's year is a number");
        let label = BridgeEditionLabel {
            name: Some(self.label.into()),
            catalog_numbers: vec![self.catalog_number.into()],
        };
        BridgeDraftReleaseLines {
            edition_terms: bridge_edition_terms(
                Some(BridgeFactTerm::Year { year }),
                vec![label],
                facts.area,
            ),
            media_terms: bridge_media_terms(facts.media),
            pressing_details: Vec::new(),
            total_duration: Some(BridgeDurationUnits::MinutesOnly { minutes }),
        }
    }
}

/// A draft's pressing with nothing stated.
fn blank_pressing() -> BridgeRawPressingEdit {
    BridgeRawPressingEdit {
        year: String::new(),
        labels: Vec::new(),
        barcodes: Vec::new(),
        facts: BridgePressingFacts {
            area: None,
            media: Vec::new(),
            status: None,
            packaging: None,
            discogs_details: Vec::new(),
        },
        media_is_empty: true,
        discogs_details_are_empty: true,
    }
}

/// The audio one track of a draft plays.
struct Track {
    file: &'static str,
    title: &'static str,
    seconds: u32,
}

const fn track(file: &'static str, title: &'static str, seconds: u32) -> Track {
    Track { file, title, seconds }
}

const NORTHBOUND: [Track; 4] = [
    track("01 Northbound.flac", "Northbound", 291),
    track("02 Margins.flac", "Margins", 238),
    track("03 Salt Road.flac", "Salt Road", 320),
    track("04 Winter Light.flac", "Winter Light", 247),
];

const LOW_TIDE_HOURS: [Track; 5] = [
    track("01 Harbor Lights.flac", "Harbor Lights", 272),
    track("02 The Long Way Home.flac", "The Long Way Home", 312),
    track("03 Second Floor.flac", "Second Floor", 225),
    track("04 Low Tide Hours.flac", "Low Tide Hours", 303),
    track("05 Tin Roof.flac", "Tin Roof", 341),
];

const UNTITLED: [Track; 3] = [
    track("track01.flac", "", 252),
    track("track02.flac", "", 238),
    track("track03.flac", "", 320),
];

const SIDES: [Track; 2] =
    [track("01 Side A.flac", "Side A", 1_284), track("02 Side B.flac", "Side B", 1_342)];

fn preview(file: &str, start_sample: u64, end_sample: Option<u64>) -> BridgeTrackAudition {
    BridgeTrackAudition::Preview { audition: file_audition(file, start_sample, end_sample) }
}

/// What a press that plays part of `file` previews.
fn file_audition(file: &str, start_sample: u64, end_sample: Option<u64>) -> BridgeFileAudition {
    let target = BridgePreviewTarget {
        path: file.as_bytes().to_vec(),
        name: file.into(),
        start_sample,
        end_sample,
    };
    BridgeFileAudition { target, previewing: false }
}

/// The audio file `name` of `size` bytes, which plays.
fn playable_file(name: &str, size: u64) -> BridgeMappingFile {
    let audition = Some(file_audition(name, 0, None));
    BridgeMappingFile { audition, ..mapping_file(name, size, BridgeMappingRole::Audio) }
}

/// Track `number` of a draft, which plays `source`.
fn row(
    number: usize,
    title: &str,
    seconds: u32,
    file: Option<BridgeAudioFile>,
    source: BridgeTrackSource,
    audition: BridgeTrackAudition,
) -> BridgeTrackTableRow {
    BridgeTrackTableRow {
        track: BridgeRawTrackEdit {
            id: format!("draft-{number}"),
            title: title.into(),
            person_assignments: BridgeTrackPersonAssignments::AlbumPeople,
            file,
        },
        source,
        audition,
        position: number.to_string(),
        length: clock(seconds),
        listed_length: None,
        artist: if title.is_empty() {
            BridgeTrackArtistDisplay::Empty
        } else {
            BridgeTrackArtistDisplay::AlbumArtist
        },
        artist_editable: true,
    }
}

fn one_side(runs: Vec<BridgeTrackTableRun>) -> Vec<BridgeTrackTableSide> {
    vec![BridgeTrackTableSide { side: BridgeTrackSide::Flat, runs }]
}

/// Each of `tracks` on a file of its own.
fn file_tracks(tracks: &[Track]) -> Vec<BridgeTrackTableSide> {
    let runs = tracks.iter().zip(1..).map(|(track, number)| {
        let file = BridgeAudioFile::Standalone { file_id: track.file.into() };
        let source = BridgeTrackSource::File { name: track.file.into() };
        let audition = preview(track.file, 0, None);
        let row = row(number, track.title, track.seconds, Some(file), source, audition);
        BridgeTrackTableRun::Track { row }
    });
    one_side(runs.collect())
}

/// The rip log, which no track plays.
fn rip_log() -> Vec<BridgeMappingFileRow> {
    vec![BridgeMappingFileRow::File {
        file: mapping_file("rip.log", 4_000, BridgeMappingRole::Document),
    }]
}

fn mapping_file(name: &str, size: u64, role: BridgeMappingRole) -> BridgeMappingFile {
    BridgeMappingFile { file_id: name.into(), name: name.into(), size, audition: None, role }
}

fn candidate_folder(folder: Folder) -> BridgeFolderCandidate {
    BridgeFolderCandidate {
        parts: Vec::new(),
        candidate_key: folder.key(),
        folder_path: folder.key(),
        source_folder_name: folder.name(),
        watched_folder_path: WATCHED.into(),
        file_metadata_identity: "board".into(),
        skipped: false,
    }
}

/// The head of a folder that is being drafted, on its draft.
fn drafting_head(folder: Folder) -> BridgeImportCandidateHead {
    BridgeImportCandidateHead {
        candidate: candidate_folder(folder),
        part_count: 0,
        actionable: true,
        placement: BridgeCandidatePanePlacement::Pending { folder_check: None },
        live: BridgeCandidateLiveState { import: None, offers: draft_offers(), needs_you: None },
        import_status: None,
        takes_picks: true,
        stage: BridgeCandidateStage::Drafting {
            failure: None,
            pane_failure: None,
            opens_on: BridgeMetadataPresentation::Draft,
        },
    }
}

/// The pane of `folder` on Find online, which the lookups left to the person for `reason`.
fn find_online_head(folder: Folder, reason: BridgeNeedsYouReason) -> BridgeImportCandidateHead {
    let mut head = drafting_head(folder);
    head.live = BridgeCandidateLiveState {
        import: None,
        offers: needs_you_offers(),
        needs_you: Some(reason),
    };
    head.stage = BridgeCandidateStage::Drafting {
        failure: None,
        pane_failure: None,
        opens_on: BridgeMetadataPresentation::FindOnline,
    };
    head
}

/// What a draft read from the release `key` of MusicBrainz states of it, besides its values.
fn from_record(summary: &mut BridgeCandidateDraftSummary, key: &str) {
    let record = BridgeLookupRef { catalog: BridgeLookupCatalog::MusicBrainz, key: key.to_owned() };
    summary.metadata_provenance =
        Some(BridgeMetadataProvenance::ExternalRelease { record: record.clone() });
    summary.release_link = Some(BridgeReleaseLink::Pressing {
        link: BridgePressingLink { record, partners: Vec::new() },
    });
    summary.records = Some(vec![music_brainz_record(key)]);
}

/// A draft of `values`, over `tracks` tracks, with nothing read from a catalog.
fn summary(
    values: BridgeRawReleaseEdit,
    line: BridgeAlbumLine,
    cover: Option<&str>,
    tracks: u32,
) -> BridgeCandidateDraftSummary {
    BridgeCandidateDraftSummary {
        picked_library_status: None,
        metadata_draft: values,
        album_line: line,
        pressing_offers: BridgePressingOffers { media: Vec::new(), discogs_details: Vec::new() },
        release_lines: None,
        metadata_draft_is_blank: false,
        metadata_provenance: None,
        release_link: None,
        cover: cover.map(folder_picture),
        has_cover_options: cover.is_some(),
        source_audio: Some(flac(BridgeSourceAudioLayout::File)),
        track_count: tracks,
        untitled_track_count: 0,
        records: None,
    }
}

fn values(title: &str, year: &str, pressing: BridgeRawPressingEdit) -> BridgeRawReleaseEdit {
    BridgeRawReleaseEdit { album_title: title.into(), album_year: year.into(), pressing }
}

/// A folder's reads with a draft's `summary`, its `tracks` and the files `files` that no track
/// plays.
fn folder(
    head: BridgeImportCandidateHead,
    summary: BridgeCandidateDraftSummary,
    artist: &str,
    tracks: Vec<BridgeTrackTableSide>,
    files: Vec<BridgeMappingFileRow>,
    images: Vec<BridgeMappingImage>,
) -> FakeCandidate {
    FakeCandidate {
        head,
        summary: Some(summary),
        album_artists: Some(library_artist(artist)),
        tracks: Some(BridgeCandidateTracks { sides: tracks }),
        files: Some(BridgeCandidateUnplayedFiles { rows: files }),
        images: Some(BridgeCandidateImages { images }),
        filed_album: Some(BridgeDraftAlbum::New),
        left_out: None,
        identify: None,
        lightbox: None,
    }
}

/// Northbound, on its draft or on its running import as `standing` has it. With `left_out` the
/// picked release has no track for two of the folder's audio files.
pub fn northbound(standing: Northbound, left_out: bool) -> FakeCandidate {
    let pressing = cd("1974", "Harbor Records", "HR-0412");
    let mut draft = summary(
        values("Northbound", "1974", pressing.edit()),
        album_line("Northbound", "Mara Quill"),
        Some("Northbound"),
        4,
    );
    draft.release_lines = Some(pressing.lines(18));
    from_record(&mut draft, "northbound");
    let mut head = drafting_head(Folder::Northbound);
    if standing == Northbound::Importing {
        let step = BridgeImportStep::Running {
            phase: bae_gpui_bae_kit::BridgeImportPhase::MeasuringLoudness,
        };
        head.live = BridgeCandidateLiveState {
            import: Some(step.clone()),
            offers: offers(&[]),
            needs_you: None,
        };
        head.import_status = Some(BridgeCandidateImportStatus::Importing { step });
        head.takes_picks = false;
    }
    let mut built =
        folder(head, draft, "Mara Quill", file_tracks(&NORTHBOUND), rip_log(), northbound_images());
    built.left_out = left_out.then(|| BridgeLeftOutAudio {
        file_count: 2,
        files: vec!["05 Northbound (demo).flac".into(), "06 Margins (live).flac".into()],
    });
    built.lightbox = Some(northbound_lightbox());
    built
}

/// Low Tide Hours' draft, read from MusicBrainz and Discogs.
fn low_tide_hours_draft() -> BridgeCandidateDraftSummary {
    let pressing =
        Pressing { barcode: Some("0 41234 56789 2"), ..cd("1992", "Harbor Records", "HR-1042") };
    let mut draft = summary(
        values("Low Tide Hours", "1992", pressing.edit()),
        album_line("Low Tide Hours", "Mara Quill"),
        Some("Low Tide Hours"),
        5,
    );
    from_record(&mut draft, "low-tide-hours");
    let discogs = BridgeReleaseRecord {
        catalog: bae_gpui_bae_kit::BridgeCatalog::Discogs,
        url: "https://www.discogs.com/release/low-tide-hours"
            .parse()
            .expect("a catalog's page is a web address"),
    };
    draft.records.as_mut().expect("the draft is read from a record").push(discogs);
    draft
}

fn low_tide_hours_folder(
    head: BridgeImportCandidateHead,
    draft: BridgeCandidateDraftSummary,
) -> FakeCandidate {
    folder(
        head,
        draft,
        "Mara Quill",
        file_tracks(&LOW_TIDE_HOURS),
        rip_log(),
        vec![image("cover.jpg", "Low Tide Hours")],
    )
}

/// Low Tide Hours on its draft, as the pane opens on the first folder of a selection.
pub(super) fn low_tide_hours() -> FakeCandidate {
    low_tide_hours_folder(drafting_head(Folder::LowTideHours), low_tide_hours_draft())
}

/// Low Tide Hours, a release the library already holds.
pub fn low_tide_hours_in_library() -> FakeCandidate {
    let album = BridgeLibraryAlbumMatch {
        album_id: "album-low-tide-hours".into(),
        album_title: "Low Tide Hours".into(),
    };
    let mut draft = low_tide_hours_draft();
    draft.picked_library_status =
        Some(BridgeLibraryStatus::ReleaseHeld { albums: BridgeLibraryAlbumLinks::One { album } });
    let mut built = low_tide_hours_folder(drafting_head(Folder::LowTideHours), draft);
    built.filed_album = Some(BridgeDraftAlbum::Named {
        album_id: "album-low-tide-hours".into(),
        line: album_line("Low Tide Hours", "Mara Quill"),
    });
    built
}

/// Low Tide Hours on Find online, where the lookups found three releases.
pub(super) fn low_tide_hours_on_find_online() -> FakeCandidate {
    let reason = BridgeNeedsYouReason::Matches { count: 3 };
    let head = find_online_head(Folder::LowTideHours, reason);
    low_tide_hours_folder(head, low_tide_hours_draft())
}

/// A folder that no catalog has, on Find online with the draft its files' tags give.
pub(super) fn not_found(folder_at: Folder, title: &str) -> FakeCandidate {
    let head = find_online_head(folder_at, BridgeNeedsYouReason::NotFound);
    let mut draft = summary(
        values(title, "", blank_pressing()),
        album_line(title, "Odile Fen"),
        Some(title),
        2,
    );
    draft.metadata_provenance = Some(BridgeMetadataProvenance::FileMetadata);
    folder(
        head,
        draft,
        "Odile Fen",
        file_tracks(&SIDES),
        Vec::new(),
        vec![image(&format!("{title}.jpg"), title)],
    )
}

/// untitled 07, from whose files bae read nothing to look it up by.
pub fn untitled() -> FakeCandidate {
    let reason = BridgeNeedsYouReason::NothingToLookUp;
    let mut head = drafting_head(Folder::Untitled);
    head.live = BridgeCandidateLiveState {
        import: None,
        offers: needs_you_offers(),
        needs_you: Some(reason),
    };
    let mut draft = summary(
        values("", "", blank_pressing()),
        BridgeAlbumLine::Untitled { artist_line: None },
        None,
        3,
    );
    draft.metadata_draft_is_blank = true;
    draft.untitled_track_count = 3;
    let mut built = folder(head, draft, "", file_tracks(&UNTITLED), Vec::new(), Vec::new());
    built.album_artists =
        Some(BridgeArtistField { standing: BridgePeopleStanding::Library, credits: Vec::new() });
    built.filed_album = None;
    built
}

/// The sheet of disc `disc` of Field Recordings, which plays `audio` or names audio that the
/// folder lacks.
fn sheet(disc: u32, audio: Option<&str>) -> BridgeSheetGroup {
    let line = BridgeSheetReferenceOptions {
        file_reference: format!("Field Recordings CD{disc}.flac"),
        bound: audio
            .map(|audio| BridgeMappingContainer { file_id: audio.into(), name: audio.into() }),
        options: Vec::new(),
    };
    let (bound, bound_audio, unbound_references) = match line.bound.clone() {
        Some(container) => (
            BridgeSheetBound::Describes { container },
            BridgeSheetLines::One { reference: line },
            BridgeSheetLines::None,
        ),
        None => (
            BridgeSheetBound::Unresolved { requested: vec![line.file_reference.clone()] },
            BridgeSheetLines::None,
            BridgeSheetLines::One { reference: line },
        ),
    };
    let choices: Vec<_> = (1..=2)
        .map(|disc| BridgeSheetSideChoice {
            side: BridgeMediumSide { medium: disc, side: 1 },
            heading: BridgeTrackSide::Disc { disc },
        })
        .collect();
    let name = format!("Field Recordings CD{disc}.cue");
    BridgeSheetGroup {
        sheet_id: name.clone(),
        name,
        bound,
        bound_audio,
        unbound_references,
        assigned: Some(choices[disc as usize - 1].clone()),
        side_choices: choices,
    }
}

/// Field Recordings: two CD sheets, the first bound to its audio and carving three tracks, the
/// second waiting for the audio it names. The release lists no tracks.
pub fn field_recordings() -> FakeCandidate {
    let audio = "Field Recordings CD1.flac";
    let entries = [("Slow Morning", 622), ("Weather Report Card", 276), ("Night Ferry", 276)];
    let mut start = 0;
    let rows = entries.iter().zip(1..).map(|(&(title, seconds), number)| {
        let from = start;
        start += seconds;
        let file = BridgeAudioFile::SheetSlice {
            file_id: audio.into(),
            sheet_id: "Field Recordings CD1.cue".into(),
            index: number as u32 - 1,
        };
        let source = BridgeTrackSource::SheetSlice { start: clock(from) };
        let samples = |seconds: u32| u64::from(seconds) * 44_100;
        let audition = preview(audio, samples(from), Some(samples(start)));
        row(number, title, seconds, Some(file), source, audition)
    });
    let runs = vec![
        BridgeTrackTableRun::Sheet { sheet: sheet(1, Some(audio)), rows: rows.collect() },
        BridgeTrackTableRun::Sheet { sheet: sheet(2, None), rows: Vec::new() },
    ];
    let pressing = Pressing {
        discs: 2,
        packaging: Some(BridgePackaging::JewelCase),
        ..cd("1979", "Harbor Records", "HR-0779")
    };
    let mut draft = summary(
        values("Field Recordings", "1979", pressing.edit()),
        album_line("Field Recordings", "Mara Quill"),
        Some("Field Recordings"),
        3,
    );
    draft.source_audio = Some(flac(BridgeSourceAudioLayout::Cue));
    from_record(&mut draft, "field-recordings");
    let mut head = drafting_head(Folder::FieldRecordings);
    head.placement = BridgeCandidatePanePlacement::Pending {
        folder_check: Some(BridgeFolderCheck::SourceTracksUnknown),
    };
    folder(head, draft, "Mara Quill", one_side(runs), Vec::new(), Vec::new())
}

/// Northbound after its import, which has the pictures its scan read.
pub fn northbound_imported() -> FakeCandidate {
    let release = imported_release(Folder::Northbound);
    let mut head = drafting_head(Folder::Northbound);
    head.placement = BridgeCandidatePanePlacement::Done;
    head.live = BridgeCandidateLiveState {
        import: None,
        offers: offers(&[BridgeCandidateAction::RevealFolder]),
        needs_you: None,
    };
    head.import_status = Some(BridgeCandidateImportStatus::Complete { release: release.clone() });
    head.takes_picks = false;
    head.stage = BridgeCandidateStage::Imported { release };
    FakeCandidate {
        head,
        summary: None,
        album_artists: None,
        tracks: None,
        files: None,
        images: Some(BridgeCandidateImages { images: northbound_images() }),
        filed_album: None,
        left_out: None,
        identify: None,
        lightbox: Some(northbound_lightbox()),
    }
}

/// What the library holds for the imported Northbound, as its editor opens on it.
pub(super) fn northbound_release(
    cover: bae_gpui_bae_kit::BridgeImageRef,
) -> FakeReleaseEditSnapshot {
    let pressing = cd("1974", "Harbor Records", "HR-0412");
    let offers = BridgePressingOffers { media: Vec::new(), discogs_details: Vec::new() };
    let mut release =
        FakeReleaseEditSnapshot::new(values("Northbound", "1974", pressing.edit()), offers);
    release.head = Some(BridgeReleaseEditHead {
        cover: Some(cover),
        source_audio: Some(flac(BridgeSourceAudioLayout::File)),
        records: Some(vec![music_brainz_record("northbound")]),
    });
    release.album_artists = Some(library_artist("Mara Quill"));
    let mut tracks = file_tracks(&NORTHBOUND);
    for run in &mut tracks[0].runs {
        if let BridgeTrackTableRun::Track { row } = run {
            row.audition = BridgeTrackAudition::LibraryTrack;
        }
    }
    release.tracks = Some(tracks);
    release.files = Some(rip_log());
    release.filed_album = Some(BridgeDraftAlbum::Named {
        album_id: imported_release(Folder::Northbound).album_id,
        line: album_line("Northbound", "Mara Quill"),
    });
    release
}

/// Harbor Waltz as its read answers it: its one picture, then its other files, two of its
/// audio files damaged.
pub(super) fn harbor_waltz_folder() -> FakeInvalidFolder {
    use bae_gpui_bae_kit::BridgeAudioDamage as Damage;
    use BridgeMappingRole as Role;
    let files = vec![
        playable_file("01 Harbor Waltz.flac", 28_400_000),
        mapping_file("02 Night Shift.flac", 0, Role::DamagedAudio { damage: Damage::Empty }),
        mapping_file(
            "03 Tide Table.flac",
            31_200_000,
            Role::DamagedAudio { damage: Damage::Unreadable },
        ),
        playable_file("04 Last Ferry.flac", 26_900_000),
        mapping_file("notes.txt", 2_000, Role::Document),
    ];
    FakeInvalidFolder {
        head: harbor_waltz(),
        files: BridgeInvalidCandidateFiles { files },
        images: BridgeCandidateImages { images: vec![image("folder.jpg", "Glass Harbor")] },
    }
}

/// The cover of a release that a catalog serves, whose picture is `art`'s.
pub(super) fn catalog_cover(art: &str) -> BridgeCoverImageSource {
    BridgeCoverImageSource::Remote {
        image: bae_gpui_bae_kit::BridgeRemoteImageSet { url: art.into(), downscaled: Vec::new() },
    }
}
