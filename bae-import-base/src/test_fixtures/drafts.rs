//! Drafts the tests of the pane, and of the crates above it, edit.

use crate::folder_scanner::{CandidateFile, CategorizedFiles, FileRole, ScannedFile};
use crate::pane::blank_candidate_draft;
use crate::CandidateDraft;

pub fn place(medium: u16, side: u8, number: u32) -> bae_types::mediums::TrackPlace {
    bae_types::mediums::TrackPlace {
        medium: std::num::NonZeroU16::new(medium).expect("mediums count from one"),
        side: std::num::NonZeroU8::new(side).expect("sides count from one"),
        number: std::num::NonZeroU32::new(number).expect("numbers count from one"),
    }
}

/// A draft of `tracks` loose files, all on its first disc.
pub fn draft(tracks: usize) -> CandidateDraft {
    let files = CategorizedFiles {
        files: (0..tracks)
            .map(|index| {
                let name = format!("{index}.flac");
                CandidateFile {
                    file: ScannedFile::new(name.clone().into(), name, 100, 1)
                        .with_test_flac_audio(),
                    role: FileRole::Audio,
                }
            })
            .collect(),
        parts: Vec::new(),
    };
    blank_candidate_draft(&files)
}
