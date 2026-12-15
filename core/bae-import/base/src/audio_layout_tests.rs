use super::*;
use crate::folder_scanner::{CandidateFileEdits, SheetBindingOffer, SheetPlace, SheetPlaceEdits};
use crate::probe::source_durations;
use crate::test_fixtures::audio_layout_files::{
    cue_sheet_text, scan, write_flac, write_sheet_audio,
};
use bae_util::test_files::TestFolder;

fn file_ids(units: &[AudioFile]) -> Vec<&str> {
    units.iter().map(AudioFile::file_id).collect()
}

/// Loose audio is one unit per file, in the folder's own order.
#[test]
fn loose_audio_is_one_unit_per_file_in_disk_order() {
    let tmp = TestFolder::new();
    for index in 1..=13 {
        write_flac(&tmp, format!("{index:02}.flac"));
    }

    let units = audio_units(&scan(tmp.path()));

    assert_eq!(
        file_ids(&units),
        (1..=13).map(|index| format!("{index:02}.flac")).collect::<Vec<_>>(),
    );
    assert!(units.iter().all(|unit| matches!(unit, AudioFile::Standalone { .. })));
}

/// A disc image plus two loose bonus tracks. The sheet's slices and the two
/// standalone files coexist, in disk order — neither set is dropped for the
/// other, which is the additive property.
#[test]
fn a_disc_image_and_loose_audio_both_become_units() {
    let tmp = TestFolder::new();
    write_sheet_audio(&tmp, "CDImage.flac", 11);
    tmp.write("CDImage.cue", cue_sheet_text("CDImage.flac", 11));
    write_flac(&tmp, "bonus-1.flac");
    write_flac(&tmp, "bonus-2.flac");

    let units = audio_units(&scan(tmp.path()));

    // Disk order (case-insensitive): the bonus files sort before the disc
    // image, so their units lead. The image's eleven slices follow in sheet
    // order.
    let mut expected = vec!["bonus-1.flac", "bonus-2.flac"];
    expected.extend(std::iter::repeat_n("CDImage.flac", 11));
    assert_eq!(file_ids(&units), expected);
    let slice_indices: Vec<u32> = units
        .iter()
        .filter_map(|unit| match unit {
            AudioFile::SheetSlice { index, .. } => Some(*index),
            AudioFile::Standalone { .. } => None,
        })
        .collect();
    assert_eq!(slice_indices, (0..11).collect::<Vec<_>>());
    assert!(matches!(units[0], AudioFile::Standalone { .. }));
}

/// Multi-disc rips lay their discs down in the order a person reads them:
/// `CD10` after `CD9`, not after `CD1`.
#[test]
fn discs_are_laid_down_in_natural_order() {
    let tmp = TestFolder::new();
    for disc in 1..=10 {
        let dir = tmp.create_folder(format!("CD{disc}"));
        write_sheet_audio(&tmp, dir.join("CDImage.flac"), disc);
        tmp.write(dir.join("CDImage.cue"), cue_sheet_text("CDImage.flac", disc));
    }

    let units = audio_units(&scan(tmp.path()));

    let mut expected = Vec::new();
    for disc in 1..=10 {
        for _ in 0..disc {
            expected.push(format!("CD{disc}/CDImage.flac"));
        }
    }
    assert_eq!(file_ids(&units), expected);
}

/// Settle `files` as if the user had made these disc assignments.
fn assign_discs(files: &mut CategorizedFiles, assignments: &[(&str, SheetPlace)]) {
    let mut sheet_places = SheetPlaceEdits::default();
    for (sheet_id, disc) in assignments {
        sheet_places.set((*sheet_id).to_string(), *disc);
    }
    files
        .apply_candidate_file_edits(&CandidateFileEdits { sheet_places, ..Default::default() })
        .expect("the folder stays valid");
}

/// Cue filenames are arbitrary, so the assignment is what says which sheet
/// holds which disc. Two sheets whose names read the other way round still
/// lay disc one's tracks down first.
#[test]
fn the_disc_assignment_orders_the_units_the_filenames_do_not() {
    let tmp = TestFolder::new();
    write_sheet_audio(&tmp, "alpha.flac", 2);
    tmp.write("alpha.cue", cue_sheet_text("alpha.flac", 2));
    write_sheet_audio(&tmp, "beta.flac", 3);
    tmp.write("beta.cue", cue_sheet_text("beta.flac", 3));

    let mut files = scan(tmp.path());
    assign_discs(
        &mut files,
        &[
            ("alpha.cue", SheetPlace::On(bae_types::mediums::MediumSide::first_of(2))),
            ("beta.cue", SheetPlace::On(bae_types::mediums::MediumSide::first_of(1))),
        ],
    );

    let slice = |sheet: &str, container: &str, index: u32| AudioFile::SheetSlice {
        file_id: container.to_string(),
        sheet_id: sheet.to_string(),
        index,
    };
    assert_eq!(
        audio_units(&files),
        vec![
            slice("beta.cue", "beta.flac", 0),
            slice("beta.cue", "beta.flac", 1),
            slice("beta.cue", "beta.flac", 2),
            slice("alpha.cue", "alpha.flac", 0),
            slice("alpha.cue", "alpha.flac", 1),
        ],
    );
}

/// A sheet taken out of the tracklist stops speaking for its container, so
/// the container is loose audio again. Everything else the folder offers is
/// where it was.
#[test]
fn an_ignored_sheet_leaves_its_container_a_track_of_its_own() {
    let tmp = TestFolder::new();
    write_sheet_audio(&tmp, "CDImage.flac", 3);
    tmp.write("CDImage.cue", cue_sheet_text("CDImage.flac", 3));
    write_flac(&tmp, "bonus.flac");

    let mut files = scan(tmp.path());
    assert_eq!(audio_units(&files).len(), 4, "three slices and the bonus");

    assign_discs(&mut files, &[("CDImage.cue", SheetPlace::Ignored)]);

    assert_eq!(
        audio_units(&files),
        vec![
            AudioFile::Standalone { file_id: "bonus.flac".to_string() },
            AudioFile::Standalone { file_id: "CDImage.flac".to_string() },
        ],
    );
}

/// A slice's length comes from the sheet's own timing, and the last slice —
/// which has no next-track boundary in the sheet — from the container's
/// total minus its start. The same reading the commit writes.
#[test]
fn a_sheet_s_slices_each_carry_their_own_length() {
    let tmp = TestFolder::new();
    write_flac(&tmp, "CDImage.flac");
    tmp.write(
        "CDImage.cue",
        // Two tracks, the second starting half a second in, out of one
        // second of audio.
        "PERFORMER \"Artist Name\"\nTITLE \"Album Title\"\nFILE \"CDImage.flac\" WAVE\n  \
         TRACK 01 AUDIO\n    INDEX 01 00:00:00\n  TRACK 02 AUDIO\n    INDEX 01 00:00:38\n",
    );

    let files = scan(tmp.path());
    let durations = source_durations(&files).expect("scanned fixture audio has durations");

    let lengths: Vec<Option<u64>> =
        audio_units(&files).iter().map(|unit| durations.duration_of(unit)).collect();
    // 38 frames of 1/75s is ~506ms; the tail is what is left of the second.
    assert_eq!(lengths.len(), 2);
    assert_eq!(lengths[0], Some(506));
    assert_eq!(lengths[1], Some(494));
}

#[test]
fn a_sheet_whose_timing_exceeds_its_audio_leaves_the_container_standalone() {
    let tmp = TestFolder::new();
    write_flac(&tmp, "CDImage.flac");
    tmp.write("CDImage.cue", cue_sheet_text("CDImage.flac", 2));

    let files = scan(tmp.path());

    assert_eq!(
        audio_units(&files),
        vec![AudioFile::Standalone { file_id: "CDImage.flac".to_string() }]
    );
    assert!(matches!(
        files.track_sheets().next().map(|sheet| sheet.binding),
        Some(crate::folder_scanner::SheetBinding::RefusedTiming { .. })
    ));
    assert!(matches!(
        files.sheet_binding_options("CDImage.cue")[0].options.as_slice(),
        [crate::folder_scanner::SheetBindingOption {
            file_id,
            offer: SheetBindingOffer::RefusedTiming,
            ..
        }] if file_id == "CDImage.flac"
    ));
}
