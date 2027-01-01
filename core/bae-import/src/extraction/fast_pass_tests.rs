use super::*;
use crate::document_reading::{Document, LogReading, ReportReading};
use crate::left_out::Unread;
use crate::test_fixtures::flac_dir;
use bae_identify::signals::TextOrigin;
use bae_util::test_files::read_fixture;
use bae_util::test_files::TestFolder;
use std::path::{Path, PathBuf};

/// The tags of `categorized`'s audio files, without their pictures, which the
/// fast pass does not read.
fn songs(categorized: &CategorizedFiles) -> Vec<FileTagFact> {
    categorized
        .audio()
        .map(|file| {
            let (observation, read) = crate::file_tag_snapshot::read_observed(
                file,
                &crate::file_tag_reader::LoftyFileTagReader,
                bae_util::test_files::place(),
            )
            .expect("the fixture tags read");
            let tags = crate::file_tag_snapshot::TagReading::of(read.map(|read| read.tags));
            FileTagFact { observation, tags, pictures: Vec::new() }
        })
        .collect()
}

/// The fast pass over `categorized`, which reports to nobody.
fn gather(
    folders: &[PathBuf],
    categorized: &crate::folder_scanner::CategorizedFiles,
) -> Result<FastPass, crate::ImportError> {
    gather_non_ocr_sources(
        folders,
        categorized,
        &songs(categorized),
        &crate::left_out::unreported_inputs(),
    )
}

#[test]
fn enumerate_filename_inputs_skips_all_audio_and_cue() {
    use crate::folder_scanner::{CandidateFile, FileRole, ScannedFile};

    let cue = ScannedFile::new(PathBuf::from("/rel/Album.cue"), "Album.cue".to_string(), 100, 1);
    let flac =
        ScannedFile::new(PathBuf::from("/rel/Album.flac"), "Album.flac".to_string(), 5_000_000, 1)
            .with_test_flac_audio();
    let cover = ScannedFile::new(
        PathBuf::from("/rel/Artist Name - Album.png"),
        "Artist Name - Album.png".to_string(),
        10_000,
        1,
    );
    let categorized = CategorizedFiles {
        files: vec![
            CandidateFile {
                file: cue.clone(),
                role: FileRole::TrackSheet {
                    sheet: crate::cue_sheet::CueSheet {
                        title: None,
                        performer: None,
                        catalog: None,
                        date: None,
                        ripper: None,
                        tracks: Vec::new(),
                    },
                    binding: crate::folder_scanner::SheetBinding::Resolved {
                        files: vec![crate::folder_scanner::SheetAudioFile {
                            file_reference: "Album.wav".to_string(),
                            file_id: "Album.flac".to_string(),
                        }],
                    },
                    place: crate::folder_scanner::SheetPlace::On(
                        bae_types::mediums::MediumSide::first_of(1),
                    ),
                },
            },
            CandidateFile { file: flac.clone(), role: FileRole::Audio },
            CandidateFile { file: cover.clone(), role: FileRole::Artwork },
        ],
        parts: Vec::new(),
    };

    let inputs: Vec<PathBuf> = enumerate_filename_inputs(&categorized);
    assert!(
        !inputs.iter().any(|p| p == &cue.version.path),
        "CUE names come from the parsed sheet, not the filename pool; got {inputs:?}",
    );
    assert!(
        !inputs.iter().any(|p| p == &flac.version.path),
        "audio filename stems are almost always track titles — wrong pool \
         for Artist / Album autocomplete; got {inputs:?}",
    );
    assert!(
        inputs.iter().any(|p| p == &cover.version.path),
        "artwork filenames still contribute — `Artist Name - Album.png` \
         and similar carry real signal; got {inputs:?}",
    );
}

/// One categorize yields both the disc ID (from the LOG) and the real track
/// count — the pair the folder fast pass reads.
#[test]
fn test_categorized_yields_discid_and_track_count() {
    use bae_util::test_files::TestFolder;

    let tmp = TestFolder::new();
    let dir = tmp.path();

    let fixture_log = bae_import_base::test_fixtures::fixtures_dir().join("logs/test_album.log");
    tmp.copy_fixture(fixture_log, dir.join("test_album.log"));

    let fixture_dir = bae_import_base::test_fixtures::flac_dir();
    tmp.copy_fixture(fixture_dir.join("01 Test Track 1.flac"), dir.join("01 Test Track 1.flac"));
    tmp.copy_fixture(fixture_dir.join("02 Test Track 2.flac"), dir.join("02 Test Track 2.flac"));

    let categorized = crate::folder_scanner::collect_release_candidate_files_with_scope(
        dir,
        crate::ReleaseFileScope::Recursive,
        &crate::folder_scanner::StoredCandidateEdits::none(),
    )
    .unwrap();
    let disc_id =
        crate::rip_reading::read_rip_artifacts(&categorized, &crate::left_out::unreported_inputs())
            .disc_id
            .computed();
    let track_count = categorized.track_count();

    assert_eq!(disc_id.len(), 1, "LOG fixture should produce a Disc ID");
    assert_eq!(track_count, 2, "track_count must equal the number of audio files, not 0");
}

#[test]
fn non_utf8_cue_is_decoded_not_dropped() {
    // A Windows-1252 CUE's curly apostrophe (0x92) is decoded, not the sheet dropped.
    let tmp = TestFolder::new();
    let folder = tmp.path().join("Some Folder");
    tmp.create_folder(&folder);
    tmp.write(folder.join("audio.flac"), fixture_flac());

    let mut cue: Vec<u8> = Vec::new();
    cue.extend_from_slice(b"PERFORMER \"Artist Alpha\"\n");
    cue.extend_from_slice(b"TITLE \"Album Title A\"\n");
    cue.extend_from_slice(b"FILE \"audio.flac\" WAVE\n");
    cue.extend_from_slice(b"  TRACK 01 AUDIO\n");
    cue.extend_from_slice(b"    TITLE \"I Ain");
    cue.push(0x92); // Windows-1252 right single quotation mark
    cue.extend_from_slice(b"t Got No Heart\"\n");
    cue.extend_from_slice(b"    INDEX 01 00:00:00\n");
    tmp.write(folder.join("Album.cue"), &cue);

    let files = crate::folder_scanner::collect_release_candidate_files_with_scope(
        &folder,
        crate::ReleaseFileScope::Recursive,
        &crate::folder_scanner::StoredCandidateEdits::none(),
    )
    .expect("candidate scan");
    let pass = gather(&[folder], &files).expect("scanned fixture audio has complete timing");
    let texts: Vec<&str> = pass.lines.iter().map(|l| l.text.as_str()).collect();

    assert!(texts.contains(&"Artist Alpha"), "non-UTF-8 CUE dropped entirely; got {texts:?}",);
    assert!(
        texts.iter().any(|t| t.starts_with("I Ain") && t.ends_with("t Got No Heart")),
        "non-ASCII track title not recovered; got {texts:?}",
    );
}

/// A folder whose name isn't UTF-8 still gives its name, as it is shown, and
/// the catalog number in its brackets. Only the folder's name is read from
/// its path; its files are read from the scan.
#[cfg(unix)]
#[test]
fn a_folder_whose_name_is_not_utf8_gives_its_name_and_bracketed_catalog() {
    use std::os::unix::ffi::OsStrExt;

    let tmp = TestFolder::new();
    let scanned = tmp.path().join("Some Folder");
    tmp.create_folder(&scanned);
    tmp.write(scanned.join("audio.flac"), fixture_flac());
    let files = crate::folder_scanner::collect_release_candidate_files_with_scope(
        &scanned,
        crate::ReleaseFileScope::Recursive,
        &crate::folder_scanner::StoredCandidateEdits::none(),
    )
    .expect("candidate scan");
    let folder = tmp.path().join(std::ffi::OsStr::from_bytes(b"Caf\xE9 [LABELA071]"));

    let pass = gather(&[folder], &files).expect("scanned fixture audio has complete timing");

    let texts: Vec<&str> = pass.lines.iter().map(|l| l.text.as_str()).collect();
    assert!(texts.contains(&r"Caf\xE9 [LABELA071]"), "the folder's name is dropped: {texts:?}");
    assert_eq!(pass.bracket_catalogs, ["LABELA071"]);
}

/// A FLAC carrying these Vorbis comments, written to `path` in `folder`.
fn tagged_flac(folder: &TestFolder, path: &Path, comments: &[(&str, &str)]) {
    folder.write(path, fixture_flac());
    let mut tag = lofty::ogg::tag::VorbisComments::default();
    for (key, value) in comments {
        tag.push((*key).to_string(), (*value).to_string());
    }
    crate::test_fixtures::save_tag(folder, path, &tag);
}

#[test]
fn the_audio_s_tags_feed_the_text_and_carry_their_isrcs() {
    let tmp = TestFolder::new();
    let folder = tmp.path().join("Some Folder");
    tmp.create_folder(&folder);
    for (name, isrc) in [("01.flac", "it-000-00-00001"), ("02.flac", "IT0000000002")] {
        tagged_flac(
            &tmp,
            &folder.join(name),
            &[
                ("ALBUM", "Album Title"),
                ("ARTIST", "Artist Name"),
                ("LABEL", "Imprint Name"),
                ("ISRC", isrc),
            ],
        );
    }
    let files = crate::folder_scanner::collect_release_candidate_files_with_scope(
        &folder,
        crate::ReleaseFileScope::Recursive,
        &crate::folder_scanner::StoredCandidateEdits::none(),
    )
    .expect("candidate scan");
    let pass = gather(&[folder], &files).expect("the fixture audio times");

    let tagged: Vec<&str> = pass
        .lines
        .iter()
        .filter(|line| line.source.text_origin() == TextOrigin::FileTag)
        .map(|line| line.text.as_str())
        .collect();
    assert_eq!(tagged, vec!["Album Title", "Artist Name", "Imprint Name"]);
    assert_eq!(pass.isrcs, vec!["IT0000000001", "IT0000000002"]);
}

/// Read a folder of two FLACs carrying these comments, with `extra` files
/// beside them.
fn origin_of(comments: &[(&str, &str)], extra: &[(&str, &[u8])]) -> bae_catalogs::AudioOrigin {
    let tmp = TestFolder::new();
    let folder = tmp.path().join("Some Folder");
    tmp.create_folder(&folder);
    for name in ["01.flac", "02.flac"] {
        tagged_flac(&tmp, &folder.join(name), comments);
    }
    for (name, bytes) in extra {
        tmp.write(folder.join(name), bytes);
    }
    let files = crate::folder_scanner::collect_release_candidate_files_with_scope(
        &folder,
        crate::ReleaseFileScope::Recursive,
        &crate::folder_scanner::StoredCandidateEdits::none(),
    )
    .expect("candidate scan");
    gather(&[folder], &files).expect("the fixture audio times").origin
}

const DELIVERED: &[(&str, &str)] = &[
    ("ISRC", "IT0000000001"),
    ("LABEL", "Imprint Name"),
    ("COPYRIGHT", "(C) 1999 Imprint Name (P) 1999 Imprint Name"),
];

/// A label's delivery set on every track proves a download; a ℗ line counts
/// as a "(P)" one.
#[test]
fn a_label_s_delivery_set_on_every_track_proves_a_download() {
    use bae_catalogs::{AudioSource, DownloadProof};
    assert_eq!(
        origin_of(DELIVERED, &[]).source,
        Some(AudioSource::Download(DownloadProof::DeliverySet))
    );
    assert_eq!(
        origin_of(
            &[
                ("ISRC", "IT0000000001"),
                ("LABEL", "Imprint Name"),
                ("COPYRIGHT", "℗ 1999 Imprint Name"),
            ],
            &[]
        )
        .source,
        Some(AudioSource::Download(DownloadProof::DeliverySet))
    );
}

/// A delivery set is on every track: with one file's tags stating nothing, the
/// others' tags prove no download.
#[test]
fn a_file_whose_tags_do_not_parse_leaves_no_delivery_set_on_every_track() {
    let tmp = TestFolder::new();
    let folder = tmp.path().join("Album Title");
    tmp.create_folder(&folder);
    for name in ["01.flac", "02.flac"] {
        tagged_flac(&tmp, &folder.join(name), DELIVERED);
    }
    let files = crate::folder_scanner::collect_release_candidate_files_with_scope(
        &folder,
        crate::ReleaseFileScope::Recursive,
        &crate::folder_scanner::StoredCandidateEdits::none(),
    )
    .expect("candidate scan");
    let mut songs = songs(&files);
    songs[1].tags =
        crate::file_tag_snapshot::TagReading::Unparseable("its tags are cut short".to_string());

    let pass =
        gather_non_ocr_sources(&[folder], &files, &songs, &crate::left_out::unreported_inputs())
            .expect("the fixture audio times");

    assert_eq!(pass.origin.source, None);
}

/// Where a folder of delivered FLACs says its audio comes from, with a rip
/// document beside them that the scan left out, stored as `left_out`.
fn origin_beside(name: &str, left_out: Document) -> bae_catalogs::AudioOrigin {
    let tmp = TestFolder::new();
    let folder = tmp.path().join("Album Title");
    tmp.create_folder(&folder);
    for name in ["01.flac", "02.flac"] {
        tagged_flac(&tmp, &folder.join(name), DELIVERED);
    }
    tmp.write(folder.join(name), "not read");
    let mut files = crate::folder_scanner::collect_release_candidate_files_with_scope(
        &folder,
        crate::ReleaseFileScope::Recursive,
        &crate::folder_scanner::StoredCandidateEdits::none(),
    )
    .expect("candidate scan");
    let document = files
        .files
        .iter_mut()
        .find(|entry| entry.file.relative_path == name)
        .expect("the folder lists the document");
    document.role = FileRole::Document(left_out);
    gather(&[folder], &files).expect("the fixture audio times").origin
}

const DELIVERY_SET: Option<bae_catalogs::AudioSource> =
    Some(bae_catalogs::AudioSource::Download(bae_catalogs::DownloadProof::DeliverySet));

/// A rip log that the scan left out says no disc was read, as in a folder
/// without it, so the tags' delivery set proves a download.
#[test]
fn a_rip_log_left_out_does_not_outweigh_the_tags() {
    let left_out = Document::RipLog(Some(LogReading::LeftOut(Unread::NoUse)));
    assert_eq!(origin_beside("rip.log", left_out).source, DELIVERY_SET);
}

/// [`a_rip_log_left_out_does_not_outweigh_the_tags`] for an AccurateRip
/// report.
#[test]
fn an_accuraterip_report_left_out_does_not_outweigh_the_tags() {
    let left_out = Document::AccurateRipReport(Some(ReportReading::LeftOut(Unread::Failed)));
    assert_eq!(origin_beside("report.accurip", left_out).source, DELIVERY_SET);
}

/// The set proves nothing with a part missing, nor beside a rip log or a
/// track sheet, which say a disc was read — a ripper puts the disc's ISRCs
/// in the tags too.
#[test]
fn a_delivery_set_with_a_part_missing_or_beside_a_rip_file_proves_nothing() {
    assert_eq!(origin_of(&DELIVERED[..2], &[]).source, None);
    assert_eq!(
        origin_of(
            &[
                ("ISRC", "IT0000000001"),
                ("LABEL", "Imprint Name"),
                ("COPYRIGHT", "(C) 1999 Imprint Name"),
            ],
            &[]
        )
        .source,
        None
    );
    assert_eq!(origin_of(DELIVERED, &[("rip.log", b"not a log")]).source, None);
    assert_eq!(origin_of(DELIVERED, &[("Album.cue", b"FILE \"01.flac\" WAVE\n")]).source, None);
}

/// A store's own marker proves a download, and names the track it is on.
#[test]
fn a_store_s_marker_proves_a_download() {
    use bae_catalogs::{AudioSource, DownloadProof, StoreMarker};
    assert_eq!(
        origin_of(&[("COMMENT", "Visit https://artistname.bandcamp.com")], &[]).source,
        Some(AudioSource::Download(DownloadProof::Store {
            marker: StoreMarker::Bandcamp,
            file: "01.flac".to_string(),
        }))
    );
}

/// A ripper's log and a store's marker in one folder: the log was made by
/// reading a disc, and a tag can be copied, so the rip is what it proves.
#[test]
fn a_rip_log_outweighs_a_store_s_marker() {
    let log = bae_util::test_files::read_fixture(
        bae_import_base::test_fixtures::fixtures_dir().join("logs/test_album.log"),
    );
    assert!(matches!(
        origin_of(&[("COMMENT", "Visit https://artistname.bandcamp.com")], &[("Album.log", &log)])
            .source,
        Some(bae_catalogs::AudioSource::CdRip { proof: bae_catalogs::CdProof::RipLog, .. })
    ));
}

/// A log with no table of contents states no disc, and its AccurateRip line
/// still proves the rip.
#[test]
fn a_rip_log_with_no_table_of_contents_proves_a_rip_by_its_accuraterip_line() {
    let log = b"[AccurateRip ID: 00000001-00000002-00000003] found.\n";
    assert!(matches!(
        origin_of(&[], &[("Album.log", log)]).source,
        Some(bae_catalogs::AudioSource::CdRip {
            proof: bae_catalogs::CdProof::AccurateRipReport,
            ..
        })
    ));
}

/// Each track is titled by its file's title tag, or failing that by its file
/// name without the track number.
#[test]
fn each_track_is_titled_by_its_tag_or_its_file_name() {
    let tmp = TestFolder::new();
    let folder = tmp.path().join("Some Folder");
    tmp.create_folder(&folder);
    tagged_flac(&tmp, &folder.join("01 - First File.flac"), &[("TITLE", "Song One")]);
    tagged_flac(&tmp, &folder.join("02 - Song Two.flac"), &[]);
    let files = crate::folder_scanner::collect_release_candidate_files_with_scope(
        &folder,
        crate::ReleaseFileScope::Recursive,
        &crate::folder_scanner::StoredCandidateEdits::none(),
    )
    .expect("candidate scan");
    let pass = gather(&[folder], &files).expect("the fixture audio times");

    assert_eq!(pass.track_titles, vec!["Song One", "Song Two"]);
}

/// Files nothing numbers are laid out in an order nothing states, so their
/// titles are not given in it; nor are files whose numbers repeat. Files the
/// tags number against their names' order are laid out by the tags, and give
/// their titles in that order.
#[test]
fn unnumbered_files_give_no_titles() {
    let titles_of = |files: &[(&str, &[(&str, &str)])]| {
        let tmp = TestFolder::new();
        let folder = tmp.path().join("Some Folder");
        tmp.create_folder(&folder);
        for (name, comments) in files {
            tagged_flac(&tmp, &folder.join(name), comments);
        }
        let files = crate::folder_scanner::collect_release_candidate_files_with_scope(
            &folder,
            crate::ReleaseFileScope::Recursive,
            &crate::folder_scanner::StoredCandidateEdits::none(),
        )
        .expect("candidate scan");
        gather(&[folder], &files).expect("the fixture audio times").track_titles
    };
    assert!(titles_of(&[("Song A.flac", &[]), ("Song B.flac", &[])]).is_empty());
    assert!(titles_of(&[
        ("a.flac", &[("TITLE", "Song One"), ("TRACKNUMBER", "1")]),
        ("b.flac", &[("TITLE", "Song Two"), ("TRACKNUMBER", "1")]),
    ])
    .is_empty());
    assert_eq!(
        titles_of(&[
            ("a.flac", &[("TITLE", "Song Two"), ("TRACKNUMBER", "2")]),
            ("b.flac", &[("TITLE", "Song One"), ("TRACKNUMBER", "1")]),
        ]),
        vec!["Song One", "Song Two"]
    );
    assert_eq!(
        titles_of(&[
            ("a.flac", &[("TITLE", "Song One"), ("TRACKNUMBER", "1")]),
            ("b.flac", &[("TITLE", "Song Two"), ("TRACKNUMBER", "2")]),
        ]),
        vec!["Song One", "Song Two"]
    );
}

/// The first FLAC test track's bytes.
fn fixture_flac() -> Vec<u8> {
    read_fixture(flac_dir().join("01 Test Track 1.flac"))
}
