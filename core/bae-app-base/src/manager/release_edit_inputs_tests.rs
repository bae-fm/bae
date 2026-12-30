//! What a release editor's save and a metadata edit read, and what their
//! writes refuse.

use super::release_edit_tests::{insert_editable_tracks_in, titled};
use crate::manager::tests::*;
use crate::test_libraries::{insert_release, release_editor_over};
use crate::CancellationToken;
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_diagnostics::Diagnostics;

/// A save reads everything it starts from in one statement, and a metadata
/// edit the rows it writes over in another one. Each edit's write runs its
/// statement again: once the release changed, it refuses and writes nothing.
#[tokio::test]
#[expect(clippy::disallowed_methods, reason = "test code: it takes the runtime the test runs on")]
async fn an_edit_reads_its_inputs_once_and_its_write_refuses_a_changed_release() {
    // A bare store. An opened library's own tasks read its store, and the
    // counter below counts each read on it, whoever runs it.
    let (store, temp_dir) = bae_store::test_fixtures::temp_db(crate::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&store);
    let import_tables = bae_import::tables::ImportTables::new(store.clone());
    let catalogs = bae_import::CatalogSessions::new(
        FakeCatalogs::offline().providers(),
        store.clone(),
        bae_preferences::PreferencesRow::new(store.clone()),
        Diagnostics::noop(),
        tokio::runtime::Handle::current(),
    );
    let editor = release_editor_over(
        &store,
        &records,
        &import_tables,
        catalogs,
        &Diagnostics::noop(),
        &CancellationToken::new(),
    );
    let album = create_test_album();
    let release = create_test_release(&album.id);
    records.insert_album(&album).await.unwrap();
    insert_release(&records, &release).await;
    let originals = temp_dir.path().join("originals");
    insert_editable_tracks_in(&records, &originals, &release.id, 2).await;
    let form = editor.open_release_edit(&release.id).await.unwrap();

    let counter = store.track_work_for_test().await.unwrap();
    let inputs = import_tables.read_release_save_inputs(&form).await.unwrap().expect("inputs");
    assert_eq!(counter.take().app_read_statements, 1, "a save's inputs");
    let read = records.find_release_to_edit(&release.id).await.unwrap().expect("the release");
    assert_eq!(counter.take().app_read_statements, 1, "a metadata edit's inputs");
    drop(counter);
    assert_eq!(inputs.seed, form.opened);
    assert_eq!(inputs.release, read);
    assert_eq!(inputs.facts.files.len(), 2);

    let metadata = editor
        .release_metadata_rows_for_test(
            read.album.clone(),
            read.release.clone(),
            &read.tracks,
            &bae_import::ReleaseUserEdit {
                metadata: titled(form.clone(), "Saved Over It").edit.shape().unwrap().metadata,
                facts: read.release.pressing.facts.clone(),
            },
        )
        .unwrap();
    let unchanged = |inputs: bae_import::tables::ReleaseSaveInputs| {
        let (store, form) = (store.clone(), form.clone());
        async move {
            store
                .write(move |sql| {
                    bae_import::tables::release_save_inputs_unchanged_on(&sql, &form, &inputs)
                })
                .await
                .unwrap()
        }
    };
    assert!(unchanged(inputs).await.is_ok(), "nothing changed since the read");
    let inputs = import_tables.read_release_save_inputs(&form).await.unwrap().expect("inputs");
    records.rename_track_for_test(&read.tracks[0].id, "Renamed Elsewhere").await.unwrap();

    let stale = unchanged(inputs).await;
    assert!(matches!(stale, Err(bae_records::ReleaseEditRefusal::Stale)), "{stale:?}");
    let refused = records.update_release_metadata_user_edit(metadata, read).await;
    assert!(
        matches!(
            refused,
            Err(bae_store::WriteError::Refused(bae_records::ReleaseEditRefusal::Stale))
        ),
        "{refused:?}"
    );
    let held = editor.open_release_edit(&release.id).await.unwrap();
    assert_ne!(held.opened.edit.album_title, "Saved Over It");
}
