//! What a pick does to the ids of the draft's label and barcode rows, which a
//! change and a removal name their row by.

use super::*;
use crate::handle::tests::*;
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_catalogs::test_releases::seed_discogs_pressing_printed_with;
use bae_util::test_files::TestFolder;

const RELEASE: &str = "70000103";
const CODES: [&str; 2] = ["5 012345 678900", "0 12345 67890 5"];

/// A candidate picked as a Discogs release that states one label and two
/// barcodes.
async fn picked_release() -> (ImportServiceHandle, TestFolder, crate::CandidateKey) {
    let fakes = FakeCatalogs::offline();
    let (handle, tmp, key, _hash) =
        pane_fixture_with(fakes.providers(), bae_util::http::Http::for_test()).await;
    handle
        .services
        .catalogs
        .store_discogs_key("test-discogs-token", bae_preferences::DiscogsValidation::Valid)
        .await
        .unwrap();
    seed_discogs_pressing_printed_with(&fakes, RELEASE, "Label Name", "CAT-1", &CODES);
    pick_release(&handle, &key).await;
    (handle, tmp, key)
}

async fn pick_release(handle: &ImportServiceHandle, key: &crate::CandidateKey) {
    handle
        .select_candidate_release(
            key.clone(),
            bae_identify::PressingLink {
                record: bae_catalogs::records::LookupRef::new(
                    bae_catalogs::catalog::LookupCatalog::Discogs,
                    RELEASE.to_string(),
                ),
                partners: vec![],
            },
            crate::CatalogApplySteps::unread(),
        )
        .await
        .unwrap();
}

async fn pressing(
    handle: &ImportServiceHandle,
    key: &crate::CandidateKey,
) -> crate::RawPressingEdit {
    pane(handle, key).await.draft().unwrap().metadata_draft.pressing.clone()
}

async fn edit(
    handle: &ImportServiceHandle,
    key: &crate::CandidateKey,
    edit: crate::DraftFieldEdit,
) {
    handle.set_candidate_edit_field(key, edit).await.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn a_removal_of_a_renamed_label_leaves_the_label_a_pick_restores() {
    let (handle, _tmp, key) = picked_release().await;
    let id = pressing(&handle, &key).await.labels[0].id.clone();

    let name = crate::LabelChange::Name { id: id.clone(), name: "Other Label".to_string() };
    edit(&handle, &key, crate::DraftFieldEdit::Pressing(crate::PressingChange::Labels(vec![name])))
        .await;
    pick_release(&handle, &key).await;
    let removal = crate::LabelChange::Remove { id };
    edit(
        &handle,
        &key,
        crate::DraftFieldEdit::Pressing(crate::PressingChange::Labels(vec![removal])),
    )
    .await;

    let labels = pressing(&handle, &key).await.labels;
    shut_down(handle).await;
    assert_eq!(labels.iter().map(|row| &*row.name).collect::<Vec<_>>(), ["Label Name"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_removal_of_a_retyped_barcode_leaves_the_barcode_a_pick_restores() {
    let (handle, _tmp, key) = picked_release().await;
    let id = pressing(&handle, &key).await.barcodes[0].id.clone();

    let code = crate::BarcodeChange::Code { id: id.clone(), code: "4 006381 333931".to_string() };
    edit(
        &handle,
        &key,
        crate::DraftFieldEdit::Pressing(crate::PressingChange::Barcodes(vec![code])),
    )
    .await;
    pick_release(&handle, &key).await;
    let removal = crate::BarcodeChange::Remove { id };
    edit(
        &handle,
        &key,
        crate::DraftFieldEdit::Pressing(crate::PressingChange::Barcodes(vec![removal])),
    )
    .await;

    let barcodes = pressing(&handle, &key).await.barcodes;
    shut_down(handle).await;
    assert_eq!(barcodes.iter().map(|row| &*row.code).collect::<Vec<_>>(), CODES);
}

#[tokio::test(flavor = "multi_thread")]
async fn picking_the_same_release_again_keeps_its_rows_ids() {
    let (handle, _tmp, key) = picked_release().await;
    let first = pressing(&handle, &key).await;

    pick_release(&handle, &key).await;

    let second = pressing(&handle, &key).await;
    shut_down(handle).await;
    assert_eq!(second.labels, first.labels);
    assert_eq!(second.barcodes, first.barcodes);
}
