//! The page a release editor's Discogs data notice opens, beside each form the
//! editor holds.

use super::release_edit_tests::titled;
use super::*;
use crate::manager::tests::*;
use bae_catalogs::catalog::LookupCatalog;
use bae_catalogs::records::{LookupRef, ReleaseRecord};

const VALUES_PAGE: &str = "https://www.discogs.com/master/9";
const RECORD_PAGE: &str = "https://www.discogs.com/release/77";

/// A library release saved with values from the Discogs page `values_page` and
/// the record of the Discogs release 77, and the editor's form opened on it.
async fn saved_from_discogs(
    manager: &LibraryManager,
    editor: &bae_import::ReleaseEditor,
    values_page: Option<&str>,
) -> bae_import::ReleaseEditForm {
    let album = create_test_album();
    let release = create_test_release(&album.id);
    manager.records.insert_album(&album).await.unwrap();
    insert_release(manager, &release).await;
    let form = editor.open_release_edit(&release.id).await.unwrap();
    let values = editor.clear_release_edit(form.clone()).await.unwrap().applied.unwrap();
    let applied = bae_import::AppliedCatalog {
        values: bae_import::AppliedValues {
            discogs_page: values_page.map(|page| page.parse().unwrap()),
            ..values
        },
        records: vec![ReleaseRecord::of_lookup(
            &LookupRef::new(LookupCatalog::Discogs, "77"),
            None,
        )],
    };
    let mut applying = form.clone().applying(applied);
    applying.edit = titled(form, "Album Title").edit;
    editor
        .save_release_edit(
            applying,
            bae_import::GonePick::Unpick,
            bae_import::LostTrackData::Refuse,
            None,
        )
        .await
        .unwrap()
}

/// The page the editor's head gives the notice beside `form`.
async fn notice_page(
    editor: &bae_import::ReleaseEditor,
    form: &bae_import::ReleaseEditForm,
) -> Option<String> {
    let head = editor.subscribe_release_edit_head();
    head.set(Some(form.clone())).unwrap();
    let head = head.next().await.unwrap().expect("the release has a head");
    head.discogs_page.map(String::from)
}

#[tokio::test]
async fn the_editor_keeps_the_values_page_after_unlink_and_drops_it_with_other_values() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let form = saved_from_discogs(manager, editor, Some(VALUES_PAGE)).await;

    assert_eq!(notice_page(editor, &form).await.as_deref(), Some(VALUES_PAGE));
    assert_eq!(notice_page(editor, &form.clone().unlinked()).await.as_deref(), Some(VALUES_PAGE));
    let cleared = editor.clear_release_edit(form).await.unwrap();
    assert_eq!(notice_page(editor, &cleared).await, None);
}

#[tokio::test]
async fn a_cover_from_discogs_gives_the_editor_the_record_s_page() {
    let (test, _temp_dir) = setup_test_manager().await;
    let manager = test.library.manager();
    let editor = &test.library.release_editor();
    let form = saved_from_discogs(manager, editor, None).await;
    assert_eq!(notice_page(editor, &form).await, None);

    let mut cover = bae_records::test_fixtures::test_cover(&form.release_id, b"cover");
    cover.picture = bae_records::NewCoverPicture::Original {
        bytes: b"cover".to_vec(),
        catalog: bae_catalogs::catalog::Catalog::Discogs,
        url: "https://images.example/front".to_string(),
    };
    manager.records.write_cover(cover).await.unwrap();

    assert_eq!(notice_page(editor, &form).await.as_deref(), Some(RECORD_PAGE));
}
