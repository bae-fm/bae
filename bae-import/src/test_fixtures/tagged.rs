//! A candidate whose audio files state tags and embed pictures, for the tests
//! of this crate and of the crates above it that read what such a candidate
//! stores.

mod stored;

#[cfg(test)]
pub(crate) use stored::scanned_tagged_candidate;

pub use stored::{
    scanned_tagged_candidate_choosing_its_back_picture, store_fetched_covers, TaggedCandidate,
};

use crate::file_tag_snapshot::{
    EmbeddedPictureFact, FileObservation, FilePictureFact, FileTagFact, FileTagSnapshot,
};
use crate::folder_scanner::{
    CandidateFile, CategorizedFiles, FileRole, FolderCandidate, ReleaseFileScope, ScannedFile,
};
use bae_util::content_type::ContentType;

/// Two FLAC files, not yet scanned, in `root/candidate-a`.
pub(crate) fn tagged_candidate(root: &std::path::Path) -> FolderCandidate {
    let candidate_path = root.join("candidate-a");
    let files = [("01.flac", 1_000), ("02.flac", 2_000)]
        .into_iter()
        .map(|(relative_path, size)| CandidateFile {
            file: ScannedFile::new(
                candidate_path.join(relative_path),
                relative_path.to_string(),
                size,
                1,
            )
            .with_test_flac_audio(),
            role: FileRole::Audio,
        })
        .collect();
    FolderCandidate {
        path: candidate_path.clone(),
        file_root: candidate_path,
        name: "Candidate A".to_string(),
        files: CategorizedFiles { files, parts: Vec::new() },
        watched_folder_path: root.to_path_buf(),
        scope: ReleaseFileScope::Recursive,
        file_edit_revision: 0,
        relative_folder: crate::RelativeFolder::test("candidate-a"),
        grouping: None,
    }
}

/// The two pictures of [`tag_snapshot`]: a PNG front picture both files embed,
/// and a JPEG back picture only the second does.
pub(crate) fn snapshot_pictures() -> (EmbeddedPictureFact, EmbeddedPictureFact) {
    let front = EmbeddedPictureFact {
        hash: bae_util::fs::hash_bytes(&[1, 2, 3, 4]),
        content_type: ContentType::Png,
        data: vec![1, 2, 3, 4],
    };
    (front, EmbeddedPictureFact::test_jpeg(vec![5, 6, 7]))
}

/// The tags and pictures a read of [`tagged_candidate`]'s files finds.
pub(crate) fn tag_snapshot(generation: u64, revision: u64) -> FileTagSnapshot {
    use bae_catalogs::remote_image::CoverImageType;
    let (front, back) = snapshot_pictures();
    let picture = |picture: &EmbeddedPictureFact, picture_type| FilePictureFact {
        hash: picture.hash.clone(),
        picture_type,
    };
    FileTagSnapshot {
        scan_generation: generation,
        file_edit_revision: revision,
        files: vec![
            FileTagFact {
                pictures: vec![picture(&front, CoverImageType::Front)],
                observation: FileObservation {
                    relative_path: "01.flac".to_string(),
                    size: 1_000,
                    modified_at_ns: 100,
                },
                tags: crate::file_tag_snapshot::TagReading::Stated(
                    crate::file_tag_snapshot::FileTags {
                        title: Some("Track Title A".to_string()),
                        track_artists: vec!["Artist Name".to_string()],
                        album_title: Some("Album Title".to_string()),
                        album_artists: vec!["Album Artist".to_string()],
                        compilation: false,
                        years: vec![2020],
                        numbers: crate::track_numbers::TrackNumbers {
                            disc: Some(1),
                            track: Some(1),
                        },
                    },
                ),
            },
            FileTagFact {
                pictures: vec![
                    picture(&back, CoverImageType::Back),
                    picture(&front, CoverImageType::Other),
                ],
                observation: FileObservation {
                    relative_path: "02.flac".to_string(),
                    size: 2_000,
                    modified_at_ns: 200,
                },
                tags: crate::file_tag_snapshot::TagReading::Stated(
                    crate::file_tag_snapshot::FileTags {
                        title: Some("Track Title B".to_string()),
                        track_artists: Vec::new(),
                        album_title: None,
                        album_artists: Vec::new(),
                        compilation: false,
                        years: Vec::new(),
                        numbers: crate::track_numbers::TrackNumbers { disc: None, track: Some(2) },
                    },
                ),
            },
        ],
        pictures: vec![front.clone(), back.clone()],
    }
}
