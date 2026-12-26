use super::*;

/// An MbWork with a composer relation and, optionally, one child part.
fn work_with_composer(id: &str, title: &str, composer_mb: &str, part: Option<MbWork>) -> MbWork {
    let mut relations = vec![MbRelation {
        target_type: Some("artist".to_string()),
        relation_type: Some("composer".to_string()),
        artist: Some(MbArtistRef {
            id: Some(composer_mb.to_string()),
            name: Some(format!("Composer {composer_mb}")),
            sort_name: Some(format!("Composer {composer_mb}")),
        }),
        target_credit: Some(format!("Composer {composer_mb}")),
        ..MbRelation::default()
    }];
    if let Some(part) = part {
        relations.push(MbRelation {
            target_type: Some("work".to_string()),
            relation_type: Some("parts".to_string()),
            direction: Some("forward".to_string()),
            work: Some(part),
            ..MbRelation::default()
        });
    }
    MbWork {
        id: id.to_string(),
        title: title.to_string(),
        disambiguation: None,
        work_type: Some("work".to_string()),
        relations,
    }
}

/// An MbTrack whose recording performs `work`.
fn mb_track_performing(position: i64, title: &str, work: MbWork) -> MbTrack {
    MbTrack {
        position: Some(position),
        number: Some(position.to_string()),
        title: Some(title.to_string()),
        length: None,
        recording: Some(MbRecording {
            id: Some(format!("rec-{position}-{}", work.id)),
            title: Some(title.to_string()),
            artist_credit: vec![],
            relations: vec![MbRelation {
                target_type: Some("work".to_string()),
                relation_type: Some("performance".to_string()),
                work: Some(work),
                ..MbRelation::default()
            }],
        }),
        artist_credit: vec![],
    }
}

/// Seed a MusicBrainz release (no Discogs cross-link) whose recordings perform
/// the given work graph. Returns the MB release id.
fn seed_mb_release_with_works(
    f: &ImportFixture,
    mb_release_id: &str,
    mb_group_id: &str,
    title: &str,
    tracks: Vec<MbTrack>,
) -> String {
    let mut response = bae_catalogs::test_releases::mb_release(mb_release_id, mb_group_id, title);
    response.media[0].tracks = tracks;
    f.fakes.seed_musicbrainz_response(response, mb_group_id)
}

/// A MusicBrainz work MBID is frequently a name-based (version 3) UUID, which
/// coven's synced-row id policy refuses. A `works` row therefore carries a
/// minted id and keeps the MBID in `musicbrainz_work_id`.
const V3_WORK: &str = "e0dc7948-f188-3346-adee-db5cfb6361a9";

/// Two releases performing the same work land one `works` row, keyed on the
/// MBID, with an id the sync layer accepts.
#[tokio::test]
async fn work_mbid_is_stored_beside_a_minted_row_id_and_shared_across_releases() {
    bae_util::test_logs::install();
    let f = ImportFixture::new().await;

    let first_mb = seed_mb_release_with_works(
        &f,
        "mb-rel-first",
        "mb-group-first",
        "First Release",
        vec![mb_track_performing(
            1,
            "First Movement",
            work_with_composer(V3_WORK, "Shared Work", "composer-shared", None),
        )],
    );
    let first_dir = f.temp.path().join("first");
    f.temp.create_folder(&first_dir);
    generate_album_files(&f.temp, &first_dir, &["01 First Movement.flac"]);
    let (first_release_id, _) = import_folder(
        &f,
        &first_dir,
        None,
        ImportDestination::ThisDevice,
        bae_import::test_imports::DraftSource::Pick(bae_identify::PressingLink {
            record: bae_catalogs::records::LookupRef::new(LookupCatalog::MusicBrainz, first_mb),
            partners: vec![],
        }),
    )
    .await
    .expect("first local MB import succeeds");

    let second_mb = seed_mb_release_with_works(
        &f,
        "mb-rel-second",
        "mb-group-second",
        "Second Release",
        vec![mb_track_performing(
            1,
            "Second Movement",
            work_with_composer(V3_WORK, "Shared Work", "composer-shared", None),
        )],
    );
    let second_dir = f.temp.path().join("second");
    f.temp.create_folder(&second_dir);
    generate_album_files(&f.temp, &second_dir, &["01 Second Movement.flac"]);
    let (second_release_id, _) = import_folder(
        &f,
        &second_dir,
        None,
        ImportDestination::ThisDevice,
        bae_import::test_imports::DraftSource::Pick(bae_identify::PressingLink {
            record: bae_catalogs::records::LookupRef::new(LookupCatalog::MusicBrainz, second_mb),
            partners: vec![],
        }),
    )
    .await
    .expect("second local MB import succeeds");

    let (work_ids, linked_release_ids) =
        f.library.records().work_links_for_test(V3_WORK).await.unwrap();

    assert_eq!(work_ids.len(), 1, "the work the two releases share is one row",);
    assert_ne!(work_ids[0], V3_WORK, "the row id is minted, not the MusicBrainz MBID",);
    let mut expected = vec![first_release_id, second_release_id];
    expected.sort();
    assert_eq!(
        linked_release_ids, expected,
        "both releases' track_works point at the one work row",
    );
}

/// 6. Import with local cover art: covers row + the cover file in coven's local store.
#[tokio::test]
async fn import_with_cover_art() {
    bae_util::test_logs::install();

    let f = ImportFixture::new().await;

    let release = discogs_release("Cover Album", &["Track"]);
    let release_id_key = f.fakes.seed_discogs_test_release(release);

    let album_dir = f.temp.path().join("album");
    f.temp.create_folder(&album_dir);
    generate_album_with_cover(&f.temp, &album_dir, &["01 Track.flac"]);

    let import_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
    f.handle
        .send_command(ImportCommand {
            selected_cover: Some(CoverSelection::Local("scans/back.jpg".to_string())),
            ..bae_import::test_imports::folder_import(
                &import_id,
                album_dir,
                bae_import::test_imports::discogs_release(release_id_key),
            )
        })
        .await
        .unwrap();

    let mut progress_rx = f.handle.subscribe_import(import_id);
    let (release_id, _) =
        bae_import::test_imports::wait_for_import_complete(&mut progress_rx).await;

    // Cover image row in DB
    let cover = f.library.records().cover_source_for_test(&release_id).await.unwrap();
    assert!(cover.is_some(), "should have cover image in DB");

    // Cover bytes readable through the image ref path (coven's local store while Local).
    let cover_bytes = bae_app_base::test_libraries::read_cover_image_bytes(&f.library, &release_id)
        .await
        .expect("cover file should be readable");
    assert!(!cover_bytes.is_empty(), "cover bytes should not be empty");

    assert_cover_row_describes_stored_bytes(&f, &release_id).await;
}

/// An import whose draft holds a catalog's cover writes the cover with that
/// catalog and the image's address.
#[tokio::test]
async fn an_import_keeps_the_catalog_and_address_of_a_catalog_cover() {
    bae_util::test_logs::install();

    let f = ImportFixture::new().await;
    let release = discogs_release("Catalog Cover Album", &["Track"]);
    let release_id_key = f.fakes.seed_discogs_test_release(release);
    let url =
        f.images.serve_image("/discogs/front.png", bae_catalogs::test_image_host::cover_png());

    let album_dir = f.temp.path().join("album");
    f.temp.create_folder(&album_dir);
    generate_album_with_cover(&f.temp, &album_dir, &["01 Track.flac"]);

    let import_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
    f.handle
        .send_command(ImportCommand {
            selected_cover: Some(CoverSelection::Remote(
                bae_catalogs::remote_image::RemoteImageSet::original(url.clone()),
                bae_catalogs::catalog::Catalog::Discogs,
            )),
            ..bae_import::test_imports::folder_import(
                &import_id,
                album_dir,
                bae_import::test_imports::discogs_release(release_id_key),
            )
        })
        .await
        .unwrap();
    let mut progress_rx = f.handle.subscribe_import(import_id);
    let (release_id, _) =
        bae_import::test_imports::wait_for_import_complete(&mut progress_rx).await;

    assert_eq!(
        f.library.records().cover_catalog_image_for_test(&release_id).await.unwrap(),
        Some(("discogs".to_string(), url))
    );
}

/// An import of a draft read from a Discogs release stores that release's page.
#[tokio::test]
async fn an_import_stores_the_discogs_page_its_draft_was_read_from() {
    bae_util::test_logs::install();

    let f = ImportFixture::new().await;
    let release_id_key =
        f.fakes.seed_discogs_test_release(discogs_release("Page Album", &["Track"]));
    let source = bae_import::test_imports::discogs_release(release_id_key.clone());
    assert_eq!(
        imported_discogs_page(&f, source).await,
        Some(format!("https://www.discogs.com/release/{release_id_key}")),
    );
}

/// An import of a draft read from the files' tags stores no Discogs page.
#[tokio::test]
async fn an_import_of_a_tagged_draft_stores_no_discogs_page() {
    bae_util::test_logs::install();

    let f = ImportFixture::new().await;
    assert_eq!(
        imported_discogs_page(&f, bae_import::test_imports::DraftSource::FileTags).await,
        None,
    );
}

/// Import a one-track folder with a draft read from `source`, and answer the
/// Discogs page the stored release has.
async fn imported_discogs_page(
    f: &ImportFixture,
    source: bae_import::test_imports::DraftSource,
) -> Option<String> {
    let album_dir = f.temp.path().join("page-album");
    f.temp.create_folder(&album_dir);
    generate_tagged_album_files(
        &f.temp,
        &album_dir,
        "page-album",
        "Artist Name",
        None,
        &[TaggedTrack { filename: "01 Track.flac", title: "Track", track_number: 1 }],
    );
    let import_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
    f.handle
        .send_command(bae_import::test_imports::folder_import(&import_id, album_dir, source))
        .await
        .unwrap();
    let mut progress_rx = f.handle.subscribe_import(import_id);
    let (release_id, _) =
        bae_import::test_imports::wait_for_import_complete(&mut progress_rx).await;

    let release = f.library.records().find_release_by_id(&release_id).await.unwrap().unwrap();
    release.discogs_page.map(String::from)
}

/// A cover picked from the folder's images names that image's release file as
/// its source and keeps no original of its own, and every image file of the
/// release has a preview that fits 384 pixels.
#[tokio::test]
async fn an_import_names_the_cover_s_file_and_writes_a_preview_of_each_image() {
    bae_util::test_logs::install();

    let f = ImportFixture::new().await;
    let release_id_key =
        f.fakes.seed_discogs_test_release(discogs_release("Preview Album", &["Track"]));
    let album_dir = f.temp.path().join("album");
    f.temp.create_folder(&album_dir);
    let cover_path = generate_album_with_oversized_cover(&f.temp, &album_dir, &["01 Track.flac"]);
    let import_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
    f.handle
        .send_command(ImportCommand {
            selected_cover: Some(CoverSelection::Local(cover_path.clone())),
            ..bae_import::test_imports::folder_import(
                &import_id,
                album_dir,
                bae_import::test_imports::discogs_release(release_id_key),
            )
        })
        .await
        .unwrap();
    let mut progress_rx = f.handle.subscribe_import(import_id);
    let (release_id, _) =
        bae_import::test_imports::wait_for_import_complete(&mut progress_rx).await;

    let files = f.library.manager().get_files_for_release(&release_id).await.unwrap();
    let image = files
        .iter()
        .find(|file| file.original_filename == cover_path)
        .expect("the release holds the folder's image");
    let cover = f
        .library
        .records()
        .cover_source_for_test(&release_id)
        .await
        .unwrap()
        .expect("the cover row");
    assert_eq!(cover, bae_records::CoverSource::ReleaseFile { file_id: image.id.clone() });
    assert!(f.library.records().cover_original_file_for_test(&release_id).await.unwrap().is_none());
    let preview = f
        .library
        .manager()
        .read_gallery_bytes(
            &release_id,
            &bae_records::GallerySource::ReleaseFile { file_id: image.id.clone() },
            whole(384),
        )
        .await
        .expect("the image has a preview");
    let decoded = image::load_from_memory(&preview).unwrap();
    assert_eq!((decoded.width(), decoded.height()), (384, 384));
}

/// An oversized folder cover is made into JPEG copies at import: the browse copy
/// decodes to 768×768 and the large copy keeps the 1000×1000 PNG source's size,
/// and the `covers` row records JPEG, not the source PNG.
#[tokio::test]
async fn import_resizes_oversized_cover_to_jpeg_thumbnail() {
    bae_util::test_logs::install();

    let f = ImportFixture::new().await;

    let release = discogs_release("Oversized Cover Album", &["Track"]);
    let release_id_key = f.fakes.seed_discogs_test_release(release);

    let album_dir = f.temp.path().join("album");
    f.temp.create_folder(&album_dir);
    let cover_path = generate_album_with_oversized_cover(&f.temp, &album_dir, &["01 Track.flac"]);

    let import_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
    f.handle
        .send_command(ImportCommand {
            selected_cover: Some(CoverSelection::Local(cover_path)),
            ..bae_import::test_imports::folder_import(
                &import_id,
                album_dir,
                bae_import::test_imports::discogs_release(release_id_key),
            )
        })
        .await
        .unwrap();

    let mut progress_rx = f.handle.subscribe_import(import_id);
    let (release_id, _) =
        bae_import::test_imports::wait_for_import_complete(&mut progress_rx).await;

    // The row records the stored format (JPEG), not the source PNG.
    let content_type = f
        .library
        .records()
        .cover_content_type(&release_id)
        .await
        .unwrap()
        .expect("cover image in DB");
    assert_eq!(content_type, bae_util::content_type::ContentType::Jpeg);

    // The browse copy is a JPEG downscaled from the 1000×1000 PNG source; the
    // large copy is no larger than the source.
    for (copy, edge) in
        [(bae_records::CoverCopy::Browse, 768), (bae_records::CoverCopy::Large, 1000)]
    {
        let cover_bytes = f
            .library
            .records()
            .read_cover_copy(&release_id, copy, f.library.files())
            .await
            .unwrap()
            .expect("cover file should be readable");
        assert_eq!(image::guess_format(&cover_bytes).unwrap(), image::ImageFormat::Jpeg);
        let decoded = image::load_from_memory(&cover_bytes).unwrap();
        assert_eq!((decoded.width(), decoded.height()), (edge, edge), "{copy:?}");
    }

    assert_cover_row_describes_stored_bytes(&f, &release_id).await;
}

// ── metadata draft + user edit at commit ───────────────────────────────────

/// An imported GIF or WebP cover is stored as a JPEG, whatever its size, and
/// the source artwork stays as it was. Each format is a test of its own.
///
/// The time goes to the import: it reads and decodes its folder's audio and
/// its picture, and the animated pictures are 1200 pixels wide.
async fn import_a_cover_stores_its_first_image_as_jpeg(
    name: &str,
    bytes: &[u8],
    dimensions: (u32, u32),
) {
    let f = ImportFixture::new().await;
    let release = discogs_release("Cover Format Album", &["Track"]);
    let release_id_key = f.fakes.seed_discogs_test_release(release);

    let album_dir = f.temp.path().join("album");
    f.temp.create_folder(&album_dir);
    generate_album_files(&f.temp, &album_dir, &["01 Track.flac"]);
    f.temp.write(album_dir.join(name), bytes);
    let import_id = f.ids.new_id().to_string();
    f.handle
        .send_command(ImportCommand {
            selected_cover: Some(CoverSelection::Local(name.to_string())),
            ..bae_import::test_imports::folder_import(
                &import_id,
                album_dir.clone(),
                bae_import::test_imports::discogs_release(release_id_key),
            )
        })
        .await
        .unwrap();
    let mut progress_rx = f.handle.subscribe_import(import_id);
    let (release_id, _) = bae_import::test_imports::try_wait_for_import_complete(&mut progress_rx)
        .await
        .unwrap_or_else(|error| panic!("{name}: {error}"));
    let content_type = f.library.records().cover_content_type(&release_id).await.unwrap().unwrap();
    assert_eq!(content_type, bae_util::content_type::ContentType::Jpeg);
    let stored = bae_app_base::test_libraries::read_cover_image_bytes(&f.library, &release_id)
        .await
        .unwrap();
    assert_eq!(image::guess_format(&stored).unwrap(), image::ImageFormat::Jpeg);
    let decoded = image::load_from_memory(&stored).unwrap();
    assert_eq!((decoded.width(), decoded.height()), dimensions);
    let pixel = decoded.to_rgb8().get_pixel(0, 0).0;
    for (actual, expected) in pixel.into_iter().zip([120u8, 40, 200]) {
        assert!(actual.abs_diff(expected) <= 3, "{name}: {pixel:?}");
    }
    assert_eq!(f.temp.read(album_dir.join(name)), bytes, "source artwork stays unchanged");
    assert_cover_row_describes_stored_bytes(&f, &release_id).await;
}

#[tokio::test]
async fn import_a_solid_gif_cover_stores_it_as_jpeg() {
    import_a_cover_stores_its_first_image_as_jpeg(
        "solid.gif",
        bae_util::test_cover_art::SOLID_GIF,
        (16, 8),
    )
    .await;
}

#[tokio::test]
async fn import_a_solid_webp_cover_stores_it_as_jpeg() {
    import_a_cover_stores_its_first_image_as_jpeg(
        "solid.webp",
        bae_util::test_cover_art::SOLID_WEBP,
        (16, 8),
    )
    .await;
}

#[tokio::test]
async fn import_an_animated_gif_cover_stores_its_first_image_as_jpeg() {
    import_a_cover_stores_its_first_image_as_jpeg(
        "animated.gif",
        bae_util::test_cover_art::ANIMATED_GIF,
        (1200, 600),
    )
    .await;
}

#[tokio::test]
async fn import_an_animated_webp_cover_stores_its_first_image_as_jpeg() {
    import_a_cover_stores_its_first_image_as_jpeg(
        "animated.webp",
        bae_util::test_cover_art::ANIMATED_WEBP,
        (1200, 600),
    )
    .await;
}

#[tokio::test]
async fn import_a_folder_jpeg_cover_that_fits_stores_it_as_written() {
    let release = discogs_release("Fitting Cover Album", &["Track"]);
    let f = ImportFixture::new().await;
    let release_id_key = f.fakes.seed_discogs_test_release(release);

    let album_dir = f.temp.path().join("album");
    f.temp.create_folder(&album_dir);
    generate_album_files(&f.temp, &album_dir, &["01 Track.flac"]);
    let picture = image::RgbImage::from_fn(500, 300, |x, y| {
        image::Rgb([(x % 251) as u8, (y % 241) as u8, 90])
    });
    let mut source = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(picture)
        .write_to(&mut source, image::ImageFormat::Jpeg)
        .unwrap();
    let source = source.into_inner();
    f.temp.write(album_dir.join("cover.jpg"), &source);
    let import_id = f.ids.new_id().to_string();
    f.handle
        .send_command(ImportCommand {
            selected_cover: Some(CoverSelection::Local("cover.jpg".to_string())),
            ..bae_import::test_imports::folder_import(
                &import_id,
                album_dir,
                bae_import::test_imports::discogs_release(release_id_key),
            )
        })
        .await
        .unwrap();
    let mut progress_rx = f.handle.subscribe_import(import_id);
    let (release_id, _) =
        bae_import::test_imports::wait_for_import_complete(&mut progress_rx).await;

    for copy in [bae_records::CoverCopy::Browse, bae_records::CoverCopy::Large] {
        let stored = f
            .library
            .records()
            .read_cover_copy(&release_id, copy, f.library.files())
            .await
            .unwrap()
            .expect("cover file should be readable");
        assert_eq!(stored, source, "{copy:?}");
    }
    assert_cover_row_describes_stored_bytes(&f, &release_id).await;
}
