//! A tagged candidate stored the way a scan stores it, for the tests that read
//! what such a candidate stores.

use crate::ImportTables;
use bae_import_base::folder_scanner::{FolderCandidate, ScanItem};
use bae_import_base::test_fixtures::tagged::{snapshot_pictures, tag_snapshot, tagged_candidate};
use bae_store::Store;

/// [`tagged_candidate`] as a finished scan stores it, with the scan's generation.
pub async fn scanned_tagged_candidate(
    db: &Store,
    root: &std::path::Path,
) -> (FolderCandidate, u64) {
    let tables = ImportTables::new(db.clone());
    tables.add_watched_import_folder(root).await.unwrap();
    let generation =
        tables.begin_folder_scan(root, bae_import_base::VolumeKind::Local).await.unwrap();
    let candidate = tagged_candidate(root);
    tables
        .save_folder_scan_item(root, generation, &ScanItem::Valid(candidate.clone()))
        .await
        .unwrap();
    tables.finish_folder_scan(root, generation, None).await.unwrap();
    (candidate, generation)
}

/// What [`scanned_tagged_candidate_choosing_its_back_picture`] stored.
pub struct TaggedCandidate {
    pub key: bae_import_base::CandidateKey,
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
    let key = bae_import_base::CandidateKey::folder(&candidate.path);
    let content_hash = candidate.files.content_hash();
    let draft = tables.load_import_candidate_pane_rows(&content_hash).await.unwrap().draft;
    let (front, back) = snapshot_pictures();
    tables
        .apply_file_metadata(
            &key,
            &crate::preparations::CandidateAsRead {
                content_hash: content_hash.clone(),
                file_edit_revision: 0,
                metadata_revision: 0,
            },
            &tag_snapshot(generation, 0),
            &draft,
            Some(&bae_import_base::cover_art::PreparedCover::Embedded(back.hash.clone())),
            &coven::UuidIds,
        )
        .await
        .unwrap();
    TaggedCandidate { key, content_hash, front_hash: front.hash, back_hash: back.hash }
}

/// Link the candidate `content_hash` to a MusicBrainz release and store that a
/// fetch of its covers offered the images at `urls`, in order.
pub async fn store_fetched_covers(db: &Store, content_hash: &str, urls: &[&str]) {
    let covers = urls
        .iter()
        .map(|url| bae_catalogs::remote_image::RemoteCover {
            image: bae_catalogs::remote_image::RemoteImageSet::original(url.to_string()),
            label: bae_catalogs::remote_image::CoverLabel::Lead { release_group: false },
            source: bae_catalogs::remote_image::CoverService::MusicBrainz,
            standing: bae_catalogs::remote_image::CoverStanding::Stated,
        })
        .collect();
    store_fetched_cover_list(db, content_hash, covers).await;
}

/// Link the candidate `content_hash` to a MusicBrainz release and store that a
/// fetch of its covers offered `covers`, in order.
pub async fn store_fetched_cover_list(
    db: &Store,
    content_hash: &str,
    covers: Vec<bae_catalogs::remote_image::RemoteCover>,
) {
    link_candidate(db, content_hash).await;
    let tables = ImportTables::new(db.clone());
    let link = tables
        .candidate_cover_link(content_hash)
        .await
        .unwrap()
        .expect("the candidate was just linked");
    tables.replace_candidate_covers(content_hash, Some((link, covers))).await.unwrap();
}

/// Link the candidate `content_hash` to a MusicBrainz release.
pub async fn link_candidate(db: &Store, content_hash: &str) {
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
            Some(&bae_import_base::ReleaseLink::Pressing(bae_identify::PressingLink {
                record,
                partners: vec![],
            })),
            &[release],
        )
        .await
        .unwrap();
}
