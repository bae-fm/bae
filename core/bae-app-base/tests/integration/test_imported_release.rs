//! What the library shows of a release an import writes: the release editor's
//! copy of an imported release, and the artists the import created. Each test
//! opens a library, starts its import service, and imports folders through the service's handle the way the import pane
//! does: the folder's watched root is read, its draft is read from its own
//! tags, and the import is asked for.

use bae_app_base::test_libraries::TestLibrary;
use bae_import::{CandidateKey, ImportServiceHandle};
use bae_util::test_files::TestFolder;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// A library and the import service started over it.
struct ImportingLibrary {
    library: TestLibrary,
    import: ImportServiceHandle,
    temp: TestFolder,
}

impl ImportingLibrary {
    async fn open() -> Self {
        Self::asking(
            bae_catalogs::fake_catalogs::FakeCatalogs::offline().providers(),
            bae_util::http::Http::for_test(),
        )
        .await
    }

    /// A library asking `providers`, which were built on `http`.
    async fn asking(
        providers: bae_catalogs::providers::Providers,
        http: bae_util::http::Http,
    ) -> Self {
        let temp = TestFolder::new();
        let database = bae_store::Store::new_test(
            bae_app_base::SCHEMA,
            temp.path(),
            Arc::new(coven::SystemClock),
        )
        .await;
        let library = TestLibrary::open(
            database,
            bae_app_dir::AppDir::under_home(temp.path()).unwrap(),
            providers,
            http,
        )
        .await;
        let import = library.start_import().await.unwrap();
        Self { library, import, temp }
    }

    /// A folder named `name` under the watched root `root`, holding two
    /// FLACs and a cover, read by the import service. The folder's files
    /// carry a modification time no other folder's has, so two folders of
    /// the same fixtures are not one release's files.
    async fn scanned_folder(&self, root: &str, name: &str) -> CandidateKey {
        static FOLDERS_BUILT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let modified = std::time::UNIX_EPOCH
            + std::time::Duration::from_secs(
                1_700_000_000 + FOLDERS_BUILT.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            );
        let root = self.temp.path().join(root);
        let folder = root.join(name);
        self.temp.create_folder(&folder);
        let fixtures = bae_import::test_fixtures::flac_dir();
        for (index, fixture) in ["01 Test Track 1.flac", "02 Test Track 2.flac"].iter().enumerate()
        {
            let path = folder.join(format!("{:02} Track.flac", index + 1));
            self.temp.copy_fixture(fixtures.join(fixture), &path);
            set_modified(&self.temp, &path, modified);
        }
        let cover = folder.join("cover.jpg");
        self.temp.write(&cover, cover_jpeg());
        set_modified(&self.temp, &cover, modified);
        self.import.add_watched_folder(root.clone()).await.unwrap();
        self.import.refresh_watched_folder(root).await.unwrap();
        CandidateKey::folder(&folder)
    }

    /// [`Self::scanned_folder`] with its draft read from its own tags and
    /// `artist` as its album artist: ready to import.
    async fn importable_folder(&self, root: &str, name: &str, artist: &str) -> CandidateKey {
        let key = self.scanned_folder(root, name).await;
        self.import.select_candidate_file_tags(key.clone()).await.unwrap();
        self.import
            .set_candidate_album_people(
                &key,
                vec![bae_import::Credited::plain(bae_import::PersonAssignment::named(artist))],
            )
            .await
            .unwrap();
        key
    }

    /// Import `key` and wait for its outcome.
    async fn import(&self, key: &CandidateKey) -> Result<(String, String), String> {
        let import_id = self.import.start_import(key).await.unwrap().expect_queued();
        bae_import::test_imports::try_wait_for_import_complete(
            &mut self.import.subscribe_import(import_id),
        )
        .await
    }

    /// One candidate as the pane reads it.
    async fn pane(&self, key: &CandidateKey) -> bae_import::ImportCandidateDetail {
        self.import.load_candidate(key).await.unwrap().expect("the candidate reads back")
    }

    /// The release editor's draft of `release_id`, as it opens.
    async fn release_edit(&self, release_id: &str) -> bae_import::ReleaseEditParts {
        let editor = &self.library.release_editor();
        let form = editor.open_release_edit(release_id).await.unwrap();
        editor.release_edit_parts(&form).await
    }

    /// Stop the import service, which joins its threads, off the runtime.
    async fn shut_down(self) {
        let import = self.import;
        bae_util::test_spawn::on_blocking_pool(move || import.stop_and_join()).await;
    }
}

fn cover_jpeg() -> Vec<u8> {
    let image = image::RgbImage::from_pixel(16, 16, image::Rgb([90, 30, 160]));
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image)
        .write_to(&mut bytes, image::ImageFormat::Jpeg)
        .expect("encode cover jpeg");
    bytes.into_inner()
}

fn set_modified(folder: &TestFolder, path: &Path, modified: std::time::SystemTime) {
    folder
        .open_with(path, std::fs::OpenOptions::new().write(true))
        .set_modified(modified)
        .expect("set the file's modification time");
}

// ── The release editor's copy of an imported release ────────────────────────

/// Folders picked from different roots import as one release, each folder a
/// disc, and separating the combination afterwards leaves the release as it
/// was imported and the folders on disk.
#[tokio::test(flavor = "multi_thread")]
async fn selected_folders_from_different_roots_import_as_one_release() {
    let fixture = ImportingLibrary::open().await;
    let first_key = fixture.scanned_folder("first", "Volume B").await;
    let second_key = fixture.scanned_folder("second", "Volume A").await;
    let spare_key = fixture.scanned_folder("spare", "Volume C").await;
    let original_paths: Vec<PathBuf> = [&first_key, &second_key]
        .into_iter()
        .flat_map(|key| {
            let folder = key.test_folder();
            ["01 Track.flac", "02 Track.flac"].map(|name| folder.join(name))
        })
        .collect();
    // Combining takes the selection, not an order: core plays the folders in
    // key order and names the release after the first of them.
    let mut ordered = [first_key.clone(), second_key.clone()];
    ordered.sort();
    let leading = if ordered[0] == first_key { "Volume B" } else { "Volume A" };
    let key = fixture
        .import
        .combine_candidates(vec![second_key.clone(), first_key.clone()])
        .await
        .unwrap();
    assert_eq!(
        fixture.import.candidate_source_folders(&key).await.unwrap(),
        ordered.iter().map(CandidateKey::test_folder).collect::<Vec<_>>()
    );
    assert!(fixture
        .import
        .get_release_candidate(&key)
        .await
        .unwrap()
        .is_some_and(|candidate| candidate.grouping.as_ref() == Some(&key)));
    assert!(fixture.import.get_release_candidate(&first_key).await.unwrap().is_none());
    assert!(fixture.import.get_release_candidate(&second_key).await.unwrap().is_none());
    assert_eq!(fixture.pane(&key).await.draft().unwrap().metadata_draft.album_title, leading);
    // A combined key is not a folder to combine again; separating it first is.
    // Every folder key sorts ahead of the combination key, so the folder in
    // this selection is the one loaded first and the combination is what the
    // call stops on.
    assert!(fixture
        .import
        .combine_candidates(vec![key.clone(), spare_key.clone()])
        .await
        .unwrap_err()
        .to_string()
        .contains("separate an existing combination before combining its folders again"));
    fixture.import.select_candidate_file_tags(key.clone()).await.unwrap();
    fixture
        .import
        .set_candidate_edit_field(
            &key,
            bae_import::DraftFieldEdit::Text {
                field: bae_import::CandidateEditField::AlbumTitle,
                value: "Collected Volumes".into(),
            },
        )
        .await
        .unwrap();
    fixture
        .import
        .set_candidate_album_people(
            &key,
            vec![bae_import::Credited::plain(bae_import::PersonAssignment::named(
                "Combined Artist",
            ))],
        )
        .await
        .unwrap();
    let projected = fixture.pane(&key).await;
    assert_eq!(projected.draft().unwrap().metadata_draft.tracks.len(), 4);
    assert_eq!(
        projected
            .draft()
            .unwrap()
            .mapping
            .track_sides
            .iter()
            .flatten()
            .map(|side| side.side.clone())
            .collect::<Vec<_>>(),
        [
            bae_types::mediums::TrackSide::Disc { disc: 1 },
            bae_types::mediums::TrackSide::Disc { disc: 2 }
        ],
        "each folder is a disc"
    );

    let (release_id, _) = fixture
        .import(&key)
        .await
        .unwrap_or_else(|error| panic!("combined import failed: {error}"));

    let form = fixture.library.release_editor().open_release_edit(&release_id).await.unwrap();
    assert_eq!(form.edit.album_title, "Collected Volumes");
    assert_eq!(form.edit.tracks.len(), 4);
    let imported = fixture.release_edit(&release_id).await;
    let disc = |disc| bae_types::mediums::TrackSide::Disc { disc };
    assert_eq!(
        imported
            .sides
            .iter()
            .flatten()
            .flat_map(|side| side.rows().map(|row| (side.side.clone(), row.position.as_str())))
            .collect::<Vec<_>>(),
        [(disc(1), "1"), (disc(1), "2"), (disc(2), "1"), (disc(2), "2")]
    );
    assert!(fixture.pane(&key).await.is_added());
    fixture.import.separate_candidate(&key).await.unwrap();
    assert_eq!(
        fixture.release_edit(&release_id).await,
        imported,
        "separating source folders preserves the imported copy"
    );
    assert!(original_paths.iter().all(|path| fixture.temp.metadata(path).is_file()));
    fixture.shut_down().await;
}

/// The editor's draft of an imported release lists the images bae can show
/// that the folder held, each with the id the library reads it by and its
/// own name.
#[tokio::test(flavor = "multi_thread")]
async fn an_imported_release_edit_lists_the_folders_images() {
    let fixture = ImportingLibrary::open().await;
    let key = fixture.importable_folder("watched", "Album", "Fixture Artist").await;
    let (release_id, _) =
        fixture.import(&key).await.unwrap_or_else(|error| panic!("import failed: {error}"));

    let draft = fixture.release_edit(&release_id).await;

    let images = draft.images.expect("the release holds its folder's cover image");
    assert_eq!(images.iter().map(|image| image.name.as_str()).collect::<Vec<_>>(), ["cover.jpg"]);
    assert!(!images[0].file_id.is_empty());
    fixture.shut_down().await;
}

/// An imported candidate holds no draft: an edit of it is refused as an
/// import of those files would be, and the library release stays as the
/// import wrote it.
#[tokio::test(flavor = "multi_thread")]
async fn editing_an_imported_candidate_is_refused_and_leaves_its_release() {
    let fixture = ImportingLibrary::open().await;
    let key = fixture.importable_folder("watched", "Album", "Fixture Artist").await;
    let (release_id, _) =
        fixture.import(&key).await.unwrap_or_else(|error| panic!("import failed: {error}"));
    let release_before = fixture.release_edit(&release_id).await;

    let refused = fixture
        .import
        .set_candidate_edit_field(
            &key,
            bae_import::DraftFieldEdit::Text {
                field: bae_import::CandidateEditField::AlbumTitle,
                value: "Edited candidate".into(),
            },
        )
        .await;
    assert_eq!(
        refused.map_err(|error| error.to_string()),
        Err(bae_import::ImportError::FilesAlreadyImported { release_id: release_id.clone() }
            .to_string())
    );
    assert_eq!(fixture.release_edit(&release_id).await, release_before);
    fixture.shut_down().await;
}

// ── The artists an import creates ───────────────────────────────────────────

/// The library's name lookup finds the track artist that a Discogs import
/// creates, with the picture that the library downloads after the import: the
/// one Commons has for the Wikidata item their Discogs record names.
#[tokio::test(flavor = "multi_thread")]
async fn an_imported_artist_has_its_picture() {
    let images = bae_catalogs::test_image_host::RemoteImageHost::start().await;
    let http = bae_util::http::Http::for_test()
        .serve(bae_catalogs::test_image_host::TEST_IMAGE_HOST, images.origin())
        .serve("commons.wikimedia.org", images.origin());
    let fakes = bae_catalogs::fake_catalogs::FakeCatalogs::over(http.clone());
    let fixture = ImportingLibrary::asking(fakes.providers(), http).await;
    fixture
        .library
        .catalogs()
        .store_discogs_key("test-discogs-token", bae_preferences::DiscogsValidation::Valid)
        .await
        .unwrap();
    let key = fixture.scanned_folder("watched", "Album").await;
    fixture.import.select_candidate_file_tags(key.clone()).await.unwrap();

    let numeric_id =
        || (coven::IdSource::new_id(&coven::UuidIds).as_u128() % u128::from(u64::MAX)) as u64;
    let album_person_id = numeric_id();
    let track_person_id = numeric_id();
    let source_release_id = numeric_id().to_string();
    fakes.seed_discogs_release(
        &source_release_id,
        serde_json::json!({
            "id": source_release_id.parse::<u64>().unwrap(),
            "title": "Album Title",
            "year": 2020,
            "formats": [{ "name": "CD" }],
            "artists": [{ "id": album_person_id, "name": "Album Artist" }],
            "tracklist": [
                {
                    "position": "1",
                    "title": "Track One",
                    "duration": "0:01",
                    "artists": [{ "id": track_person_id, "name": "Track Artist" }],
                },
                { "position": "2", "title": "Track Two", "duration": "0:01" },
            ],
        })
        .to_string(),
    );
    fakes.seed_discogs_page_lookup(&[(
        bae_catalogs::musicbrainz::DiscogsPage::Release(source_release_id.clone()),
        None,
    )]);
    fixture
        .import
        .select_candidate_release(
            key.clone(),
            bae_identify::PressingLink {
                record: bae_catalogs::records::LookupRef::new(
                    bae_catalogs::catalog::LookupCatalog::Discogs,
                    source_release_id,
                ),
                partners: vec![],
            },
            bae_import::CatalogApplySteps::unread(),
        )
        .await
        .unwrap();
    // The test's own file name and Wikidata item, so no other test's kept
    // answer or picture is read.
    let item = format!("Q{track_person_id}");
    let file = format!("Picture-{track_person_id}.png");
    images.serve_image(
        &format!("/wiki/Special:FilePath/{file}"),
        bae_catalogs::test_image_host::cover_png(),
    );
    fakes.seed_discogs_artist_absent(&album_person_id.to_string());
    fakes.seed_discogs_artist(
        &track_person_id.to_string(),
        serde_json::json!({
            "id": track_person_id,
            "name": "Track Artist",
            "urls": [format!("https://www.wikidata.org/wiki/{item}")],
        })
        .to_string(),
    );
    let claim = serde_json::json!({ "mainsnak": {
        "snaktype": "value",
        "property": "P18",
        "datavalue": { "value": file, "type": "string" },
        "datatype": "commonsMedia",
    }, "type": "statement", "rank": "normal" });
    let entity = serde_json::json!({
        "type": "item",
        "id": item,
        "claims": { "P18": [claim] },
        "sitelinks": {},
    });
    fakes.seed_wikidata_person(
        &item,
        serde_json::json!({ "entities": { item.clone(): entity } }).to_string(),
    );

    let downloads = fixture.library.start_person_downloads().await;
    fixture.import(&key).await.unwrap_or_else(|error| panic!("import failed: {error}"));
    fixture.library.records().people_downloaded_for_test().await;
    downloads.close().await;

    let found = fixture.library.records().people_going_by("Track Artist").await.unwrap();
    let artist = found
        .into_iter()
        .find(|artist| artist.discogs_artist_id.as_deref() == Some(&track_person_id.to_string()))
        .expect("the library holds the track artist");
    let version = bae_records::test_fixtures::stored_image_version(
        fixture.library.records(),
        bae_records::synced::PERSON_IMAGES_NAMESPACE,
        &artist.id,
    )
    .await;
    let image = bae_records::person_image_ref(&artist.id, Some(version))
        .expect("the found artist has a picture");
    let bytes = fixture
        .library
        .records()
        .read_image_bytes(&image, None, fixture.library.files())
        .await
        .unwrap();
    assert!(bytes.is_some_and(|bytes| !bytes.is_empty()), "the picture's bytes read back");
    fixture.shut_down().await;
}
