//! The open album that the editor boards draw behind the release editor, and the release the
//! editor opens on.

use std::{ops::RangeInclusive, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_reidentify_key, BridgeAlbumLine, BridgeArtistField, BridgeBarcodeRow, BridgeCatalog,
    BridgeCatalogApplyStep, BridgeCoverChoice, BridgeCoverImageSource, BridgeCoverImageType,
    BridgeCoverKey, BridgeCoverLabel, BridgeCoverSelection, BridgeCredited, BridgeDiscogsDetail,
    BridgeDraftAlbum, BridgeDurationClock, BridgeError, BridgeErrorCategory, BridgeFileAudition,
    BridgeGalleryGroupKind, BridgeGallerySource, BridgeLabelRow, BridgeListPlace,
    BridgeMappingContainer, BridgeMappingFile, BridgeMappingFileRow, BridgeMappingRole,
    BridgeMediaCount, BridgeMedium, BridgeMediumSide, BridgePeopleStanding, BridgePersonAssignment,
    BridgePersonStanding, BridgePictureFit, BridgePictureName, BridgePressingFacts,
    BridgePressingOffers, BridgePreviewTarget, BridgeRawBarcodeEdit, BridgeRawLabelEdit,
    BridgeRawPressingEdit, BridgeRawReleaseEdit, BridgeRawTrackEdit, BridgeReleaseArea,
    BridgeReleaseEditHead, BridgeReleaseGallery, BridgeReleaseImage, BridgeReleasePicture,
    BridgeReleasePictureGroup, BridgeReleaseRecord, BridgeReleaseStatus,
    BridgeRemoteCoverSelection, BridgeRemoteImageSet, BridgeSheetBound, BridgeSheetGroup,
    BridgeSheetLine, BridgeSheetLineChoices, BridgeSheetLines, BridgeSheetSideChoice,
    BridgeSourceAudioDescriptor, BridgeSourceAudioLayout, BridgeSourceAudioSummary,
    BridgeStandingCredit, BridgeTrackArtistDisplay, BridgeTrackAudition, BridgeTrackSide,
    BridgeTrackSource, BridgeTrackTableRow, BridgeTrackTableRun, BridgeTrackTableSide,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_fake_core::{FakeBridgeHost, FakeImages, FakeLibrary, FakeReleaseEditSnapshot};

use super::{answer_gallery, page_of};
use crate::{
    board_picture_bytes, cd_flac,
    import::{answer_catalog_cover, low_tide_hours_matches, Matches},
    main_window::{self, answer_library_picture, GridAlbum},
    people_picker::{self, Catalogs},
    release_gallery::show,
};

/// The album that the editor boards open and edit.
pub const ALBUM: GridAlbum = GridAlbum {
    id: "album-northbound",
    release_id: "release-northbound",
    title: "Northbound",
    artist: "Mara Quill",
    year: 1974,
};

const COVER_FILE: &str = "cover.jpg";
/// The artist that the second track has of its own.
const GUEST: &str = "Odile Fen";
const TRACKS: [(&str, u64); 4] =
    [("Northbound", 291), ("Margins", 238), ("Salt Road", 320), ("Winter Light", 247)];

/// [`main_window::library`] with [`ALBUM`] first and open, whose release has a second label, a barcode and two details, each track has a file of its
/// own, and the second track has an artist of its own.
pub fn library() -> FakeBridgeHost {
    FakeBridgeHost::with_library(northbound())
}

fn northbound() -> FakeLibrary {
    editing(filled())
}

/// What the editor opens on for [`library`].
fn filled() -> FakeReleaseEditSnapshot {
    let mut snapshot = imported_snapshot();
    let pressing = &mut snapshot.values.pressing;
    pressing.labels = vec![
        label("Harbor Records", "HR-0412", BridgeListPlace { labelled: true, adds_row: false }),
        label("Tidewater Music", "TW-88", BridgeListPlace { labelled: false, adds_row: true }),
    ];
    pressing.barcodes = vec![BridgeBarcodeRow {
        barcode: BridgeRawBarcodeEdit { id: "barcode-1".into(), code: "0 41234 56789 2".into() },
        place: BridgeListPlace { labelled: true, adds_row: true },
    }];
    pressing.facts.discogs_details =
        vec![BridgeDiscogsDetail::Reissue, BridgeDiscogsDetail::Remastered];
    pressing.discogs_details_are_empty = false;
    let guest = credit(GUEST, BridgePersonStanding::Library { image: None });
    let sides = snapshot.tracks.as_mut().expect("the release has tracks");
    let BridgeTrackTableRun::Track { row } = &mut sides[0].runs[1] else {
        panic!("each track of the release has a file of its own");
    };
    row.artist = BridgeTrackArtistDisplay::Own {
        field: BridgeArtistField { standing: BridgePeopleStanding::Library, credits: vec![guest] },
    };
    snapshot
}

/// [`library`] before the person filled it in: one label, no barcode or detail, and each track
/// by the album's artists.
pub fn as_imported() -> FakeBridgeHost {
    FakeBridgeHost::with_library(editing(imported_snapshot()))
}

fn imported_snapshot() -> FakeReleaseEditSnapshot {
    let mut snapshot = snapshot(vec![only_label()]);
    let rows = TRACKS.iter().zip(1..).map(|(&(title, seconds), number)| {
        let file = format!("{number:02} {title}.flac");
        track_row(title, number, seconds, BridgeTrackSource::File { name: file })
    });
    let runs = rows.map(|row| BridgeTrackTableRun::Track { row }).collect();
    snapshot.tracks = Some(vec![BridgeTrackTableSide { side: BridgeTrackSide::Flat, runs }]);
    snapshot.files = Some(vec![file("rip.log", 4_000, BridgeMappingRole::Document)]);
    snapshot
}

/// [`library`] where the album artist field credits `credited`, the library has a picture of
/// each person the field's dropdown pictures, and, with `catalogs`, a search for
/// [`people_picker::TYPED`] answers as they say.
pub fn crediting(credited: BridgeArtistField, catalogs: Option<Catalogs>) -> FakeBridgeHost {
    let mut snapshot = filled();
    snapshot.album_artists = Some(credited);
    let mut library = editing(snapshot);
    for name in people_picker::PICTURED {
        let picture = board_picture_bytes(name);
        answer_library_picture(&library, &people_picker::picture_of(name), picture);
    }
    if let Some(catalogs) = catalogs {
        let people = Arc::get_mut(&mut library.people).expect("no session reads the people");
        people_picker::answer_search(people, catalogs);
    }
    FakeBridgeHost::with_library(library)
}

/// The image of the release that one cue sheet divides into the four tracks, and the rip of it
/// that the release has beside it.
const CUE_IMAGE: &str = "Northbound.flac";
const CUE_RIP: &str = "Northbound (2019 rip).flac";
const CUE_SHEET: &str = "Northbound.cue";

/// [`library`] with a release that is one image, which a cue sheet divides into the four
/// tracks.
pub fn cue_image() -> FakeBridgeHost {
    FakeBridgeHost::with_library(editing(dividing(CUE_IMAGE, CUE_RIP)))
}

/// [`cue_image`] after the person gave the sheet the rip to play, so that a save reads the rip
/// before it writes. The third track has a listed length.
pub fn reading_a_file() -> FakeBridgeHost {
    let mut snapshot = dividing(CUE_RIP, CUE_IMAGE);
    let sides = snapshot.tracks.as_mut().expect("the release has tracks");
    let BridgeTrackTableRun::Sheet { rows, .. } = &mut sides[0].runs[0] else {
        panic!("the sheet divides the image");
    };
    rows[2].listed_length = Some(clock(327));
    snapshot.files_to_read = Some(vec![CUE_RIP.into()]);
    FakeBridgeHost::with_library(editing(snapshot))
}

/// [`cue_image`] with the sheet ignored, so that the release is the rip as one new track, and
/// with a save that deletes the data of the sheet's tracks only once the person says to.
pub fn dropping_tracks() -> FakeBridgeHost {
    let mut snapshot = snapshot(vec![only_label()]);
    let mut ignored = sheet(1, CUE_SHEET, Some(CUE_RIP));
    ignored.assigned = None;
    let seconds = TRACKS.iter().map(|&(_, seconds)| seconds).sum();
    let source = BridgeTrackSource::File { name: CUE_RIP.into() };
    let mut row = track_row(CUE_RIP.trim_end_matches(".flac"), 1, seconds, source);
    row.audition = BridgeTrackAudition::Unsaved;
    let runs = vec![BridgeTrackTableRun::Track { row }];
    snapshot.tracks = Some(vec![BridgeTrackTableSide { side: BridgeTrackSide::Flat, runs }]);
    snapshot.files = Some(vec![
        BridgeMappingFileRow::Sheet { sheet: ignored },
        file("Northbound.log", 4_000, BridgeMappingRole::Document),
    ]);
    let mut library = editing(snapshot);
    library.release_edit_save = Some(Arc::new(|saved, accepts_track_data_loss| {
        if !accepts_track_data_loss {
            let lost = BridgeErrorCategory::TrackDataWouldBeLost;
            return Err(BridgeError::diagnostic(lost, "4 tracks"));
        }
        Ok((ALBUM.id.into(), saved.clone()))
    }));
    FakeBridgeHost::with_library(library)
}

/// What the editor opens on where [`CUE_SHEET`] divides `played` into the four tracks, and the
/// release also has `unplayed`.
fn dividing(played: &str, unplayed: &str) -> FakeReleaseEditSnapshot {
    let mut snapshot = snapshot(vec![only_label()]);
    let mut start = 0;
    let rows = TRACKS
        .iter()
        .zip(1..)
        .map(|(&(title, seconds), number)| {
            let source = BridgeTrackSource::SheetSlice { start: clock(start) };
            start += seconds;
            track_row(title, number, seconds, source)
        })
        .collect();
    let sheet = sheet(1, CUE_SHEET, Some(played));
    let run = BridgeTrackTableRun::Sheet { sheet, rows };
    snapshot.tracks =
        Some(vec![BridgeTrackTableSide { side: BridgeTrackSide::Flat, runs: vec![run] }]);
    snapshot.files = Some(vec![
        file(unplayed, 121_000_000, BridgeMappingRole::Other),
        file("Northbound.log", 4_000, BridgeMappingRole::Document),
    ]);
    snapshot
}

/// [`library`] where the editor's identification of the release lists releases, and an apply of
/// one waits on a MusicBrainz that turns everyone away.
pub fn applying_while_busy() -> FakeBridgeHost {
    let mut library = northbound();
    let mut found = low_tide_hours_matches(Matches::Plain);
    found.head.candidate.candidate_key = bridge_reidentify_key(ALBUM.release_id.into());
    let candidates = Arc::get_mut(&mut library.candidates).expect("the new library's folders");
    candidates.found.push(found);
    library.release_edit_apply_step = Some(BridgeCatalogApplyStep::MusicBrainzBusy);
    answer_catalog_cover(&mut library, "Low Tide Hours");
    FakeBridgeHost::with_library(library)
}

/// [`library`] where a save of the release waits on a MusicBrainz that turns everyone away.
pub fn saving_while_busy() -> FakeBridgeHost {
    let mut library = northbound();
    library.release_edit_save_waits = true;
    FakeBridgeHost::with_library(library)
}

/// The library of the editor boards, with [`ALBUM`]'s page and an editor that opens on
/// `snapshot`.
fn editing(snapshot: FakeReleaseEditSnapshot) -> FakeLibrary {
    let mut library = main_window::library_beginning_with(ALBUM);
    library.albums.page = Some(Arc::new(page_of(ALBUM, &TRACKS, None)));
    let cover_file =
        release_picture(BridgeGallerySource::ReleaseFile { file_id: COVER_FILE.into() });
    // The editor's Images tiles are 128 points wide, drawn at two pixels a point.
    library.images.answer_image(
        &ImageContent::from(cover_file),
        ImageStore::<FakeImages>::pixel_width(128., 2.),
        BridgePictureFit::Cover,
        Ok(Some(board_picture_bytes(ALBUM.title))),
    );
    *library.release_edit.get_mut().expect("the fake library's release editor") =
        Some((ALBUM.release_id.into(), snapshot));
    library
}

/// [`library`] where the Change cover sheet lists the release's cover file and, when
/// `catalog_linked`, the front of the record that the release is linked to.
pub fn choosing_a_cover(catalog_linked: bool) -> FakeBridgeHost {
    offering_covers(northbound(), catalog_linked)
}

/// [`choosing_a_cover`] over the release of [`as_imported`], linked to its record.
pub fn choosing_a_cover_as_imported() -> FakeBridgeHost {
    offering_covers(editing(imported_snapshot()), true)
}

fn offering_covers(mut library: FakeLibrary, catalog_linked: bool) -> FakeBridgeHost {
    let file = picture(
        BridgeCoverKey::File { file_id: COVER_FILE.into() },
        release_picture(BridgeGallerySource::ReleaseFile { file_id: COVER_FILE.into() }),
        BridgePictureName::File { name: COVER_FILE.into() },
        BridgeCoverChoice::Cover,
    );
    let cover = file.key.clone();
    let mut groups = vec![group(BridgeGalleryGroupKind::ReleaseFiles, file)];
    if catalog_linked {
        let url = "https://example.invalid/Discogs/northbound";
        let image = BridgeRemoteImageSet { url: url.into(), downscaled: Vec::new() };
        let label = BridgeCoverLabel::Gallery {
            types: vec![BridgeCoverImageType::Front],
            comment: String::new(),
        };
        let selection =
            BridgeRemoteCoverSelection { image: image.clone(), source: BridgeCatalog::Discogs };
        let front = picture(
            BridgeCoverKey::Remote { url: url.into() },
            BridgeCoverImageSource::Remote { image },
            BridgePictureName::Catalog { label },
            BridgeCoverChoice::Offered {
                selection: BridgeCoverSelection::RemoteCover { selection },
            },
        );
        let kind = BridgeGalleryGroupKind::Catalog { source_name: "Discogs".into() };
        let page = "https://www.discogs.com/release/1".parse().expect("a fixed address parses");
        groups.push(BridgeReleasePictureGroup { discogs_page: Some(page), ..group(kind, front) });
    }
    let artwork = board_picture_bytes(ALBUM.title);
    for group in &groups {
        for picture in &group.pictures {
            let answer = Ok(Some(artwork.clone()));
            library.images.answer_picture_at_every_size(&picture.image, answer);
        }
    }
    let mut gallery = BridgeReleaseGallery {
        groups,
        pending: Vec::new(),
        catalog_linked,
        waiting: false,
        cover: Some(cover.clone()),
        shows_strip: true,
        keeps_discogs_line: catalog_linked,
        shown: None,
    };
    show(&mut gallery, &cover);
    answer_gallery(&mut library, ALBUM.release_id, None, gallery);
    FakeBridgeHost::with_library(library)
}

fn release_picture(source: BridgeGallerySource) -> BridgeCoverImageSource {
    BridgeCoverImageSource::ReleaseImage { release_id: ALBUM.release_id.into(), source }
}

fn picture(
    key: BridgeCoverKey,
    image: BridgeCoverImageSource,
    name: BridgePictureName,
    choice: BridgeCoverChoice,
) -> BridgeReleasePicture {
    BridgeReleasePicture { key, image, name, choice }
}

fn group(kind: BridgeGalleryGroupKind, picture: BridgeReleasePicture) -> BridgeReleasePictureGroup {
    BridgeReleasePictureGroup {
        kind,
        count: 1,
        waiting: false,
        discogs_page: None,
        pictures: vec![picture],
    }
}

/// What the editor opens on: the values the boards fill in, changed and not yet saved.
fn snapshot(labels: Vec<BridgeLabelRow>) -> FakeReleaseEditSnapshot {
    let values = BridgeRawReleaseEdit {
        album_title: ALBUM.title.into(),
        album_year: ALBUM.year.to_string(),
        pressing: BridgeRawPressingEdit {
            year: ALBUM.year.to_string(),
            labels,
            barcodes: Vec::new(),
            facts: BridgePressingFacts {
                area: Some(BridgeReleaseArea::Country { code: "US".into() }),
                media: vec![BridgeMediaCount { medium: BridgeMedium::Cd, count: 1 }],
                status: Some(BridgeReleaseStatus::Official),
                packaging: None,
                discogs_details: Vec::new(),
            },
            media_is_empty: false,
            discogs_details_are_empty: true,
        },
    };
    let offers = BridgePressingOffers { media: Vec::new(), discogs_details: Vec::new() };
    let mut snapshot = FakeReleaseEditSnapshot::new(values, offers);
    snapshot.changed = true;
    let audio =
        BridgeSourceAudioDescriptor { layout: BridgeSourceAudioLayout::File, format: cd_flac() };
    snapshot.head = Some(BridgeReleaseEditHead {
        cover: Some(main_window::cover(ALBUM.title)),
        source_audio: Some(BridgeSourceAudioSummary::Uniform { descriptor: audio }),
        records: Some(vec![BridgeReleaseRecord {
            catalog: BridgeCatalog::MusicBrainz,
            url: "https://example.com/release".parse().expect("a valid address"),
        }]),
        discogs_page: None,
    });
    let artist = credit(ALBUM.artist, BridgePersonStanding::Library { image: None });
    snapshot.album_artists =
        Some(BridgeArtistField { standing: BridgePeopleStanding::Library, credits: vec![artist] });
    snapshot.images = Some(vec![BridgeReleaseImage {
        file_id: COVER_FILE.into(),
        name: COVER_FILE.into(),
        source: BridgeGallerySource::ReleaseFile { file_id: COVER_FILE.into() },
        key: BridgeCoverKey::File { file_id: COVER_FILE.into() },
    }]);
    let artist_line = main_window::credit(ALBUM.artist);
    snapshot.filed_album = Some(BridgeDraftAlbum::Named {
        album_id: ALBUM.id.into(),
        line: BridgeAlbumLine::TitleAndPeople { title: ALBUM.title.into(), artist_line },
    });
    snapshot
}

/// The label of a release that has one.
fn only_label() -> BridgeLabelRow {
    label("Harbor Records", "HR-0412", BridgeListPlace { labelled: true, adds_row: true })
}

fn label(name: &str, catalog_number: &str, place: BridgeListPlace) -> BridgeLabelRow {
    BridgeLabelRow {
        label: BridgeRawLabelEdit {
            id: format!("label-{name}"),
            name: name.into(),
            catalog_number: catalog_number.into(),
        },
        place,
        removal_name: name.into(),
    }
}

pub(crate) fn credit(name: &str, standing: BridgePersonStanding) -> BridgeStandingCredit {
    let artist = people_picker::person(name, name);
    let artist = BridgePersonAssignment::Picked { artist, credit_name: None };
    BridgeStandingCredit { credited: BridgeCredited { artist, join: None }, standing }
}

pub(crate) fn clock(seconds: u64) -> BridgeDurationClock {
    BridgeDurationClock::of_length(seconds * 1000)
}

fn track_row(
    title: &str,
    number: u32,
    seconds: u64,
    source: BridgeTrackSource,
) -> BridgeTrackTableRow {
    let target = BridgePreviewTarget {
        path: title.as_bytes().to_vec(),
        name: title.into(),
        start_sample: 0,
        end_sample: None,
    };
    BridgeTrackTableRow {
        track: BridgeRawTrackEdit {
            id: format!("track-{number}"),
            title: title.into(),
            file: None,
        },
        source,
        audition: BridgeTrackAudition::Preview {
            audition: BridgeFileAudition { target, previewing: false },
        },
        position: number.to_string(),
        length: clock(seconds),
        listed_length: None,
        artist: BridgeTrackArtistDisplay::AlbumArtist,
        artist_editable: true,
    }
}

fn file(name: &str, size: u64, role: BridgeMappingRole) -> BridgeMappingFileRow {
    BridgeMappingFileRow::File {
        file: BridgeMappingFile {
            file_id: name.into(),
            name: name.into(),
            size,
            audition: None,
            role,
        },
    }
}

/// A sheet on disc `disc` whose one FILE line plays `audio`, or none.
pub fn sheet(disc: u32, name: &str, audio: Option<&str>) -> BridgeSheetGroup {
    sheet_of_discs(disc, disc..=disc, name, "disc.wav", audio)
}

/// [`sheet`] on a release whose discs `discs` the person can give it, with a FILE line that
/// names `file_reference`.
pub(crate) fn sheet_of_discs(
    disc: u32,
    discs: RangeInclusive<u32>,
    name: &str,
    file_reference: &str,
    audio: Option<&str>,
) -> BridgeSheetGroup {
    let line = BridgeSheetLine {
        file_reference: file_reference.into(),
        bound: audio
            .map(|audio| BridgeMappingContainer { file_id: audio.into(), name: audio.into() }),
        choices: BridgeSheetLineChoices::Listed { options: Vec::new() },
    };
    let (bound, bound_audio, unbound_references) = match line.bound.clone() {
        Some(container) => (
            BridgeSheetBound::Describes { container },
            BridgeSheetLines::One { line },
            BridgeSheetLines::None,
        ),
        None => (
            BridgeSheetBound::Unresolved { requested: vec![line.file_reference.clone()] },
            BridgeSheetLines::None,
            BridgeSheetLines::One { line },
        ),
    };
    let choice = |disc| BridgeSheetSideChoice {
        side: BridgeMediumSide { medium: disc, side: 1 },
        heading: BridgeTrackSide::Disc { disc },
    };
    BridgeSheetGroup {
        sheet_id: name.into(),
        name: name.into(),
        bound,
        bound_audio,
        unbound_references,
        assigned: Some(choice(disc)),
        side_choices: discs.map(choice).collect(),
    }
}
