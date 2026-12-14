//! A candidate whose audio files state tags and embed pictures, for the tests
//! of this crate and of the crates above it that read what such a candidate
//! stores.

use crate::file_tag_snapshot::{
    EmbeddedPictureFact, FileObservation, FilePictureFact, FileTagFact, FileTagSnapshot,
};
use crate::folder_scanner::{
    CandidateFile, CategorizedFiles, FileRole, FolderCandidate, ReleaseFileScope, ScanItem,
    ScannedFile,
};
use crate::tables::ImportTables;
use bae_store::Store;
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

/// [`tagged_candidate`] as a finished scan stores it, with the scan's generation.
pub(crate) async fn scanned_tagged_candidate(
    db: &Store,
    root: &std::path::Path,
) -> (FolderCandidate, u64) {
    let tables = ImportTables::new(db.clone());
    tables.add_watched_import_folder(root).await.unwrap();
    let generation = tables.begin_folder_scan(root, crate::VolumeKind::Local).await.unwrap();
    let candidate = tagged_candidate(root);
    tables
        .save_folder_scan_item(root, generation, &ScanItem::Valid(candidate.clone()))
        .await
        .unwrap();
    tables.finish_folder_scan(root, generation, None).await.unwrap();
    (candidate, generation)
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

/// What [`scanned_tagged_candidate_choosing_its_back_picture`] stored.
pub struct TaggedCandidate {
    pub key: crate::CandidateKey,
    pub content_hash: String,
    /// The hash of the front picture both of its files embed.
    pub front_hash: String,
    /// The hash of the back picture only its second file embeds.
    pub back_hash: String,
}

/// Scan a candidate below `root` whose two audio files embed a front picture
/// and, the second, a back one too, and read its draft from its tags, with the
/// back picture chosen as its cover.
pub async fn scanned_tagged_candidate_choosing_its_back_picture(
    db: &Store,
    root: &std::path::Path,
) -> TaggedCandidate {
    let tables = ImportTables::new(db.clone());
    let (candidate, generation) = scanned_tagged_candidate(db, root).await;
    let key = crate::CandidateKey::folder(&candidate.path);
    let content_hash = candidate.files.content_hash();
    let draft = tables.load_import_candidate_pane_rows(&content_hash).await.unwrap().draft;
    let (front, back) = snapshot_pictures();
    tables
        .apply_file_metadata(
            &key,
            &crate::CandidateAsRead {
                content_hash: content_hash.clone(),
                file_edit_revision: 0,
                metadata_revision: 0,
            },
            &tag_snapshot(generation, 0),
            &draft,
            Some(&crate::cover_art::PreparedCover::Embedded(back.hash.clone())),
        )
        .await
        .unwrap();
    TaggedCandidate { key, content_hash, front_hash: front.hash, back_hash: back.hash }
}

/// Link the candidate `content_hash` to a MusicBrainz release and store that a
/// fetch of its covers offered the images at `urls`, in order.
pub async fn store_fetched_covers(db: &Store, content_hash: &str, urls: &[&str]) {
    let tables = ImportTables::new(db.clone());
    let record = bae_catalogs::records::LookupRef::new(
        bae_catalogs::catalog::LookupCatalog::MusicBrainz,
        "mb-linked",
    );
    let release = bae_catalogs::payloads::ReleasePayloads::for_test(
        record.clone(),
        bae_catalogs::test_releases::two_track_mb_release_json("mb-linked", "mb-group"),
        Vec::new(),
    )
    .extract()
    .expect("the test release reads");
    tables
        .replace_link(
            content_hash,
            Some(&crate::ReleaseLink::Pressing(bae_identify::PressingLink {
                record,
                partners: vec![],
            })),
            &[release],
        )
        .await
        .unwrap();
    let link = tables
        .candidate_cover_link(content_hash)
        .await
        .unwrap()
        .expect("the candidate was just linked");
    let covers = urls
        .iter()
        .map(|url| bae_catalogs::remote_image::RemoteCover {
            image: bae_catalogs::remote_image::RemoteImageSet::original(url.to_string()),
            label: bae_catalogs::remote_image::CoverLabel::Lead { release_group: false },
            source: bae_catalogs::catalog::Catalog::MusicBrainz,
            standing: bae_catalogs::remote_image::CoverStanding::Stated,
        })
        .collect();
    tables.replace_candidate_covers(content_hash, Some((link, covers))).await.unwrap();
}
