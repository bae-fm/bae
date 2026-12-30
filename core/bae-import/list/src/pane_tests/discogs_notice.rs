//! The page the Discogs data notice of a candidate's draft opens.

use super::*;
use bae_catalogs::catalog::Catalog;
use bae_catalogs::records::LookupRef;
use bae_import_base::cover_art::PreparedCover;

/// The Discogs release 77, filed under the master 9.
fn discogs_release() -> bae_catalogs::source_release::SourceRelease {
    bae_catalogs::payloads::ReleasePayloads::for_test(
        LookupRef::new(LookupCatalog::Discogs, "77"),
        serde_json::json!({ "id": 77, "title": "Album Title", "master_id": 9 }).to_string(),
        Vec::new(),
    )
    .extract()
    .unwrap()
}

/// A scanned folder linked to `release`, its draft as `provenance` says it was
/// read.
async fn linked_to(
    db: &Store,
    root: &std::path::Path,
    release: bae_catalogs::source_release::SourceRelease,
    record: LookupRef,
    provenance: MetadataProvenance,
) -> bae_import_base::folder_scanner::FolderCandidate {
    let candidate = scanned(db, root, "Album").await;
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let hash = candidate.files.content_hash();
    tables.save_source_release(&release).await.unwrap();
    let draft = tables.load_import_candidate_pane_rows(&hash).await.unwrap().draft.release_edit();
    tables.replace_metadata(&hash, &candidate.key(), &draft, Some(&provenance), &[]).await.unwrap();
    tables
        .replace_link(
            &hash,
            Some(&bae_import_base::ReleaseLink::Pressing(bae_identify::PressingLink {
                record,
                partners: vec![],
            })),
            &[],
        )
        .await
        .unwrap();
    candidate
}

async fn discogs_page(
    db: &Store,
    candidate: &bae_import_base::folder_scanner::FolderCandidate,
) -> Option<String> {
    let detail = crate::ImportList::new(db.clone())
        .load_import_candidate(&candidate.key())
        .await
        .unwrap()
        .expect("the scanned candidate has a pane");
    detail
        .draft()
        .expect("a candidate not imported holds a draft")
        .discogs_page
        .clone()
        .map(String::from)
}

#[tokio::test]
async fn a_draft_read_from_discogs_keeps_the_release_s_page_after_an_edit() {
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let record = LookupRef::new(LookupCatalog::Discogs, "77");
    let candidate = linked_to(
        &db,
        &root,
        discogs_release(),
        record.clone(),
        MetadataProvenance::ExternalRelease { record },
    )
    .await;
    bae_import_tables::import_state::tests::PaneControls::of(&db, &candidate)
        .type_field(
            &candidate.files.content_hash(),
            bae_import_base::CandidateEditField::AlbumTitle,
            "Edited Album",
        )
        .await
        .unwrap();

    assert_eq!(
        discogs_page(&db, &candidate).await.as_deref(),
        Some("https://www.discogs.com/release/77")
    );
}

#[tokio::test]
async fn a_draft_read_from_musicbrainz_that_took_nothing_from_discogs_has_no_page() {
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let record = LookupRef::new(LookupCatalog::MusicBrainz, "mb-linked");
    let release = bae_catalogs::payloads::ReleasePayloads::for_test(
        record.clone(),
        musicbrainz_release_linked_out("mb-linked", "mb-group").to_string(),
        Vec::new(),
    )
    .extract()
    .unwrap();
    let candidate = linked_to(
        &db,
        &root,
        release,
        record.clone(),
        MetadataProvenance::ExternalRelease { record },
    )
    .await;

    assert_eq!(discogs_page(&db, &candidate).await, None);
}

#[tokio::test]
async fn a_draft_read_from_tags_has_the_record_s_page_once_its_cover_is_from_discogs() {
    let (db, _tmp, root) = watched_root_over(crate::TEST_SCHEMA).await;
    let candidate = linked_to(
        &db,
        &root,
        discogs_release(),
        LookupRef::new(LookupCatalog::Discogs, "77"),
        MetadataProvenance::FileMetadata,
    )
    .await;
    assert_eq!(discogs_page(&db, &candidate).await, None);

    bae_import_tables::import_state::tests::PaneControls::of(&db, &candidate)
        .choose_cover(
            &candidate.files.content_hash(),
            &PreparedCover::Remote {
                image: bae_catalogs::remote_image::RemoteImageSet::with_copies(
                    "https://example.invalid/front".to_string(),
                    Vec::new(),
                ),
                source: Catalog::Discogs,
                fetched: bae_catalogs::remote_image::RemoteImage {
                    bytes: vec![1, 2, 3],
                    content_type: bae_util::content_type::ContentType::Jpeg,
                },
                pick_fetch: None,
            },
        )
        .await
        .unwrap();

    assert_eq!(
        discogs_page(&db, &candidate).await.as_deref(),
        Some("https://www.discogs.com/release/77")
    );
}
