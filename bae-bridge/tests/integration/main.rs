//! bae-bridge's integration tests, one module per area, built as one test
//! binary: the apps' library service over an open library.
//!
//! Run one area with a filter on its module: `scripts/cargo.sh test -p
//! bae-bridge --features test-utils --test integration -- test_live_reads::`.

mod storage_list;
mod test_album_ratings;
mod test_album_sort;
mod test_album_while_importing;
mod test_avatars;
mod test_discogs_switch;
mod test_first_selection;
mod test_import_live_query_reruns;
mod test_import_pane;
mod test_import_selection;
mod test_live_reads;
mod test_person_link;
mod test_resolve_track_ids;
mod test_scan_cost;
mod test_storage_inspector;
mod test_storage_state_machine;
mod test_transfer;

/// Where this release's files are, and whether this device pins them.
pub(crate) async fn release_storage(
    db: &bae_store::Store,
    release_id: &str,
) -> bae_views::album_detail::ReleaseStorageState {
    let detail = bae_records::test_fixtures::test_records(db)
        .find_editor_release(release_id)
        .await
        .unwrap()
        .unwrap()
        .detail;
    bae_views::album_detail::storage_state(detail.remote, detail.pinned)
}

/// Insert an artist + album + a Local release, write its originals under
/// `source_dir` inside `folder`, register the `DbFile` rows and bae's device-local paths. No uploads
/// queued — the test drives the transition itself. Returns (release_id, files).
pub(crate) async fn create_local_release(
    mgr: &bae_app_base::LibraryManager,
    folder: &bae_util::test_files::TestFolder,
    source_dir: &std::path::Path,
    files: &[(&str, &[u8])],
) -> (String, Vec<(String, Vec<u8>)>) {
    create_local_release_in_folder(
        mgr,
        bae_app_base::test_libraries::TEST_RELEASE_FOLDER,
        folder,
        source_dir,
        files,
    )
    .await
}

/// [`create_local_release`] for a release imported from the folder
/// `folder_name`.
pub(crate) async fn create_local_release_in_folder(
    mgr: &bae_app_base::LibraryManager,
    folder_name: &str,
    folder: &bae_util::test_files::TestFolder,
    source_dir: &std::path::Path,
    files: &[(&str, &[u8])],
) -> (String, Vec<(String, Vec<u8>)>) {
    let now = time::UtcDateTime::now();
    // Shared across every release this helper seeds, so only the first call
    // inserts it.
    let person_id = bae_util::test_ids::test_uuid("test-storage-artist");
    if mgr.get_person_by_id(&person_id).await.unwrap().is_none() {
        mgr.insert_person(&bae_records::DbPerson {
            id: person_id.to_string(),
            name: "Artist Name".to_string(),
            sort_name: None,
            discogs_artist_id: None,
            musicbrainz_artist_id: None,
            created_at: now,
        })
        .await
        .unwrap();
    }
    let album = bae_records::DbAlbum {
        title: "Album Title".to_string(),
        ..bae_app_base::test_libraries::test_album()
    };
    let release = bae_records::DbRelease {
        source_folder_name: Some(folder_name.to_string()),
        ..bae_app_base::test_libraries::test_release(&album.id)
    };
    let release_id = release.id.clone();
    let credit = bae_records::DbAlbumPerson::new_test(&album.id, &person_id);
    mgr.insert_album_with_release_and_tracks(&album, &[credit], &release, &[], &[], &[])
        .await
        .unwrap();

    folder.create_folder(source_dir);
    let mut result = Vec::new();
    for (name, data) in files {
        let path = source_dir.join(name);
        folder.write(&path, data);
        let db_file = bae_records::NewReleaseFile::new(
            &release_id,
            name,
            bae_util::content_type::ContentType::Flac,
            bae_records::ReleaseFileRole::Other,
            coven::IdSource::new_id(&coven::UuidIds).to_string(),
            now,
        );
        mgr.add_external_file_for_test(&db_file, &path).await.unwrap();
        result.push((name.to_string(), data.to_vec()));
    }
    (release_id, result)
}
