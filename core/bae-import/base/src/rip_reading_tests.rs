//! What a candidate's rip artifacts prove about its medium, and whether its
//! track sheet is hashed into a disc ID because of it.

use super::*;
use crate::cue_sheet::{CdRipper, CueIndex, CueTrack, CueTrackMode};
use crate::document_reading::Document;
use crate::left_out::{report_fields, reporting_inputs};
use crate::tests::fixture;
use bae_util::test_files::TestFolder;

/// What a scan reads of each document at its path, leaving out through
/// `inputs` what does not read.
fn on_disk<'a>(
    lease: &'a coven::FileLease,
    inputs: &'a FolderInputs,
) -> impl Fn(&RipDocument<'_>) -> RipFileReading + 'a {
    |document| {
        let kind = match document.source {
            RipSource::Log(_) => DocumentKind::RipLog,
            RipSource::Report(_) => DocumentKind::AccurateRipReport,
        };
        let place = lease.place_blocking();
        match crate::document_reading::read(kind, document.path, place, inputs) {
            Document::RipLog(Some(reading)) => RipFileReading::Log(reading),
            Document::AccurateRipReport(Some(reading)) => RipFileReading::Report(reading),
            other => panic!("a rip document reads as {other:?}"),
        }
    }
}

/// `artifacts` read from the files at its documents' paths, leaving out
/// through `inputs` what does not read.
fn read_leaving_out(artifacts: RipArtifacts<'_>, inputs: &FolderInputs) -> RipReading {
    let lease = bae_util::test_files::lease();
    let reading_of = on_disk(&lease, inputs);
    read(artifacts, &reading_of, inputs)
}

/// `artifacts` read, every input readable.
fn read_ok(artifacts: RipArtifacts<'_>) -> RipReading {
    let (inputs, bugs) = reporting_inputs();
    let reading = read_leaving_out(artifacts, &inputs);
    assert_eq!(bugs.reports(), Vec::new());
    reading
}

fn track(number: u32, start_cue_frames: u64) -> CueTrack {
    CueTrack {
        number,
        mode: CueTrackMode::Audio,
        title: Some(format!("Track {number:02}")),
        performer: None,
        indexes: vec![CueIndex {
            number: 1,
            frames: start_cue_frames,
            file_reference: "Album.flac".to_string(),
        }],
        file_reference: "Album.flac".to_string(),
        start_cue_frames,
        generated_pregap_frames: None,
        end_cue_frames: None,
    }
}

/// One file laid out as two tracks, a minute each.
fn sheet(ripper: Option<CdRipper>) -> CueSheet {
    CueSheet {
        title: Some("Album One".to_string()),
        performer: Some("Artist One".to_string()),
        catalog: None,
        date: None,
        ripper,
        tracks: vec![track(1, 0), track(2, 60 * 75)],
    }
}

fn lossless(sample_rate_hz: i64, bits: i64, channels: i64) -> AudioFormat {
    AudioFormat {
        codec: "FLAC".to_string(),
        sample_rate_hz,
        bits_per_sample: Some(bits),
        bitrate_kbps: None,
        channels,
    }
}

/// Read one sheet over one file of `format`, with AccurateRip `reports`
/// beside them.
fn read_folder(sheet: &CueSheet, format: &AudioFormat, reports: &[(&Path, &str)]) -> RipReading {
    read_ok(RipArtifacts {
        documents: reports
            .iter()
            .map(|(path, file)| RipDocument {
                path,
                file: Some(file),
                source: RipSource::Report(None),
            })
            .collect(),
        sheets: vec![RipSheet {
            sheet,
            audio: vec![SheetAudioDuration { file_reference: "Album.flac", duration_ms: 120_000 }],
            path: Path::new("/folder/Album.cue"),
            file: Some("Album.cue"),
        }],
        audio: vec![format],
    })
}

/// A sheet at a CD's rate proves nothing — a vinyl rip is often sampled at
/// one — and is hashed anyway: asking about a disc ID that matches nothing
/// costs one lookup, and one that matches proves the CD.
#[test]
fn a_bare_sheet_over_audio_at_a_cds_rate_proves_nothing_and_is_hashed() {
    let reading = read_folder(&sheet(None), &lossless(44_100, 16, 2), &[]);
    assert_eq!(reading.origin, AudioOrigin::default());
    assert!(matches!(reading.disc_id, DiscIdReading::Computed(_)));
}

/// A sheet over audio no CD holds — here mono at 96 kHz, as a transfer
/// from a record is kept — rules a CD out, and is not hashed: no disc had
/// the layout it describes.
#[test]
fn a_sheet_over_audio_at_another_rate_is_not_a_cd_and_is_not_hashed() {
    let reading = read_folder(&sheet(None), &lossless(96_000, 24, 1), &[]);
    assert_eq!(reading.origin, AudioOrigin { source: None, not_cd_rate: Some(96_000) });
    assert_eq!(reading.disc_id, DiscIdReading::NotCdAudio);
}

/// A sheet a CD ripper wrote proves a CD rip, and is hashed.
#[test]
fn a_sheet_a_cd_ripper_wrote_proves_a_cd() {
    let reading =
        read_folder(&sheet(Some(CdRipper::ExactAudioCopy)), &lossless(44_100, 16, 2), &[]);
    assert_eq!(
        reading.origin.source,
        Some(AudioSource::CdRip {
            proof: CdProof::RipperSheet,
            file: Some("Album.cue".to_string()),
        })
    );
    assert!(matches!(reading.disc_id, DiscIdReading::Computed(_)));
}

/// An AccurateRip report that found the disc proves a CD rip; one that did
/// not find it proves nothing.
#[test]
fn an_accuraterip_report_that_found_the_disc_proves_a_cd() {
    let folder = TestFolder::new();
    let found = folder.path().join("found.accurip");
    folder.write(
        &found,
        "[CUETools log; Date: 01.01.2000 00:00:00; Version: 2.1.5]\n\
         [AccurateRip ID: 00000001-00000002-00000003] found.\n\
         Track   [  CRC   |   V2   ] Status\n",
    );
    let absent = folder
        .write("absent.accurip", "[CUETools log; Date: 01.01.2000 00:00:00; Version: 2.1.5]\n");

    let reading = read_folder(&sheet(None), &lossless(44_100, 16, 2), &[(&found, "found.accurip")]);
    assert_eq!(
        reading.origin.source,
        Some(AudioSource::CdRip {
            proof: CdProof::AccurateRipReport,
            file: Some("found.accurip".to_string()),
        })
    );
    let reading =
        read_folder(&sheet(None), &lossless(44_100, 16, 2), &[(&absent, "absent.accurip")]);
    assert_eq!(reading.origin, AudioOrigin::default());
}

/// A rip log whose table of contents reads is the proof and the disc ID
/// both, and the sheet beside it, which lays out the same disc, is not
/// hashed again.
#[test]
fn a_rip_log_proves_a_cd_and_is_the_disc_id() {
    let log = bae_util::test_files::crate_folder().join("tests/fixtures/logs/test_album.log");
    let sheet = sheet(None);
    let format = lossless(96_000, 24, 2);
    let reading = read_ok(RipArtifacts {
        documents: vec![RipDocument {
            path: &log,
            file: Some("Album.log"),
            source: RipSource::Log(None),
        }],
        sheets: vec![RipSheet {
            sheet: &sheet,
            audio: vec![SheetAudioDuration { file_reference: "Album.flac", duration_ms: 120_000 }],
            path: &log.with_file_name("Album.cue"),
            file: Some("Album.cue"),
        }],
        audio: vec![&format],
    });
    assert_eq!(
        reading.origin,
        AudioOrigin {
            source: Some(AudioSource::CdRip {
                proof: CdProof::RipLog,
                file: Some("Album.log".to_string()),
            }),
            not_cd_rate: Some(96_000),
        },
        "the rate is read beside the proof"
    );
    let DiscIdReading::Computed(discs) = reading.disc_id else {
        panic!("the log's table of contents hashes to a disc ID");
    };
    assert_eq!(
        discs.iter().map(|disc| disc.source_file.as_deref()).collect::<Vec<_>>(),
        vec![Some("Album.log")]
    );
}

/// A rip log's table of contents with tracks of the given sector lengths.
fn log_text(track_sectors: &[i32]) -> String {
    let mut text = String::from(
        "TOC of the extracted CD\n\n     Track |   Start  |  Length  | Start sector | End sector\n    -----------------------------------------------------------\n",
    );
    let mut start = 0;
    for (index, sectors) in track_sectors.iter().enumerate() {
        text.push_str(&format!(
            "        {}  |  0:00.00 |  0:00.00 |    {start}    |    {}\n",
            index + 1,
            start + sectors - 1
        ));
        start += sectors;
    }
    text.push('\n');
    text
}

/// A folder holding one rip per disc — a log and a sheet in each disc's
/// directory — computes one disc ID per disc, each from its own log.
#[test]
fn a_folder_with_a_log_per_disc_computes_every_disc_id() {
    let folder = TestFolder::new();
    let mut logs = Vec::new();
    for (disc, sectors) in [("Disc 1", [18_000, 13_500]), ("Disc 2", [21_000, 9_000])] {
        let directory = folder.path().join(disc);
        folder.create_folder(&directory);
        let log = directory.join("Album.log");
        folder.write(&log, log_text(&sectors));
        logs.push((log, format!("{disc}/Album.log")));
    }
    let sheet = sheet(None);
    let format = lossless(44_100, 16, 2);
    let sheet_paths: Vec<_> = logs.iter().map(|(log, _)| log.with_file_name("Album.cue")).collect();
    let reading = read_ok(RipArtifacts {
        documents: logs
            .iter()
            .map(|(path, file)| RipDocument {
                path,
                file: Some(file),
                source: RipSource::Log(None),
            })
            .collect(),
        sheets: sheet_paths
            .iter()
            .map(|path| RipSheet {
                sheet: &sheet,
                audio: vec![SheetAudioDuration {
                    file_reference: "Album.flac",
                    duration_ms: 120_000,
                }],
                path,
                file: Some("Album.cue"),
            })
            .collect(),
        audio: vec![&format],
    });

    let DiscIdReading::Computed(discs) = reading.disc_id else {
        panic!("each log hashes to a disc ID");
    };
    assert_eq!(
        discs.iter().map(|disc| disc.source_file.as_deref()).collect::<Vec<_>>(),
        vec![Some("Disc 1/Album.log"), Some("Disc 2/Album.log")],
        "one disc ID per log, and no sheet beside a log is hashed"
    );
    assert_ne!(discs[0].disc_id, discs[1].disc_id);
}

/// Two sheets of one disc hash to one disc ID, which is kept once; a sheet
/// of another disc, with no log beside it, adds its own.
#[test]
fn every_sheet_without_a_log_is_hashed_and_one_disc_is_kept_once() {
    let one = sheet(None);
    let other = CueSheet {
        tracks: vec![track(1, 0), track(2, 90 * 75), track(3, 150 * 75)],
        ..sheet(None)
    };
    let format = lossless(44_100, 16, 2);
    let rip_sheet = |sheet, path, file| RipSheet {
        sheet,
        audio: vec![SheetAudioDuration { file_reference: "Album.flac", duration_ms: 200_000 }],
        path,
        file: Some(file),
    };
    let reading = read_ok(RipArtifacts {
        documents: Vec::new(),
        sheets: vec![
            rip_sheet(&one, Path::new("/folder/Disc 1/Album.cue"), "Disc 1/Album.cue"),
            rip_sheet(&one, Path::new("/folder/Disc 1/Copy.cue"), "Disc 1/Copy.cue"),
            rip_sheet(&other, Path::new("/folder/Disc 2/Album.cue"), "Disc 2/Album.cue"),
        ],
        audio: vec![&format],
    });
    let DiscIdReading::Computed(discs) = reading.disc_id else {
        panic!("the sheets hash to disc IDs");
    };
    assert_eq!(
        discs.iter().map(|disc| disc.source_file.as_deref()).collect::<Vec<_>>(),
        vec![Some("Disc 1/Album.cue"), Some("Disc 2/Album.cue")]
    );
}

/// Audio that rules a CD out with no sheet to hash leaves no disc ID to
/// speak of: the reading is absent, not unhashed.
#[test]
fn audio_off_a_cds_rate_with_no_sheet_is_absent() {
    let format = lossless(96_000, 24, 2);
    let reading =
        read_ok(RipArtifacts { documents: Vec::new(), sheets: Vec::new(), audio: vec![&format] });
    assert_eq!(reading.origin.not_cd_rate, Some(96_000));
    assert_eq!(reading.disc_id, DiscIdReading::Absent);
}

/// A folder's log carves the disc its table of contents hashes to, and the
/// row can name the file it was read off.
#[test]
fn a_log_carves_its_disc_and_names_the_file_it_was_read_off() {
    use bae_util::test_files::TestFolder;
    let tmp = TestFolder::new();
    let folder = tmp.path();
    tmp.copy_fixture(fixture("logs/test_album.log"), folder.join("Album.log"));
    let flac = fixture("flac");
    for name in ["01 Test Track 1.flac", "02 Test Track 2.flac"] {
        tmp.copy_fixture(flac.join(name), folder.join(name));
    }

    let categorized = crate::folder_scanner::collect_release_candidate_files_with_scope(
        folder,
        crate::ReleaseFileScope::Recursive,
        &crate::folder_scanner::StoredCandidateEdits::none(),
    )
    .unwrap();

    let disc_id = read_rip_artifacts(&categorized, &crate::left_out::reporting_inputs().0)
        .disc_id
        .computed()
        .try_into()
        .map(|[disc]: [bae_identify::signals::ComputedDiscId; 1]| disc)
        .expect("the log carves one disc");
    assert_eq!(disc_id.source_file.as_deref(), Some("Album.log"));
}

/// A single-FILE rip with `.cue` + `.ape` produces a disc ID — the
/// dispatcher routes APE through the FFmpeg-probe path.
#[test]
fn test_compute_discid_routes_cue_ape() {
    use bae_util::test_files::TestFolder;
    let fixture_dir = fixture("cue_ape");
    let tmp = TestFolder::new();
    let folder = tmp.path();
    tmp.copy_fixture(fixture_dir.join("Test Album.ape"), folder.join("Test Album.ape"));
    tmp.copy_fixture(fixture_dir.join("Test Album.cue"), folder.join("Test Album.cue"));

    let categorized = crate::folder_scanner::collect_release_candidate_files_with_scope(
        folder,
        crate::ReleaseFileScope::Recursive,
        &crate::folder_scanner::StoredCandidateEdits::none(),
    )
    .unwrap();
    let audio_path = folder.join("Test Album.ape");
    let opens_before = bae_audio::test_reads::probes(&audio_path);
    let computed = read_rip_artifacts(&categorized, &crate::left_out::reporting_inputs().0)
        .disc_id
        .computed()
        .try_into()
        .map(|[disc]: [bae_identify::signals::ComputedDiscId; 1]| disc)
        .expect("CUE+APE pair must compute one disc ID");
    assert_eq!(
        bae_audio::test_reads::probes(&audio_path),
        opens_before,
        "DiscID must reuse the duration retained by the folder scan"
    );
    assert_eq!(computed.disc_id.len(), 28, "MusicBrainz disc IDs are 28 chars");
    assert!(
        computed.source_file.as_deref().is_some_and(|file| file.ends_with(".cue")),
        "the sheet it was carved from rides with it, got {:?}",
        computed.source_file
    );
}

/// A log that cannot be read is left out and reported without its path. One
/// whose bytes read but state nothing is no error.
#[test]
fn a_rip_log_that_cannot_be_read_is_left_out() {
    let tmp = TestFolder::new();
    let missing = tmp.path().join("Album.log");
    let artifacts = |path| RipArtifacts {
        documents: vec![RipDocument {
            path,
            file: Some("Album.log"),
            source: RipSource::Log(None),
        }],
        sheets: Vec::new(),
        audio: Vec::new(),
    };

    let (inputs, bugs) = reporting_inputs();
    let reading = read_leaving_out(artifacts(&missing), &inputs);
    assert_eq!(reading.disc_id, DiscIdReading::Absent);
    assert_eq!(reading.origin.source, None);
    let reports = bugs.reports();
    assert_eq!(reports.len(), 1, "{reports:?}");
    assert_eq!(reports[0].0, "read inputs: rip log");
    assert_eq!(
        report_fields(&bugs),
        [[
            ("kind", "std::io::ErrorKind::NotFound".to_string()),
            ("system_error", "2".to_string()),
            ("file_format", "text".to_string()),
        ]]
    );

    tmp.write(&missing, "not a rip log at all\n");
    assert_eq!(read_ok(artifacts(&missing)).disc_id, DiscIdReading::Absent);
}

/// A rip log whose table of contents can't be read states no disc and proves
/// no rip, as a disc ID of the rows that did read would name another disc. The
/// sheet beside it is hashed as though the log were not there.
#[test]
fn a_rip_log_whose_table_of_contents_cannot_be_read_gives_no_disc() {
    let tmp = TestFolder::new();
    let path = tmp.path().join("Album.log");
    let text = log_text(&[1000, 2000]).replace("|    1000    |", "|    1O00    |");
    tmp.write(&path, text);

    let sheet = sheet(None);
    let format = lossless(44_100, 16, 2);
    let (inputs, bugs) = reporting_inputs();
    let reading = read_leaving_out(
        RipArtifacts {
            documents: vec![RipDocument {
                path: &path,
                file: Some("Album.log"),
                source: RipSource::Log(None),
            }],
            sheets: vec![RipSheet {
                sheet: &sheet,
                audio: vec![SheetAudioDuration {
                    file_reference: "Album.flac",
                    duration_ms: 120_000,
                }],
                path: &path.with_file_name("Album.cue"),
                file: Some("Album.cue"),
            }],
            audio: vec![&format],
        },
        &inputs,
    );

    assert_eq!(bugs.reports()[0].0, "read inputs: rip log Disc ID");
    assert_eq!(
        report_fields(&bugs),
        [[
            ("kind", "DiscIdError::RowDoesNotRead".to_string()),
            ("file_format", "text".to_string()),
        ]],
        "the report quotes no row of the log"
    );
    assert!(inputs.left_out(&path));
    assert_eq!(reading.origin.source, None);
    let DiscIdReading::Computed(discs) = reading.disc_id else {
        panic!("the sheet hashes to a disc ID");
    };
    assert_eq!(
        discs.iter().map(|disc| disc.source_file.as_deref()).collect::<Vec<_>>(),
        vec![Some("Album.cue")]
    );
}

/// A sheet naming an audio file nobody measured cannot be laid out as a disc:
/// its disc is left out, and every other sheet's is hashed.
#[test]
fn a_sheet_that_cannot_be_laid_out_as_a_disc_gives_no_disc() {
    let sheet = sheet(None);
    let format = lossless(44_100, 16, 2);
    let (inputs, bugs) = reporting_inputs();
    let reading = read_leaving_out(
        RipArtifacts {
            documents: Vec::new(),
            sheets: vec![
                RipSheet {
                    sheet: &sheet,
                    audio: Vec::new(),
                    path: Path::new("/folder/Disc 1/Album.cue"),
                    file: Some("Disc 1/Album.cue"),
                },
                RipSheet {
                    sheet: &sheet,
                    audio: vec![SheetAudioDuration {
                        file_reference: "Album.flac",
                        duration_ms: 120_000,
                    }],
                    path: Path::new("/folder/Disc 2/Album.cue"),
                    file: Some("Disc 2/Album.cue"),
                },
            ],
            audio: vec![&format],
        },
        &inputs,
    );

    let DiscIdReading::Computed(discs) = reading.disc_id else {
        panic!("the other sheet hashes to a disc ID");
    };
    assert_eq!(
        discs.iter().map(|disc| disc.source_file.as_deref()).collect::<Vec<_>>(),
        vec![Some("Disc 2/Album.cue")]
    );
    assert_eq!(bugs.reports()[0].0, "identify: CUE sheet Disc ID");
    assert_eq!(
        report_fields(&bugs),
        [[
            ("kind", "DiscIdError::NoMeasuredLength".to_string()),
            ("file_format", "text".to_string()),
        ]]
    );
}

/// Pinned disc ID for the `cue-alac.cue` + `cue-alac.m4a` fixture pair.
/// Captured from the first successful run of `cue_alac_disc_id_is_stable`.
/// Three tracks at 0s/3s/6s with a 9s total duration yield this disc ID
/// deterministically; a drift means something upstream of the `discid` crate
/// changed.
const EXPECTED_CUE_ALAC_DISC_ID: &str = "RGsIqQtOzlx_LdxgsE0wIvFi8h4-";

/// The MusicBrainz disc ID for a CUE+ALAC pair is deterministic for a fixed
/// set of track offsets and lead-out. This test pins the computed value — if
/// the math or the underlying `discid` crate changes, we want to know.
///
/// Expected value was captured from the first successful run of this test on
/// the shared fixture (`cue-alac.cue` with tracks at 0s/3s/6s, 9s total
/// duration reported by FFmpeg).
#[test]
fn cue_alac_disc_id_is_stable() {
    let temp_root = TestFolder::new();
    let album_dir = temp_root.path().join("album");
    temp_root.create_folder(&album_dir);

    let fix = crate::test_fixtures::alac_dir();
    temp_root.copy_fixture(fix.join("cue-alac.m4a"), album_dir.join("cue-alac.m4a"));
    temp_root.copy_fixture(fix.join("cue-alac.cue"), album_dir.join("cue-alac.cue"));

    let categorized = crate::folder_scanner::collect_release_candidate_files_with_scope(
        &album_dir,
        crate::ReleaseFileScope::Recursive,
        &crate::folder_scanner::StoredCandidateEdits::none(),
    )
    .expect("scan album dir");
    let track_count = categorized.track_count();
    let disc_id = read_rip_artifacts(&categorized, &reporting_inputs().0).disc_id.computed();

    assert_eq!(track_count, 3, "three tracks in the CUE sheet");
    let [computed]: [bae_identify::signals::ComputedDiscId; 1] =
        disc_id.try_into().expect("CUE+ALAC pair must produce one disc ID");
    assert_eq!(computed.disc_id.len(), 28, "MusicBrainz disc IDs are 28-char base64 strings");
    assert_eq!(
        computed.disc_id, EXPECTED_CUE_ALAC_DISC_ID,
        "disc ID drifted — CUE parsing, probe duration, or disc ID math changed",
    );
    assert!(
        computed.source_file.as_deref().is_some_and(|file| file.ends_with(".cue")),
        "the sheet it was carved from rides with it, got {:?}",
        computed.source_file
    );
}
