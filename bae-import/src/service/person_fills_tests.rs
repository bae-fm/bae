//! The data of the people an import creates: imports of a Discogs pick that
//! fetch each new person's picture once, store it as bae stores images, keep
//! a library person's own, say while they look people up, and fail before any
//! row, naming the person, when a picture fails to download or a source can't
//! be reached.

use crate::handle::tests::{
    await_import_outcome, make_person, picked_stored_candidate_with, shut_down, StoredCandidate,
};
use crate::{ImportEvent, ImportServiceHandle};
use bae_catalogs::fake_catalogs::FakeCatalogs;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;

/// A candidate picked from a Discogs release crediting an album artist and a
/// track artist, whose artist documents Discogs has not been asked for:
/// Discogs has neither until the test seeds them.
pub(crate) struct DiscogsPick {
    pub(crate) handle: ImportServiceHandle,
    /// The store the handle was started over.
    pub(crate) db: bae_store::Store,
    /// The catalog fakes the library asks, which the test seeds.
    fakes: FakeCatalogs,
    pub(crate) tmp: TestFolder,
    pub(crate) key: crate::CandidateKey,
    pub(crate) images: bae_catalogs::test_image_host::RemoteImageHost,
    album_person_id: String,
    track_person_id: String,
    /// Where the track artist's picture is served on the image host.
    pub(crate) picture_path: String,
}

impl DiscogsPick {
    /// Discogs' artist documents: none for the album artist, and for the
    /// track artist one whose primary image is `picture_url`.
    pub(crate) fn seed_people(&self, picture_url: String) {
        self.fakes.seed_discogs_artist_image(&self.album_person_id, None);
        self.fakes.seed_discogs_artist_image(&self.track_person_id, Some(picture_url));
    }

    async fn import(&self) -> Result<(String, String), String> {
        let mut events = self.handle.every_event();
        let import_id = self.handle.start_import(&self.key).await.unwrap().expect_queued();
        await_import_outcome(&mut events, &import_id).await
    }

    /// The library artist the release's first track credits as the track
    /// artist.
    async fn track_person(&self, release_id: &str) -> bae_records::DbPerson {
        let first_track = bae_records::test_fixtures::test_records(&self.db)
            .get_tracks_for_release(release_id)
            .await
            .unwrap()
            .into_iter()
            .next()
            .expect("the imported release has its first track");
        bae_records::test_fixtures::test_records(&self.db)
            .get_shown_people_for_track(&first_track.id)
            .await
            .unwrap()
            .into_iter()
            .find(|artist| {
                artist.artist.discogs_artist_id.as_deref() == Some(&self.track_person_id)
            })
            .expect("the imported track credits the Discogs track artist")
            .artist
    }

    /// The bytes of the picture the library holds for `person_id`, if any.
    async fn picture_of(&self, person_id: &str) -> Option<Vec<u8>> {
        let db = &self.db;
        let records = bae_records::test_fixtures::test_records(db);
        let file = records
            .library_image_file(person_id, &bae_records::LibraryImageType::Artist)
            .await
            .unwrap()?;
        Some(db.read_file(&file, &bae_util::test_files::lease()).await.unwrap())
    }
}

/// A picture larger than bae stores, as a PNG: 1200 by 800 pixels.
pub(crate) fn large_picture() -> Vec<u8> {
    let image = image::RgbImage::from_pixel(1200, 800, image::Rgb([90, 30, 160]));
    let mut bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image)
        .write_to(&mut bytes, image::ImageFormat::Png)
        .expect("the picture encodes");
    bytes.into_inner()
}

/// That `stored` is [`large_picture`] as bae stores it: a JPEG downscaled to
/// 600 pixels on its longer side.
fn assert_stored_large_picture(stored: Option<Vec<u8>>) {
    let stored = stored.expect("the imported artist has a picture");
    assert_eq!(
        image::guess_format(&stored).expect("the stored picture has a format"),
        image::ImageFormat::Jpeg,
        "the stored picture is a JPEG"
    );
    let decoded = image::load_from_memory(&stored).expect("the stored picture decodes");
    assert_eq!(
        (decoded.width(), decoded.height()),
        (600, 400),
        "the stored picture is downscaled to 600 pixels on its longer side"
    );
}

pub(crate) async fn picked_discogs_release() -> DiscogsPick {
    let images = bae_catalogs::test_image_host::RemoteImageHost::start().await;
    let http = bae_util::http::Http::for_test()
        .serve(bae_catalogs::test_image_host::TEST_IMAGE_HOST, images.origin());
    let fakes = FakeCatalogs::over(http.clone());
    let StoredCandidate { handle, parts, db, key, tmp, .. } =
        picked_stored_candidate_with(fakes.providers(), http).await;
    parts
        .catalogs()
        .store_discogs_key("test-discogs-token", bae_preferences::DiscogsValidation::Valid)
        .await
        .unwrap();

    let numeric_id =
        || (coven::IdSource::new_id(&coven::UuidIds).as_u128() % u128::from(u64::MAX)) as u64;
    let album_person_id = numeric_id();
    let track_person_id = numeric_id();
    let source_release_id = numeric_id().to_string();
    let raw_release = serde_json::json!({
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
    .to_string();
    bae_catalogs::discogs::documents::parse_discogs_release_json(&raw_release)
        .expect("the rendered Discogs release parses");
    fakes.seed_discogs_release(&source_release_id, raw_release);
    fakes.seed_discogs_page_lookup(&[(
        bae_catalogs::musicbrainz::DiscogsPage::Release(source_release_id.clone()),
        None,
    )]);

    handle
        .select_candidate_release(
            key.clone(),
            bae_identify::PressingLink {
                record: bae_catalogs::records::LookupRef::new(
                    bae_catalogs::catalog::LookupCatalog::Discogs,
                    source_release_id,
                ),
                partners: vec![],
            },
            crate::CatalogApplySteps::unread(),
        )
        .await
        .expect("the pick asks Discogs for no artist");

    DiscogsPick {
        handle,
        db,
        fakes,
        tmp,
        key,
        images,
        album_person_id: album_person_id.to_string(),
        track_person_id: track_person_id.to_string(),
        picture_path: format!("/discogs-artist-{}.png", coven::IdSource::new_id(&coven::UuidIds)),
    }
}

/// The pick asks for no picture; the import fetches the new track artist's
/// once and stores it as bae stores every image, a JPEG at most 600 pixels
/// on its longer side, whatever Discogs served.
#[tokio::test(flavor = "multi_thread")]
async fn a_pick_fetches_no_artist_picture_and_the_import_stores_each_as_a_600_pixel_jpeg() {
    let pick = picked_discogs_release().await;
    let picture_url = pick.images.serve_image(&pick.picture_path, large_picture());
    assert_eq!(pick.images.requests(&pick.picture_path), 0, "the pick downloads no artist picture");

    pick.seed_people(picture_url);
    let (release_id, _album_id) =
        pick.import().await.unwrap_or_else(|error| panic!("import failed: {error}"));

    assert_eq!(
        pick.images.requests(&pick.picture_path),
        1,
        "the import downloads the track artist's picture once"
    );
    let artist = pick.track_person(&release_id).await;
    assert_stored_large_picture(pick.picture_of(&artist.id).await);
    shut_down(pick.handle).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn an_artist_the_library_already_has_is_not_fetched_again() {
    let pick = picked_discogs_release().await;
    let existing = make_person("Track Artist", Some(&pick.track_person_id), None);
    bae_records::test_fixtures::test_records(&pick.db).insert_person(&existing).await.unwrap();
    let picture_url =
        pick.images.serve_image(&pick.picture_path, bae_catalogs::test_image_host::cover_png());

    pick.seed_people(picture_url);
    let (release_id, _album_id) =
        pick.import().await.unwrap_or_else(|error| panic!("import failed: {error}"));

    assert_eq!(pick.track_person(&release_id).await.id, existing.id);
    assert_eq!(
        pick.images.requests(&pick.picture_path),
        0,
        "an artist the import links to keeps its own picture, so none is fetched"
    );
    shut_down(pick.handle).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_picture_that_fails_to_download_fails_the_import_before_any_row_and_a_retry_imports() {
    let pick = picked_discogs_release().await;
    let picture_url = pick.images.fail_image(&pick.picture_path, 500);
    pick.seed_people(picture_url);

    pick.import().await.expect_err("a picture that fails to download fails the import");
    let failed_requests = pick.images.requests(&pick.picture_path);
    assert!(failed_requests > 0, "the failed import asked for the picture");
    let counts = crate::test_fixtures::library_rows::library_counts(&pick.db).await;
    assert_eq!(
        (
            counts.releases,
            counts.albums,
            counts.artists,
            counts.person_images,
            counts.release_files
        ),
        (0, 0, 0, 0, 0),
        "the failed import wrote no release, album, artist, artist image or release file"
    );

    pick.images.serve_image(&pick.picture_path, large_picture());
    let (release_id, _album_id) =
        pick.import().await.unwrap_or_else(|error| panic!("the retry failed: {error}"));

    assert_eq!(
        pick.images.requests(&pick.picture_path),
        failed_requests + 1,
        "the retry fetches the picture again"
    );
    let artist = pick.track_person(&release_id).await;
    assert_stored_large_picture(pick.picture_of(&artist.id).await);
    shut_down(pick.handle).await;
}

/// A new person whose source can't be reached fails the import before any
/// row, with an error that names the person, and importing again once the
/// source answers imports the release with the person's data.
#[tokio::test(flavor = "multi_thread")]
async fn an_unreachable_source_fails_the_import_naming_the_person_and_a_retry_imports() {
    let pick = picked_discogs_release().await;
    let picture_url = pick.images.serve_image(&pick.picture_path, large_picture());
    pick.fakes.seed_discogs_artist_image(&pick.album_person_id, None);
    pick.fakes.seed_discogs_artist_refused(&pick.track_person_id);

    let error = pick.import().await.expect_err("an unreachable source fails the import");
    assert!(
        error.contains("Track Artist") && error.contains("Discogs"),
        "the error names the person and the source: {error}"
    );
    let counts = crate::test_fixtures::library_rows::library_counts(&pick.db).await;
    assert_eq!(
        (counts.releases, counts.albums, counts.artists, counts.person_images),
        (0, 0, 0, 0),
        "the failed import wrote no release, album, artist or artist image"
    );

    pick.fakes.seed_discogs_artist_image(&pick.track_person_id, Some(picture_url));
    let (release_id, _album_id) =
        pick.import().await.unwrap_or_else(|error| panic!("the retry failed: {error}"));

    let artist = pick.track_person(&release_id).await;
    assert_stored_large_picture(pick.picture_of(&artist.id).await);
    shut_down(pick.handle).await;
}

/// The step `event` reports for `import_id`, if it reports one.
fn step_of(event: ImportEvent, import_id: &str) -> Option<crate::ImportStep> {
    let ImportEvent::ImportProgress { progress, .. } = event else {
        return None;
    };
    if progress.import_id() != import_id {
        return None;
    }
    match progress {
        crate::ImportProgress::Preparing { step, .. } => Some(crate::ImportStep::Preparing(step)),
        crate::ImportProgress::Progress { phase, .. } => Some(crate::ImportStep::Running(phase)),
        crate::ImportProgress::Complete { .. }
        | crate::ImportProgress::RemoteUploadQueued { .. }
        | crate::ImportProgress::Failed { .. }
        | crate::ImportProgress::Cancelled { .. } => None,
    }
}

/// The import reads the album pick with the preparation and deletes the pick
/// as it commits. A pick made between the two is refused, so the commit
/// deletes no pick the import did not follow.
#[tokio::test(flavor = "multi_thread")]
async fn a_pick_made_while_the_import_runs_is_refused() {
    let pick = picked_discogs_release().await;
    let picture_url = pick.images.serve_image(&pick.picture_path, large_picture());
    let hold = pick.images.hold_image(&pick.picture_path);
    pick.seed_people(picture_url);

    let mut events = pick.handle.every_event();
    let import_id = pick.handle.start_import(&pick.key).await.unwrap().expect_queued();
    // The import has read its preparation by the time it fetches a picture.
    tokio::time::timeout(HANG_GUARD, hold.arrived())
        .await
        .expect("the import asks for the track artist's picture");

    let refused = pick.handle.set_candidate_album(&pick.key, crate::AlbumPick::New).await;
    assert!(matches!(refused, Err(crate::ImportError::CandidateImportInProgress)), "{refused:?}");

    hold.release();
    await_import_outcome(&mut events, &import_id)
        .await
        .unwrap_or_else(|error| panic!("import failed: {error}"));
    shut_down(pick.handle).await;
}

/// While the import waits on a new person's picture, the candidate says it
/// is looking up new people: the step is reported before the picture is
/// asked for, and no file is read until it answers.
#[tokio::test(flavor = "multi_thread")]
async fn the_import_says_it_is_looking_up_new_people_while_it_fetches_them() {
    use crate::{ImportStep, PrepareStep};
    let pick = picked_discogs_release().await;
    let picture_url = pick.images.serve_image(&pick.picture_path, large_picture());
    let hold = pick.images.hold_image(&pick.picture_path);
    pick.seed_people(picture_url);

    let mut events = pick.handle.every_event();
    let import_id = pick.handle.start_import(&pick.key).await.unwrap().expect_queued();
    tokio::time::timeout(HANG_GUARD, hold.arrived())
        .await
        .expect("the import asks for the track artist's picture");

    let fetching = ImportStep::Preparing(PrepareStep::LookingUpPeople);
    let steps: Vec<_> = std::iter::from_fn(|| events.try_recv().ok())
        .filter_map(|event| step_of(event, &import_id))
        .collect();
    assert_eq!(
        steps,
        vec![ImportStep::Preparing(PrepareStep::ValidatingSourceFiles), fetching,],
        "the fetch is reported before the picture is asked for, and nothing is read yet"
    );
    assert_eq!(
        pick.handle
            .candidate_runtime(&pick.key)
            .await
            .unwrap()
            .and_then(|runtime| runtime.import)
            .map(|import| import.step),
        Some(fetching),
        "the candidate shows the fetch while it waits on the picture"
    );

    hold.release();
    let (release_id, _album_id) = await_import_outcome(&mut events, &import_id)
        .await
        .unwrap_or_else(|error| panic!("import failed: {error}"));
    let artist = pick.track_person(&release_id).await;
    assert_stored_large_picture(pick.picture_of(&artist.id).await);
    shut_down(pick.handle).await;
}

/// The import stores what each new person's sources give in the library's
/// languages, and the bands their Discogs document names, each a new person
/// with their own data and picture.
#[tokio::test(flavor = "multi_thread")]
async fn the_import_stores_each_new_persons_bio_links_and_bands() {
    let pick = picked_discogs_release().await;
    bae_members::Profiles::new(pick.db.clone(), coven::FileBudget::for_test())
        .set_library_languages(vec!["en".to_string()])
        .await
        .unwrap();
    let picture_url = pick.images.serve_image(&pick.picture_path, large_picture());
    let band_picture_path =
        format!("/discogs-band-{}.png", coven::IdSource::new_id(&coven::UuidIds));
    let band_picture_url = pick.images.serve_image(&band_picture_path, large_picture());
    let band_id = "424242";
    pick.fakes.seed_discogs_artist_image(&pick.album_person_id, None);
    pick.fakes.seed_discogs_artist(
        &pick.track_person_id,
        serde_json::json!({
            "id": pick.track_person_id.parse::<u64>().unwrap(),
            "name": "Track Artist",
            "profile": "A person made up for tests.",
            "urls": ["https://example.test/track-artist"],
            "images": [{ "type": "primary", "uri": picture_url }],
            "groups": [{ "id": band_id.parse::<u64>().unwrap(), "name": "Test Band (2)" }],
        })
        .to_string(),
    );
    pick.fakes.seed_discogs_artist(
        band_id,
        serde_json::json!({
            "id": band_id.parse::<u64>().unwrap(),
            "name": "Test Band (2)",
            "profile": "A band made up for tests.",
            "images": [{ "type": "primary", "uri": band_picture_url }],
            "members": [{ "id": pick.track_person_id.parse::<u64>().unwrap(), "name": "Track Artist" }],
        })
        .to_string(),
    );

    let (release_id, _album_id) =
        pick.import().await.unwrap_or_else(|error| panic!("import failed: {error}"));

    let db = pick.db.clone();
    let texts = |person: String| {
        let db = db.clone();
        async move {
            bae_records::test_fixtures::person_fills::texts_of(&db, &person)
                .await
                .into_iter()
                .map(|text| (text.language, text.bio, text.links))
                .collect::<Vec<_>>()
        }
    };
    let artist = pick.track_person(&release_id).await;
    assert_eq!(
        texts(artist.id.clone()).await,
        [(
            "en".to_string(),
            Some(bae_records::PersonBio {
                text: "A person made up for tests.".to_string(),
                source: bae_records::PersonSource::Discogs,
            }),
            vec!["https://example.test/track-artist".to_string()],
        )]
    );
    assert_stored_large_picture(pick.picture_of(&artist.id).await);
    let bands = bae_records::test_fixtures::person_fills::bands_of(&pick.db, &artist.id).await;
    let [band] = bands.as_slice() else { panic!("the track artist is in one band: {bands:?}") };
    assert_eq!(
        texts(band.clone()).await,
        [(
            "en".to_string(),
            Some(bae_records::PersonBio {
                text: "A band made up for tests.".to_string(),
                source: bae_records::PersonSource::Discogs,
            }),
            Vec::<String>::new(),
        )]
    );
    assert_stored_large_picture(pick.picture_of(band).await);
    shut_down(pick.handle).await;
}
