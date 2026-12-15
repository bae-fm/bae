//! Audio and sheets the tests of the audio layout, and of the crates above it,
//! lay out.

use crate::folder_scanner::{
    collect_release_candidate_files_with_scope, CategorizedFiles, StoredCandidateEdits,
};
use crate::AudioFile;
use bae_util::test_files::TestFolder;
use std::path::Path;

/// Synthetic FLAC bytes valid enough to round-trip through the scan's
/// audio validation and the CUE container probe.
///
/// 44.1 kHz / 2-channel / 16-bit STREAMINFO declaring `duration_ms` of audio.
pub fn synthetic_flac_bytes(duration_ms: u64) -> Vec<u8> {
    let sample_rate: u32 = 44_100;
    let channels: u32 = 2;
    let bps: u32 = 16;
    let total_samples = u64::from(sample_rate) * duration_ms / 1_000;

    let mut buf = Vec::new();
    buf.extend_from_slice(b"fLaC");

    // STREAMINFO block header: last-block=1, type=0, length=34.
    buf.extend_from_slice(&[0x80, 0x00, 0x00, 34]);

    // STREAMINFO data: 34 bytes laid out as
    //   [0..2]   min block size
    //   [2..4]   max block size
    //   [4..7]   min frame size
    //   [7..10]  max frame size
    //   [10..13] sample rate (20 bits) | channels-1 (3) | bps-1 high bit
    //   [13]     bps-1 low 4 bits | total_samples high 4 bits
    //   [14..18] total_samples low 32 bits
    //   [18..34] MD5 signature
    buf.extend_from_slice(&[0x10, 0x00, 0x10, 0x00]);
    buf.extend_from_slice(&[0u8; 6]);

    let ch_minus_1 = (channels - 1) & 0x07;
    let bps_minus_1 = (bps - 1) & 0x1F;
    let ts_high = ((total_samples >> 32) & 0x0F) as u8;

    buf.push((sample_rate >> 12) as u8);
    buf.push(((sample_rate >> 4) & 0xFF) as u8);
    buf.push(
        (((sample_rate & 0x0F) as u8) << 4)
            | ((ch_minus_1 as u8) << 1)
            | ((bps_minus_1 >> 4) as u8),
    );
    buf.push((((bps_minus_1 & 0x0F) as u8) << 4) | ts_high);
    buf.extend_from_slice(&((total_samples & 0xFFFF_FFFF) as u32).to_be_bytes());
    buf.extend_from_slice(&[0u8; 16]);

    debug_assert_eq!(buf.len(), 42);
    buf.resize(18_000, 0);
    buf
}

/// A sheet naming one container for the whole disc, with `count` playable
/// tracks three minutes apart.
pub fn cue_sheet_text(audio_file_name: &str, count: usize) -> String {
    crate::test_fixtures::cue_text(
        Some(("Artist Name", "Album Title")),
        &format!("\"{audio_file_name}\""),
        (0..count)
            .map(|index| (Some(format!("Track {}", index + 1)), format!("{:02}:00:00", index * 3))),
    )
}

pub fn write_flac(folder: &TestFolder, path: impl AsRef<Path>) {
    folder.write(path, synthetic_flac_bytes(1_000));
}

pub fn write_sheet_audio(folder: &TestFolder, path: impl AsRef<Path>, track_count: usize) {
    let duration_ms = u64::try_from(track_count)
        .expect("fixture track count fits u64")
        .checked_mul(180_000)
        .expect("fixture duration fits u64");
    folder.write(path, synthetic_flac_bytes(duration_ms));
}

pub fn scan(root: &Path) -> CategorizedFiles {
    collect_release_candidate_files_with_scope(
        root,
        crate::ReleaseFileScope::Recursive,
        &StoredCandidateEdits::none(),
    )
    .expect("scan succeeds")
}

/// A blank row over every unit, in the units' order — what the draft commits
/// when nobody named anything.
pub fn rows_for(units: Vec<AudioFile>) -> Vec<(bae_records::TrackRow, AudioFile)> {
    let now = time::UtcDateTime::now();
    units
        .into_iter()
        .enumerate()
        .map(|(index, unit)| {
            (
                bae_records::TrackRow {
                    id: format!("track-{index}"),
                    release_id: "release-1".to_string(),
                    title: format!("Track Title {}", index + 1),
                    medium_id: bae_records::first_medium_id("release-1"),
                    side: std::num::NonZeroU8::MIN,
                    track_number: std::num::NonZeroU32::new(
                        u32::try_from(index + 1).expect("a test track number fits u32"),
                    )
                    .expect("track numbers count from one"),
                    stated_length_ms: None,
                    created_at: now,
                },
                unit,
            )
        })
        .collect()
}
