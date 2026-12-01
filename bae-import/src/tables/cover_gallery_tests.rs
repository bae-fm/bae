//! A candidate's cover picker over the tables: the pictures its audio embeds,
//! counting the files that hold each, and the cover its draft chose.

use super::*;

/// A candidate's picker lists the pictures its tags embed, counting the audio
/// files that hold each, and names the one its draft chose.
#[tokio::test(flavor = "multi_thread")]
async fn a_candidates_picker_lists_its_embedded_pictures_and_names_its_chosen_one() {
    use crate::tables::folder_scans::tag_snapshot::tests::{
        scanned_tagged_candidate, snapshot_pictures, tag_snapshot,
    };
    use bae_catalogs::remote_image::CoverImageType;
    let (db, _tmp, root) = crate::tables::tests::watched_root().await;
    let tables = ImportTables::new(db.clone());
    let (candidate, generation) = scanned_tagged_candidate(&db, &root).await;
    let key = crate::CandidateKey::folder(&candidate.path);
    let snapshot = tag_snapshot(generation, 0);
    let hash = candidate.files.content_hash();
    let draft = tables.load_import_candidate_pane_rows(&hash).await.unwrap().draft;
    let (front, back) = snapshot_pictures();
    tables
        .apply_file_metadata(
            &key,
            &crate::CandidateAsRead {
                content_hash: hash,
                file_edit_revision: 0,
                metadata_revision: 0,
            },
            &snapshot,
            &draft,
            Some(&crate::cover_art::PreparedCover::Embedded(back.hash.clone())),
        )
        .await
        .unwrap();
    let mut live = tables
        .subscribe_cover_gallery(Some(CoverGalleryRequest { candidate: key.clone(), focus: None }));

    let gallery = loop {
        let event = live.next_inline().await.expect("the read runs");
        if event.request.as_ref().map(|request| &request.candidate) == Some(&key) {
            break event.result.unwrap().expect("the live query answers the request");
        }
    };

    let embedded: Vec<_> = gallery
        .embedded_covers()
        .iter()
        .map(|item| match &item.label {
            GalleryLabel::Embedded { picture_type, file_count, .. } => {
                (item.key.clone(), *picture_type, *file_count)
            }
            other => panic!("an embedded entry is labelled {other:?}"),
        })
        .collect();
    assert_eq!(
        embedded,
        [
            (CoverKey::Embedded(front.hash.clone()), CoverImageType::Front, 2),
            (CoverKey::Embedded(back.hash.clone()), CoverImageType::Back, 1),
        ]
    );
    assert_eq!(gallery.chosen, Some(CoverKey::Embedded(back.hash.clone())));
    assert!(matches!(
        &gallery.embedded_covers()[1].image,
        CoverImageSource::Import(crate::ImportPicture::Embedded { candidate, hash })
            if *candidate == key && *hash == back.hash
    ));
}
