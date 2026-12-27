//! The files the mapping table's tests, and the tests of the crates above
//! it, read: a synthetic FLAC, a CUE sheet over
//! it, and the scan of a folder of them.

use crate::folder_scanner::{
    collect_release_candidate_files_with_scope, CategorizedFiles, StoredCandidateEdits,
};
use bae_util::test_files::TestFolder;
use std::path::Path;

/// 44.1 kHz / 2-channel / 16-bit STREAMINFO declaring one second of audio —
/// enough for the scan's validation and the container probe.
///
/// The 34-byte STREAMINFO packs the sample rate (20 bits), channels − 1
/// (3 bits) and bits-per-sample − 1 (5 bits) across three bytes, then the
/// total sample count and an MD5 signature.
pub fn synthetic_flac_bytes() -> Vec<u8> {
    const CHANNELS_MINUS_1: u8 = 1;
    const BPS_MINUS_1: u8 = 15;
    let sample_rate: u32 = 44_100;

    let mut buf = Vec::new();
    buf.extend_from_slice(b"fLaC");
    buf.extend_from_slice(&[0x80, 0x00, 0x00, 34]);
    buf.extend_from_slice(&[0x10, 0x00, 0x10, 0x00]);
    buf.extend_from_slice(&[0u8; 6]);
    buf.push((sample_rate >> 12) as u8);
    buf.push(((sample_rate >> 4) & 0xFF) as u8);
    buf.push((((sample_rate & 0x0F) as u8) << 4) | (CHANNELS_MINUS_1 << 1) | (BPS_MINUS_1 >> 4));
    buf.push((BPS_MINUS_1 & 0x0F) << 4);
    buf.extend_from_slice(&44_100u32.to_be_bytes());
    buf.extend_from_slice(&[0u8; 16]);
    buf.resize(18_000, 0);
    buf
}

pub fn write_flac(folder: &TestFolder, path: impl AsRef<Path>) {
    folder.write(path, synthetic_flac_bytes());
}

/// An MP3, whose tracks bae does not cut.
pub fn write_mp3(folder: &TestFolder, path: impl AsRef<Path>) {
    folder.write(path, bae_audio::test_fixtures::PLACEHOLDER_MP3);
}

/// A sheet naming one container for the whole disc, its entries a fifth of
/// a second apart so every entry but the last has a length of its own.
pub fn cue_sheet_text(audio_file_name: &str, count: usize) -> String {
    crate::test_fixtures::cue_text(
        Some(("Artist Name", "Album Title")),
        &format!("\"{audio_file_name}\""),
        (0..count).map(|index| {
            (Some(format!("Sheet Track {}", index + 1)), format!("00:00:{:02}", index * 15))
        }),
    )
}

pub fn scan(root: &Path) -> CategorizedFiles {
    collect_release_candidate_files_with_scope(
        root,
        crate::ReleaseFileScope::Recursive,
        &StoredCandidateEdits::none(),
    )
    .expect("scan succeeds")
}
