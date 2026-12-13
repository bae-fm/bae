//! Reading a rip's embedded tags into release values: the tags each format
//! carries, track numbers and discs, CUE sheets, and the fallbacks for what
//! the tags leave out.

use super::*;
use crate::cue_sheet::tests::{cue_sheet, titled_cue_track};
use crate::cue_sheet::CueSheet;
use crate::file_tag_snapshot::FileTagSnapshot;
use bae_util::test_files::{read_fixture, TestFolder};
use lofty::prelude::*;
use lofty::tag::items::Timestamp;
use lofty::tag::{Tag, TagType};

#[test]
fn cue_and_loose_audio_both_keep_their_metadata_in_playback_order() {
    use crate::file_tag_snapshot::{FileObservation, FileTagFact};
    use crate::folder_scanner::{
        CandidateFile, CategorizedFiles, FileRole, ScannedFile, SheetAudioFile, SheetBinding,
        SheetPlace,
    };
    let audio = |name: &str| CandidateFile {
        file: ScannedFile::new(PathBuf::from("/source").join(name), name.into(), 123, 1)
            .with_test_flac_audio(),
        role: FileRole::Audio,
    };
    let files = CategorizedFiles {
        files: vec![
            audio("a.flac"),
            audio("image.flac"),
            audio("z.flac"),
            CandidateFile {
                file: ScannedFile::new(
                    PathBuf::from("/source/album.cue"),
                    "album.cue".into(),
                    123,
                    1,
                ),
                role: FileRole::TrackSheet {
                    sheet: cue_sheet(
                        "Album",
                        vec![titled_cue_track(1, "Cue One"), titled_cue_track(2, "Cue Two")],
                    ),
                    binding: SheetBinding::Resolved {
                        files: vec![SheetAudioFile {
                            file_reference: "image.flac".into(),
                            file_id: "image.flac".into(),
                        }],
                    },
                    place: SheetPlace::On(bae_types::mediums::MediumSide::first_of(2)),
                },
            },
        ],
        parts: Vec::new(),
    };
    let snapshot = FileTagSnapshot {
        scan_generation: 1,
        file_edit_revision: 0,
        pictures: Vec::new(),
        files: files
            .audio()
            .map(|file| FileTagFact {
                pictures: Vec::new(),
                observation: FileObservation {
                    relative_path: file.relative_path.clone(),
                    size: file.version.size,
                    modified_at_ns: file.version.modified_at_ns,
                },
                tags: crate::file_tag_snapshot::TagReading::Stated(
                    crate::file_tag_snapshot::FileTags {
                        title: Some(format!("Tags {}", file.relative_path)),
                        track_artists: vec!["Track Artist".into()],
                        album_title: Some("Tagged Album".into()),
                        album_artists: vec!["Album Artist".into()],
                        compilation: false,
                        years: Vec::new(),
                        numbers: crate::track_numbers::TrackNumbers { disc: None, track: None },
                    },
                ),
            })
            .collect(),
    };
    let parsed = file_metadata_values(&files, &snapshot.files, Some("Folder")).unwrap();
    assert_eq!(
        parsed.tracks.iter().map(|track| track.title.as_str()).collect::<Vec<_>>(),
        ["Tags a.flac", "Cue One", "Cue Two", "Tags z.flac"]
    );
    assert_eq!(files.track_count(), 4);
}

/// Run the mapper with deterministic fakes. Exercises the real
/// `read_file_tags`.
fn map_tags(folder: &TestFolder, audio_files: &[PathBuf]) -> Result<ReleaseValues, ImportError> {
    map_tags_with_folder(folder, audio_files, None)
}

fn map_tags_with_folder(
    folder: &TestFolder,
    audio_files: &[PathBuf],
    folder_name: Option<&str>,
) -> Result<ReleaseValues, ImportError> {
    read_file_tags(folder, audio_files, folder_name)
}

/// Each track's number in the draft the reading makes: the number the tags
/// state, else the track's place on its disc.
fn draft_numbers(values: ReleaseValues) -> Vec<u32> {
    crate::reading_draft::committed_rows(values)
        .tracks
        .iter()
        .map(|track| track.track_number.get())
        .collect()
}

pub(super) fn fixtures_dir() -> PathBuf {
    bae_util::test_files::crate_folder().join("tests").join("fixtures")
}

#[test]
fn stored_file_tag_facts_project_without_opening_the_source_file() {
    use crate::folder_scanner::{CandidateFile, CategorizedFiles, FileRole, ScannedFile};

    let path = PathBuf::from("/source-does-not-exist/01.flac");
    let files = CategorizedFiles {
        files: vec![CandidateFile {
            file: ScannedFile::new(path, "01.flac".to_string(), 123, 1).with_test_flac_audio(),
            role: FileRole::Audio,
        }],
        parts: Vec::new(),
    };
    let snapshot = crate::file_tag_snapshot::FileTagSnapshot {
        scan_generation: 7,
        file_edit_revision: 3,
        files: vec![crate::file_tag_snapshot::FileTagFact {
            pictures: Vec::new(),
            observation: crate::file_tag_snapshot::FileObservation {
                relative_path: "01.flac".to_string(),
                size: 123,
                modified_at_ns: 456,
            },
            tags: crate::file_tag_snapshot::TagReading::Stated(
                crate::file_tag_snapshot::FileTags {
                    title: Some("Track Alpha".to_string()),
                    track_artists: vec!["Artist Alpha".to_string()],
                    album_title: Some("Album Alpha".to_string()),
                    album_artists: vec!["Artist Alpha".to_string()],
                    compilation: false,
                    years: vec![2001],
                    numbers: crate::track_numbers::TrackNumbers { disc: None, track: Some(1) },
                },
            ),
        }],
        pictures: Vec::new(),
    };

    let parsed = file_metadata_values(&files, &snapshot.files, Some("Folder Alpha")).unwrap();

    assert_eq!(parsed.album_title, "Album Alpha");
    assert_eq!(parsed.tracks[0].title, "Track Alpha");
    assert!(parsed.pressing.facts.media.is_empty());
}

/// A folder holding one disc image per sheet, each sheet bound to its image
/// and assigned its disc in order, read through the file-metadata mapper with
/// tags that name nothing.
pub(super) fn map_cue_folder(sheets: Vec<CueSheet>, folder_name: Option<&str>) -> ReleaseValues {
    use crate::file_tag_snapshot::{FileObservation, FileTagFact};
    use crate::folder_scanner::{
        CandidateFile, CategorizedFiles, FileRole, ScannedFile, SheetAudioFile, SheetBinding,
        SheetPlace,
    };
    let mut entries = Vec::new();
    for (index, sheet) in sheets.into_iter().enumerate() {
        let image = format!("disc{}.flac", index + 1);
        let sheet_name = format!("disc{}.cue", index + 1);
        entries.push(CandidateFile {
            file: ScannedFile::new(PathBuf::from("/source").join(&image), image.clone(), 123, 1)
                .with_test_flac_audio(),
            role: FileRole::Audio,
        });
        entries.push(CandidateFile {
            file: ScannedFile::new(PathBuf::from("/source").join(&sheet_name), sheet_name, 123, 1),
            role: FileRole::TrackSheet {
                sheet,
                binding: SheetBinding::Resolved {
                    files: vec![SheetAudioFile {
                        file_reference: "image.flac".into(),
                        file_id: image,
                    }],
                },
                place: SheetPlace::On(bae_types::mediums::MediumSide::first_of(index as u32 + 1)),
            },
        });
    }
    let files = CategorizedFiles { files: entries, parts: Vec::new() };
    let snapshot = FileTagSnapshot {
        scan_generation: 1,
        file_edit_revision: 0,
        pictures: Vec::new(),
        files: files
            .audio()
            .map(|file| FileTagFact {
                pictures: Vec::new(),
                observation: FileObservation {
                    relative_path: file.relative_path.clone(),
                    size: file.version.size,
                    modified_at_ns: file.version.modified_at_ns,
                },
                tags: crate::file_tag_snapshot::TagReading::Stated(
                    crate::file_tag_snapshot::FileTags::untagged(),
                ),
            })
            .collect(),
    };
    file_metadata_values(&files, &snapshot.files, folder_name).unwrap()
}

#[test]
fn cue_sheet_seeds_one_track_per_cue_entry_not_per_image_file() {
    let mut sheet = cue_sheet(
        "Album Title",
        vec![
            titled_cue_track(1, "Track One"),
            titled_cue_track(2, "Track Two"),
            titled_cue_track(3, "Track Three"),
        ],
    );
    sheet.date = Some("1970".to_string());
    for track in &mut sheet.tracks {
        track.performer = Some("Artist Name".to_string());
    }
    let parsed = map_cue_folder(vec![sheet], Some("Folder Name"));

    // The single-file image is NOT collapsed to one track: one DbTrack per
    // CUE TRACK entry, in order, carrying the CUE's own titles.
    assert_eq!(
        parsed.tracks.iter().map(|t| t.title.as_str()).collect::<Vec<_>>(),
        ["Track One", "Track Two", "Track Three"]
    );
    assert_eq!(bae_catalogs::release_values::value_labels(&parsed), ["1.1.1", "1.1.2", "1.1.3"]);
    assert_eq!(parsed.album_title, "Album Title");
    assert_eq!(parsed.album_year, Some(1970));
    assert_eq!(parsed.album_credits[0].credit.name, "Artist Name");
}

/// Multi-disc CUE rip: one sheet per disc. Side is the disc the sheet is
/// assigned; track numbers restart per sheet.
#[test]
fn cue_multi_sheet_assigns_side_per_disc() {
    let disc1 =
        cue_sheet("Album Title", vec![titled_cue_track(1, "D1 T1"), titled_cue_track(2, "D1 T2")]);
    let disc2 =
        cue_sheet("Album Title", vec![titled_cue_track(1, "D2 T1"), titled_cue_track(2, "D2 T2")]);
    let parsed = map_cue_folder(vec![disc1, disc2], Some("Folder"));

    assert_eq!(
        bae_catalogs::release_values::value_labels(&parsed),
        ["1.1.1", "1.1.2", "2.1.1", "2.1.2"]
    );
}

/// Write the audio file `source` to `folder/{name}` and stamp it with the
/// given tag values. Returns the destination path.
fn copy_and_tag(
    source: &[u8],
    folder: &TestFolder,
    name: &str,
    tag_type: TagType,
    title: Option<&str>,
    artist: Option<&str>,
    album_title: Option<&str>,
    album_artist: Option<&str>,
    year: Option<u16>,
    track: Option<u32>,
    disk: Option<u32>,
) -> PathBuf {
    let dest = folder.write(name, source);

    let mut tagged = crate::test_fixtures::read_tagged(folder, &dest);
    let mut tag = Tag::new(tag_type);
    if let Some(t) = title {
        tag.set_title(t.to_string());
    }
    if let Some(a) = artist {
        tag.set_artist(a.to_string());
    }
    if let Some(at) = album_title {
        tag.set_album(at.to_string());
    }
    if let Some(aa) = album_artist {
        tag.insert_text(ItemKey::AlbumArtist, aa.to_string());
    }
    if let Some(y) = year {
        tag.set_date(Timestamp {
            year: y,
            month: None,
            day: None,
            hour: None,
            minute: None,
            second: None,
        });
    }
    if let Some(n) = track {
        tag.set_track(n);
    }
    if let Some(d) = disk {
        tag.set_disk(d);
    }
    tagged.insert_tag(tag);
    crate::test_fixtures::save_tagged(folder, &dest, &tagged);
    dest
}

/// FLAC + Vorbis comments: titles, artist, album, year, and track numbers
/// land on the tracks. The source codec is not release media. No identity rows.
#[test]
fn flac_with_vorbis_comments_basic() {
    let temp = TestFolder::new();
    let src = fixtures_dir().join("flac").join("01 Test Track 1.flac");
    let src2 = fixtures_dir().join("flac").join("02 Test Track 2.flac");

    let f1 = copy_and_tag(
        &read_fixture(&src),
        &temp,
        "01.flac",
        TagType::VorbisComments,
        Some("Track One"),
        Some("Artist Name"),
        Some("Album Title"),
        Some("Artist Name"),
        Some(1999),
        Some(1),
        None,
    );
    let f2 = copy_and_tag(
        &read_fixture(&src2),
        &temp,
        "02.flac",
        TagType::VorbisComments,
        Some("Track Two"),
        Some("Artist Name"),
        Some("Album Title"),
        Some("Artist Name"),
        Some(1999),
        Some(2),
        None,
    );

    let parsed = map_tags(&temp, &[f1, f2]).unwrap();

    assert_eq!(parsed.album_title, "Album Title");
    // One year is the album's; it names no pressing.
    assert_eq!(parsed.album_year, Some(1999));
    assert_eq!(parsed.pressing.typed.year, None);
    assert!(parsed.pressing.facts.media.is_empty());

    assert_eq!(parsed.tracks.len(), 2);
    assert_eq!(parsed.tracks[0].title, "Track One");
    assert_eq!(parsed.tracks[1].title, "Track Two");
    assert_eq!(bae_catalogs::release_values::value_labels(&parsed), ["1.1.1", "1.1.2"]);

    assert_eq!(
        parsed.album_credits.iter().map(|credit| credit.credit.name.as_str()).collect::<Vec<_>>(),
        ["Artist Name"],
        "single artist for whole album"
    );
    // A track ARTIST naming the album artist takes the album's credit.
    assert!(parsed.tracks.iter().all(|track| track.credits == TrackCredits::AlbumArtists));
}

/// Multi-disc rip: DISCNUMBER + TRACKNUMBER produce side groupings.
#[test]
fn flac_multi_disc_groups_by_discnumber() {
    let temp = TestFolder::new();
    let src = fixtures_dir().join("flac").join("01 Test Track 1.flac");

    let mut files = Vec::new();
    for (disc, track, name) in
        [(1u32, 1u32, "d1t1.flac"), (1, 2, "d1t2.flac"), (2, 1, "d2t1.flac"), (2, 2, "d2t2.flac")]
    {
        files.push(copy_and_tag(
            &read_fixture(&src),
            &temp,
            name,
            TagType::VorbisComments,
            Some(&format!("Track {}-{}", disc, track)),
            Some("Album Artist"),
            Some("Album Title"),
            Some("Album Artist"),
            None,
            Some(track),
            Some(disc),
        ));
    }

    let parsed = map_tags(&temp, &files).unwrap();

    assert_eq!(
        bae_catalogs::release_values::value_labels(&parsed),
        ["1.1.1", "1.1.2", "2.1.1", "2.1.2"]
    );
    assert!(parsed.mediums.iter().all(|medium| medium.carrier.is_none()), "tags state no carrier");
}

/// The largest number a tag can state is a track's number as stated.
#[test]
fn the_largest_tag_number_is_kept_as_stated() {
    let temp = TestFolder::new();
    let src = fixtures_dir().join("flac").join("01 Test Track 1.flac");

    let file = copy_and_tag(
        &read_fixture(&src),
        &temp,
        "wrapped-tag-numbers.flac",
        TagType::VorbisComments,
        Some("Track Title"),
        Some("Artist Name"),
        Some("Album Title"),
        Some("Artist Name"),
        None,
        Some(u32::MAX),
        Some(u32::MAX),
    );

    let parsed = map_tags(&temp, &[file]).unwrap();

    assert_eq!(draft_numbers(parsed), [u32::MAX]);
}

/// A track whose ARTIST names the album artist takes the album's credit; one
/// naming another artist is credited to it alone, and the album keeps only
/// its own artist.
#[test]
fn a_track_artist_unlike_the_album_s_is_the_track_s_own_credit() {
    let temp = TestFolder::new();
    let src = fixtures_dir().join("flac").join("01 Test Track 1.flac");
    let src2 = fixtures_dir().join("flac").join("02 Test Track 2.flac");

    let f1 = copy_and_tag(
        &read_fixture(&src),
        &temp,
        "01.flac",
        TagType::VorbisComments,
        Some("Track One"),
        Some("Album Artist"),
        Some("Album Title"),
        Some("Album Artist"),
        None,
        Some(1),
        None,
    );
    let f2 = copy_and_tag(
        &read_fixture(&src2),
        &temp,
        "02.flac",
        TagType::VorbisComments,
        Some("Track Two"),
        Some("Featured Artist"),
        Some("Album Title"),
        Some("Album Artist"),
        None,
        Some(2),
        None,
    );

    let parsed = map_tags(&temp, &[f1, f2]).unwrap();

    let track_artist = |index: usize| match &parsed.tracks[index].credits {
        TrackCredits::Own(credits) => {
            credits.iter().map(|credit| credit.credit.name.as_str()).collect::<Vec<_>>()
        }
        TrackCredits::AlbumArtists => Vec::new(),
    };
    assert_eq!(parsed.tracks[0].credits, TrackCredits::AlbumArtists);
    assert_eq!(track_artist(1), ["Featured Artist"]);
    assert_eq!(
        parsed.album_credits.iter().map(|credit| credit.credit.name.as_str()).collect::<Vec<_>>(),
        ["Album Artist"]
    );
}

/// Missing optional tags (no year, no DISCNUMBER) → year is None,
/// all tracks land on side 1, track numbers fall back to file order.
#[test]
fn missing_optional_tags_yields_none_and_defaults() {
    let temp = TestFolder::new();
    let src = fixtures_dir().join("flac").join("01 Test Track 1.flac");
    let src2 = fixtures_dir().join("flac").join("02 Test Track 2.flac");

    let f1 = copy_and_tag(
        &read_fixture(&src),
        &temp,
        "01.flac",
        TagType::VorbisComments,
        Some("Track One"),
        Some("Artist"),
        Some("Album"),
        None,
        None,
        None,
        None,
    );
    let f2 = copy_and_tag(
        &read_fixture(&src2),
        &temp,
        "02.flac",
        TagType::VorbisComments,
        Some("Track Two"),
        Some("Artist"),
        Some("Album"),
        None,
        None,
        None,
        None,
    );

    let parsed = map_tags(&temp, &[f1, f2]).unwrap();
    assert_eq!(parsed.album_year, None);
    assert_eq!(parsed.pressing.typed.year, None);
    assert_eq!(bae_catalogs::release_values::value_labels(&parsed), ["1.1.1", "1.1.2"]);
}

/// Supplied numbers remain unchanged; absent numbers use ordered position.
#[test]
fn partial_track_numbers_default_to_order() {
    let temp = TestFolder::new();
    let src = fixtures_dir().join("flac").join("01 Test Track 1.flac");
    let src2 = fixtures_dir().join("flac").join("02 Test Track 2.flac");

    // Duplicate displayed numbers do not determine track identity or order.
    let f1 = copy_and_tag(
        &read_fixture(&src),
        &temp,
        "a.flac",
        TagType::VorbisComments,
        Some("Track A"),
        Some("Artist"),
        Some("Album"),
        None,
        None,
        None,
        None,
    );
    let f2 = copy_and_tag(
        &read_fixture(&src2),
        &temp,
        "b.flac",
        TagType::VorbisComments,
        Some("Track B"),
        Some("Artist"),
        Some("Album"),
        None,
        None,
        Some(1),
        None,
    );

    let parsed = map_tags(&temp, &[f1, f2]).unwrap();
    assert_eq!(draft_numbers(parsed), [1, 1], "an untagged file uses its ordered position");
}

/// The album-title ladder (ALBUM tag → folder name → empty) and the
/// album-artist ladder (ALBUMARTIST → ARTIST → none), with blank and
/// whitespace-only tags dropping to `None` and taking the same ladder.
/// The file-metadata path never hard-fails on a missing album-level tag — the
/// editable form gates save on the non-empty fields.
#[test]
fn album_and_artist_fallback_ladder() {
    struct Row {
        name: &'static str,
        album: Option<&'static str>,
        artist: Option<&'static str>,
        album_artist: Option<&'static str>,
        folder: Option<&'static str>,
        expect_title: &'static str,
        expect_artist: &'static [&'static str],
    }
    let rows = [
        // Album title ladder.
        Row {
            name: "no-album-folder",
            album: None,
            artist: Some("Track Artist"),
            album_artist: None,
            folder: Some("Folder Name"),
            expect_title: "Folder Name",
            expect_artist: &["Track Artist"],
        },
        Row {
            name: "no-album-no-folder",
            album: None,
            artist: Some("Track Artist"),
            album_artist: None,
            folder: None,
            expect_title: "",
            expect_artist: &["Track Artist"],
        },
        Row {
            name: "empty-album-folder",
            album: Some(""),
            artist: Some("Track Artist"),
            album_artist: None,
            folder: Some("Folder Name"),
            expect_title: "Folder Name",
            expect_artist: &["Track Artist"],
        },
        Row {
            name: "ws-album-folder",
            album: Some("   "),
            artist: Some("Track Artist"),
            album_artist: None,
            folder: Some("Folder Name"),
            expect_title: "Folder Name",
            expect_artist: &["Track Artist"],
        },
        // Album-artist ladder: prefer ALBUMARTIST, fall back to ARTIST,
        // then empty; blank tags drop to None.
        Row {
            name: "albumartist-preferred",
            album: Some("Album Title"),
            artist: Some("Track Artist"),
            album_artist: Some("Album Artist"),
            folder: None,
            expect_title: "Album Title",
            expect_artist: &["Album Artist"],
        },
        Row {
            name: "artist-fallback",
            album: Some("Album Title"),
            artist: Some("Track Artist"),
            album_artist: None,
            folder: None,
            expect_title: "Album Title",
            expect_artist: &["Track Artist"],
        },
        Row {
            name: "no-artist-empty",
            album: Some("Album Title"),
            artist: None,
            album_artist: None,
            folder: None,
            expect_title: "Album Title",
            expect_artist: &[],
        },
        Row {
            name: "blank-artist-empty",
            album: Some("Album Title"),
            artist: Some(""),
            album_artist: Some(""),
            folder: None,
            expect_title: "Album Title",
            expect_artist: &[],
        },
    ];

    let temp = TestFolder::new();
    let src = fixtures_dir().join("flac").join("01 Test Track 1.flac");
    for row in rows {
        let f = copy_and_tag(
            &read_fixture(&src),
            &temp,
            &format!("{}.flac", row.name),
            TagType::VorbisComments,
            Some("Track Title"),
            row.artist,
            row.album,
            row.album_artist,
            None,
            None,
            None,
        );
        let parsed = map_tags_with_folder(&temp, &[f], row.folder).unwrap();
        assert_eq!(parsed.album_title, row.expect_title, "title for {}", row.name);
        assert_eq!(
            parsed
                .album_credits
                .iter()
                .map(|credit| credit.credit.name.as_str())
                .collect::<Vec<_>>(),
            row.expect_artist,
            "artist for {}",
            row.name
        );
        assert_eq!(parsed.tracks[0].title, "Track Title", "{}", row.name);
    }
}

/// A file stating no number takes its place on its own disc.
#[test]
fn absent_numbers_take_their_place_on_their_own_disc() {
    let temp = TestFolder::new();
    let src = fixtures_dir().join("flac/01 Test Track 1.flac");
    let files = (1..=2)
        .map(|disc| {
            copy_and_tag(
                &read_fixture(&src),
                &temp,
                &format!("disc{disc}.flac"),
                TagType::VorbisComments,
                Some("Track"),
                Some("Artist"),
                Some("Album"),
                None,
                None,
                None,
                Some(disc),
            )
        })
        .collect::<Vec<_>>();
    let parsed = map_tags(&temp, &files).unwrap();
    assert_eq!(draft_numbers(parsed), [1, 1], "each disc's first track is its number one");
}

#[test]
fn cue_numbers_are_preserved_instead_of_recreated() {
    let sheet =
        cue_sheet("Album", vec![titled_cue_track(4, "Fourth"), titled_cue_track(7, "Seventh")]);
    let parsed = map_cue_folder(vec![sheet], None);
    assert_eq!(bae_catalogs::release_values::value_labels(&parsed), ["1.1.4", "1.1.7"]);
}

/// All tracks completely untagged → folder-name title, no album artist,
/// filename-stem track titles. A fully-untagged rip is still importable
/// via the editable form.
#[test]
fn all_files_untagged_seeds_from_folder_and_filenames() {
    let temp = TestFolder::new();
    let src = fixtures_dir().join("flac").join("01 Test Track 1.flac");
    let dest = temp.copy_fixture(&src, "untitled-track.flac");
    // Don't write any tags — the source FLAC fixture only carries an
    // "encoder=Lavf..." comment which is not ALBUM/ARTIST/TITLE.

    let parsed = map_tags_with_folder(&temp, &[dest], Some("Mystery Rip")).unwrap();
    assert_eq!(parsed.album_title, "Mystery Rip");
    assert!(parsed.album_credits.is_empty());
    assert_eq!(parsed.tracks[0].title, "untitled-track");
}

/// Empty input → error.
#[test]
fn empty_input_returns_error() {
    let err = map_tags(&TestFolder::new(), &[]).unwrap_err();
    assert!(
        matches!(&err, ImportError::FileTags { detail } if detail.contains("at least one")),
        "got: {err}"
    );
}

/// Title falls back to the filename stem when the TITLE tag is
/// absent (some rips only have a partial set). Other tracks in the
/// same rip can still satisfy the presence check.
#[test]
fn missing_title_falls_back_to_filename_stem() {
    let temp = TestFolder::new();
    let src = fixtures_dir().join("flac").join("01 Test Track 1.flac");
    let src2 = fixtures_dir().join("flac").join("02 Test Track 2.flac");

    let f1 = copy_and_tag(
        &read_fixture(&src),
        &temp,
        "no-title.flac",
        TagType::VorbisComments,
        None,
        None,
        None,
        None,
        None,
        None,
        None,
    );
    let f2 = copy_and_tag(
        &read_fixture(&src2),
        &temp,
        "02.flac",
        TagType::VorbisComments,
        Some("Has Title"),
        Some("Artist"),
        Some("Album"),
        None,
        None,
        None,
        None,
    );

    let parsed = map_tags(&temp, &[f1, f2]).unwrap();
    assert_eq!(parsed.tracks[0].title, "no-title");
    assert_eq!(parsed.tracks[1].title, "Has Title");
}

/// MP3 with ID3v2 tags: same projection rules apply, format
/// derives to "MP3". Uses the production MP3 encoder to mint a
/// short silence file at test time — no checked-in MP3 fixture
/// needed.
#[test]
fn mp3_with_id3v2_tags() {
    bae_audio::init();
    // 0.5s of stereo 44.1kHz silence is enough for FFmpeg to emit a
    // valid MP3 the tag writer can attach to.
    let samples = vec![0i32; 44_100 / 2 * 2];
    let mp3_bytes = bae_audio::encode_i32(
        bae_audio::EncodeFormat::Mp3 { bitrate_kbps: 320 },
        &samples,
        44_100,
        2,
    )
    .expect("encode mp3");

    let temp = TestFolder::new();
    let f1 = copy_and_tag(
        &mp3_bytes,
        &temp,
        "tagged.mp3",
        TagType::Id3v2,
        Some("MP3 Track"),
        Some("MP3 Artist"),
        Some("MP3 Album"),
        Some("MP3 Artist"),
        Some(2010),
        Some(1),
        None,
    );

    let parsed = map_tags(&temp, &[f1]).unwrap();
    assert_eq!(parsed.album_title, "MP3 Album");
    assert_eq!(parsed.album_year, Some(2010));
    assert!(parsed.pressing.facts.media.is_empty());
    assert_eq!(parsed.tracks.len(), 1);
    assert_eq!(parsed.tracks[0].title, "MP3 Track");
    assert_eq!(parsed.album_credits[0].credit.name, "MP3 Artist");
}

/// M4A with MP4 ilst tags leaves release media blank.
#[test]
fn m4a_with_mp4_ilst_tags() {
    let temp = TestFolder::new();
    let src = bae_util::test_files::crate_folder()
        .join("test-fixtures")
        .join("alac")
        .join("silence-alac.m4a");

    let f1 = copy_and_tag(
        &read_fixture(&src),
        &temp,
        "01.m4a",
        TagType::Mp4Ilst,
        Some("Track One"),
        Some("Artist Name"),
        Some("Album Title"),
        Some("Artist Name"),
        Some(2020),
        Some(1),
        None,
    );

    let parsed = map_tags(&temp, &[f1]).unwrap();

    assert_eq!(parsed.album_title, "Album Title");
    assert_eq!(parsed.album_year, Some(2020));
    assert!(parsed.pressing.facts.media.is_empty());
    assert_eq!(parsed.tracks.len(), 1);
    assert_eq!(parsed.tracks[0].title, "Track One");
}

#[test]
fn aac_m4a_with_mp4_ilst_tags_leaves_release_media_blank() {
    let temp = TestFolder::new();
    let src = bae_util::test_files::crate_folder()
        .join("test-fixtures")
        .join("alac")
        .join("silence-aac.m4a");

    let f1 = copy_and_tag(
        &read_fixture(&src),
        &temp,
        "01.m4a",
        TagType::Mp4Ilst,
        Some("Track One"),
        Some("Artist Name"),
        Some("Album Title"),
        Some("Artist Name"),
        Some(2020),
        Some(1),
        None,
    );

    let parsed = map_tags(&temp, &[f1]).unwrap();

    assert!(parsed.pressing.facts.media.is_empty());
}

#[test]
fn file_tag_import_leaves_media_blank_for_every_source_codec() {
    let fixture_dir = bae_audio::test_fixtures::audio_format_dir();
    for name in [
        "placeholder-pcm.wav",
        "placeholder-pcm.aiff",
        "placeholder-opus.opus",
        "placeholder-vorbis.ogg",
        "placeholder-wavpack.wv",
    ] {
        let temp = TestFolder::new();
        let file = temp.copy_fixture(fixture_dir.join(name), name);
        let parsed = map_tags_with_folder(&temp, &[file], Some("Album Title"))
            .unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(parsed.pressing.facts.media.is_empty(), "{name}");
    }
}

/// lofty parses no DSF tags, so a DSF file's tags state nothing: its name
/// titles its track and the folder's names the album.
#[test]
fn a_dsf_files_tags_state_nothing() {
    let temp = TestFolder::new();
    let path = temp.copy_fixture(
        bae_audio::test_fixtures::audio_format_dir().join("placeholder-dsd.dsf"),
        "placeholder-dsd.dsf",
    );
    let parsed = map_tags_with_folder(&temp, &[path], Some("Album Title")).unwrap();
    assert_eq!(parsed.album_title, "Album Title");
    assert_eq!(
        parsed.tracks.iter().map(|track| track.title.as_str()).collect::<Vec<_>>(),
        ["placeholder-dsd"]
    );
}
