//! The covers a library release's picker offers: what one read shows under
//! each source, how the query counts each section and the total, and how a
//! fetch replaces what the last one stored.

use super::*;
use bae_catalogs::remote_image::{CoverStanding, RemoteImageSet};
use bae_records::test_fixtures::live_query::{live_db, RELEASE_ID};
use bae_store::Store;

fn offered(url: &str, source: Catalog) -> RemoteCover {
    RemoteCover {
        image: RemoteImageSet::original(url.to_string()),
        label: CoverLabel::Lead { release_group: false },
        source,
        standing: CoverStanding::Stated,
    }
}

async fn image_file(
    db: &Store,
    dir: &bae_util::test_files::TestFolder,
    id: &str,
    name: &str,
    kind: ContentType,
) {
    bae_records::test_fixtures::aggregate_ordering::insert_file(
        db,
        dir,
        bae_records::NewReleaseFile::new(
            RELEASE_ID,
            name,
            kind,
            bae_records::ReleaseFileRole::Artwork,
            id.to_string(),
            time::UtcDateTime::now(),
        ),
        1,
    )
    .await;
}

use bae_util::content_type::ContentType;

/// The release has a saved cover, three catalog covers and files of three
/// kinds: its two images and a PDF the picker never offers.
async fn seeded(
) -> (ImportTables, Store, bae_util::test_files::TestFolder, bae_util::test_files::TestFolder) {
    let (db, temp) = live_db(crate::TEST_SCHEMA).await;
    let files = bae_util::test_files::TestFolder::new();
    bae_records::test_fixtures::write_cover(
        &bae_records::test_fixtures::test_records(&db),
        RELEASE_ID,
        "saved cover",
    )
    .await;
    image_file(
        &db,
        &files,
        &bae_util::test_ids::test_uuid("file-back"),
        "Back.jpg",
        ContentType::Jpeg,
    )
    .await;
    image_file(
        &db,
        &files,
        &bae_util::test_ids::test_uuid("file-art"),
        "art 2.png",
        ContentType::Png,
    )
    .await;
    image_file(
        &db,
        &files,
        &bae_util::test_ids::test_uuid("file-booklet"),
        "booklet.pdf",
        ContentType::Pdf,
    )
    .await;
    let tables = ImportTables::new(db.clone());
    tables
        .replace_release_covers(
            RELEASE_ID,
            Some(vec![
                offered("https://caa.example/front", Catalog::MusicBrainz),
                offered("https://discogs.example/1", Catalog::Discogs),
                offered("https://discogs.example/2", Catalog::Discogs),
            ]),
        )
        .await
        .unwrap();
    (tables, db, temp, files)
}

type Gallery = coven::ReconfigurableLiveQuery<
    Option<CoverGalleryRequest>,
    Option<CoverGallerySnapshot>,
    bae_store::DbError,
>;

fn request(filter: CoverFilter) -> CoverGalleryRequest {
    CoverGalleryRequest {
        owner: CoverGalleryOwner::Release(RELEASE_ID.to_string()),
        filter,
        focus: None,
    }
}

/// The first gallery a read gives for `asked` that `accept` takes, failing
/// when none arrives.
async fn gallery_until(
    gallery: &mut Gallery,
    asked: &CoverGalleryRequest,
    accept: impl Fn(&CoverGallery) -> bool,
) -> CoverGallery {
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let event = gallery.next_inline().await.expect("the read runs");
            if event.request.as_ref() != Some(asked) {
                continue;
            }
            let snapshot = event.result.unwrap().expect("the live query answers the request");
            assert_eq!(&snapshot.request, asked, "the snapshot names the request it answers");
            if accept(&snapshot.gallery) {
                break snapshot.gallery;
            }
        }
    })
    .await
    .expect("the read delivered the gallery asked for")
}

/// The gallery `filter` shows now.
async fn read(tables: &ImportTables, filter: CoverFilter) -> CoverGallery {
    let asked = request(filter);
    let mut gallery = tables.subscribe_cover_gallery(Some(asked.clone()));
    gallery_until(&mut gallery, &asked, |_| true).await
}

/// A section's count and its number of covers, `None` while the filter hides
/// it.
type SectionCount = Option<(u32, usize)>;

/// The catalogs' section's [`SectionCount`] and the image files' section's.
fn counts(gallery: &CoverGallery) -> (SectionCount, SectionCount) {
    let count = |section: &Option<CoverSection>| {
        section.as_ref().map(|section| (section.count, section.items.len()))
    };
    (count(&gallery.remote), count(&gallery.files))
}

/// The catalogs' section, which the filter shows.
fn remote(gallery: &CoverGallery) -> &CoverSection {
    gallery.remote.as_ref().expect("the filter shows the catalogs' covers")
}

/// The image files' section, which the filter shows.
fn files(gallery: &CoverGallery) -> &CoverSection {
    gallery.files.as_ref().expect("the filter shows the image files")
}

fn names(section: &CoverSection) -> Vec<String> {
    section
        .items
        .iter()
        .map(|item| match &item.label {
            GalleryLabel::File { name, .. } => name.clone(),
            GalleryLabel::Embedded { picture_type, .. } => picture_type.key().to_string(),
            GalleryLabel::Remote { .. } => match &item.image {
                CoverImageSource::Remote { image } => image.url.clone(),
                other => panic!("a remote cover draws from {other:?}"),
            },
            GalleryLabel::Current => "current".to_string(),
        })
        .collect()
}

#[tokio::test(flavor = "multi_thread")]
async fn all_sources_show_the_saved_cover_the_offered_covers_and_the_image_files() {
    let (tables, _db, _temp, _files) = seeded().await;
    let gallery = read(&tables, CoverFilter::All).await;

    let current = gallery.current.clone().expect("the saved cover");
    assert_eq!(current.label, GalleryLabel::Current);
    assert!(matches!(
        current.image,
        CoverImageSource::ReleaseImage { source: bae_records::GallerySource::Cover(_), .. }
    ));
    assert_eq!(gallery.fetch, CoverFetch::Linked);
    assert_eq!(counts(&gallery), (Some((3, 3)), Some((2, 2))));
    assert_eq!(
        names(remote(&gallery)),
        ["https://caa.example/front", "https://discogs.example/1", "https://discogs.example/2"]
    );
    assert_eq!(names(files(&gallery)), ["art 2.png", "Back.jpg"]);
    assert_eq!(gallery.total, 6);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_catalog_filter_shows_only_that_catalogs_covers() {
    let (tables, _db, _temp, _files) = seeded().await;
    let gallery = read(&tables, CoverFilter::Catalog(Catalog::Discogs)).await;

    assert!(gallery.current.is_none());
    assert_eq!(counts(&gallery), (Some((2, 2)), None));
    assert_eq!(gallery.total, 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn the_release_files_filter_shows_only_the_image_files() {
    let (tables, _db, _temp, _files) = seeded().await;
    let gallery = read(&tables, CoverFilter::ReleaseFiles).await;

    assert!(gallery.current.is_none());
    assert_eq!(counts(&gallery), (None, Some((2, 2))));
    assert_eq!(gallery.fetch, CoverFetch::Linked);
    assert_eq!(gallery.total, 2);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_fetch_replaces_the_covers_of_the_last() {
    let (tables, _db, _temp, _files) = seeded().await;
    tables
        .replace_release_covers(
            RELEASE_ID,
            Some(vec![offered("https://discogs.example/3", Catalog::Discogs)]),
        )
        .await
        .unwrap();
    let gallery = read(&tables, CoverFilter::All).await;
    assert_eq!(names(remote(&gallery)), ["https://discogs.example/3"]);
    assert_eq!(remote(&gallery).count, 1);
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unlinked_release_stores_that_it_offers_nothing() {
    let (tables, _db, _temp, _files) = seeded().await;
    tables.replace_release_covers(RELEASE_ID, None).await.unwrap();
    let gallery = read(&tables, CoverFilter::All).await;
    assert_eq!(gallery.fetch, CoverFetch::Unlinked);
    assert_eq!(remote(&gallery).count, 0);
    assert_eq!(gallery.total, 3);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_release_nothing_fetched_for_has_no_answer() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let gallery = read(&ImportTables::new(db), CoverFilter::All).await;
    assert_eq!(gallery.fetch, CoverFetch::NotFetched);
    assert_eq!(counts(&gallery), (Some((0, 0)), Some((0, 0))));
    assert_eq!(gallery.total, 0);
}

#[tokio::test(flavor = "multi_thread")]
async fn deleting_the_release_deletes_what_was_fetched_for_it() {
    let (_tables, db, _temp, _files) = seeded().await;
    bae_records::test_fixtures::delete_release(
        &bae_records::test_fixtures::test_records(&db),
        RELEASE_ID,
    )
    .await;
    let kept = db
        .read(|sql| {
            bae_store::statement_row(
                &sql,
                &super::ReleaseGalleryRowsParams { release: RELEASE_ID.to_string() },
            )
        })
        .await
        .unwrap();
    assert_eq!((kept.fetches, kept.entries), (0, 0));
}

/// `count` releases of one album, in the order they are fetched and opened.
async fn releases(db: &Store, count: usize) -> Vec<String> {
    let ids: Vec<String> = (0..count)
        .map(|number| bae_util::test_ids::test_uuid(&format!("release {number}")))
        .collect();
    let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
    bae_records::test_fixtures::album_with_releases(
        &bae_records::test_fixtures::test_records(db),
        &bae_util::test_ids::test_uuid("many releases"),
        "Many releases",
        &refs,
    )
    .await;
    ids
}

/// The releases of `ids` that keep a fetched list.
async fn releases_keeping_a_list(db: &Store, ids: &[String]) -> Vec<String> {
    let mut kept = Vec::new();
    for id in ids {
        let id_owned = id.clone();
        let rows = db
            .read(move |sql| {
                bae_store::statement_row(
                    &sql,
                    &super::ReleaseGalleryRowsParams { release: id_owned },
                )
            })
            .await
            .unwrap();
        if rows.fetches == 1 {
            kept.push(id.clone());
        }
    }
    kept
}

async fn fetch_for(tables: &ImportTables, release: &str) {
    tables
        .replace_release_covers(
            release,
            Some(vec![offered("https://discogs.example/a", Catalog::Discogs)]),
        )
        .await
        .unwrap();
}

/// A fetch that stores a list keeps the lists of the 100 releases opened
/// last, and a release whose list went opens as one nothing fetched for.
#[tokio::test(flavor = "multi_thread")]
async fn a_fetch_keeps_the_lists_of_the_hundred_releases_opened_last() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let tables = ImportTables::new(db.clone());
    let ids = releases(&db, 101).await;
    for id in &ids[..100] {
        fetch_for(&tables, id).await;
    }
    assert_eq!(releases_keeping_a_list(&db, &ids).await.len(), 100);

    fetch_for(&tables, &ids[100]).await;

    let kept = releases_keeping_a_list(&db, &ids).await;
    assert_eq!(kept.len(), 100);
    assert!(!kept.contains(&ids[0]), "the release opened longest ago lost its list");
    assert!(kept.contains(&ids[100]));
    let asked = CoverGalleryRequest {
        owner: CoverGalleryOwner::Release(ids[0].clone()),
        filter: CoverFilter::All,
        focus: None,
    };
    let mut gallery = tables.subscribe_cover_gallery(Some(asked.clone()));
    let gallery = gallery_until(&mut gallery, &asked, |_| true).await;
    assert_eq!(gallery.fetch, CoverFetch::NotFetched);
}

/// Opening a release's picker or lightbox makes its list the one opened
/// last, so a later fetch deletes another release's list.
#[tokio::test(flavor = "multi_thread")]
async fn opening_a_release_keeps_its_list_over_older_openings() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let tables = ImportTables::new(db.clone());
    let ids = releases(&db, 101).await;
    for id in &ids[..100] {
        fetch_for(&tables, id).await;
    }

    tables.mark_release_covers_opened(&ids[0]).await.unwrap();
    fetch_for(&tables, &ids[100]).await;

    let kept = releases_keeping_a_list(&db, &ids).await;
    assert!(kept.contains(&ids[0]), "the opened release kept its list");
    assert!(!kept.contains(&ids[1]), "the release opened longest ago lost its list");
}

/// A release with no list has nothing to record when it opens.
#[tokio::test(flavor = "multi_thread")]
async fn opening_a_release_with_no_list_stores_nothing() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let tables = ImportTables::new(db.clone());

    tables.mark_release_covers_opened(RELEASE_ID).await.unwrap();

    let gallery = read(&tables, CoverFilter::All).await;
    assert_eq!(gallery.fetch, CoverFetch::NotFetched);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_fetch_reaches_an_open_picker() {
    let (tables, _db, _temp, _files) = seeded().await;
    let asked = request(CoverFilter::All);
    let mut gallery = tables.subscribe_cover_gallery(Some(asked.clone()));
    gallery_until(&mut gallery, &asked, |gallery| remote(gallery).count == 3).await;

    tables
        .replace_release_covers(
            RELEASE_ID,
            Some(vec![offered("https://discogs.example/9", Catalog::Discogs)]),
        )
        .await
        .unwrap();

    let after = gallery_until(&mut gallery, &asked, |gallery| remote(gallery).count == 1).await;
    assert_eq!(names(remote(&after)), ["https://discogs.example/9"]);
    assert_eq!(after.total, 4);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_image_file_reaches_an_open_picker() {
    let (tables, db, _temp, file_dir) = seeded().await;
    let asked = request(CoverFilter::ReleaseFiles);
    let mut gallery = tables.subscribe_cover_gallery(Some(asked.clone()));
    gallery_until(&mut gallery, &asked, |gallery| gallery.total == 2).await;

    image_file(
        &db,
        &file_dir,
        &bae_util::test_ids::test_uuid("file-new"),
        "Inlay.jpg",
        ContentType::Jpeg,
    )
    .await;

    let after = gallery_until(&mut gallery, &asked, |gallery| gallery.total == 3).await;
    assert_eq!(names(files(&after)), ["art 2.png", "Back.jpg", "Inlay.jpg"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn another_source_is_a_new_request_on_the_same_read() {
    let (tables, _db, _temp, _files) = seeded().await;
    let all = request(CoverFilter::All);
    let mut gallery = tables.subscribe_cover_gallery(Some(all.clone()));
    gallery_until(&mut gallery, &all, |gallery| gallery.total == 6).await;

    let discogs = request(CoverFilter::Catalog(Catalog::Discogs));
    gallery.requests().set(Some(discogs.clone())).unwrap();

    let after = gallery_until(&mut gallery, &discogs, |_| true).await;
    assert_eq!(counts(&after), (Some((2, 2)), None));
}

/// The gallery `filter` shows now, focused on the cover `focus` names.
async fn read_focused(
    tables: &ImportTables,
    filter: CoverFilter,
    focus: Option<CoverKey>,
) -> CoverGallery {
    let asked = CoverGalleryRequest { focus, ..request(filter) };
    let mut gallery = tables.subscribe_cover_gallery(Some(asked.clone()));
    gallery_until(&mut gallery, &asked, |_| true).await
}

/// Where the gallery's focus is: its cover's key, its place, and the covers
/// before and after it.
fn focus_of(gallery: &CoverGallery) -> (CoverKey, u32, Option<(CoverKey, CoverKey)>) {
    let focus = gallery.focus.clone().expect("a gallery with covers focuses one");
    (
        focus.cover.key,
        focus.position,
        focus.neighbors.map(|neighbors| (neighbors.previous, neighbors.next)),
    )
}

fn remote_key(url: &str) -> CoverKey {
    CoverKey::Remote(url.to_string())
}

fn file_key(name: &str) -> CoverKey {
    CoverKey::File(bae_util::test_ids::test_uuid(name))
}

/// With nothing asked, a release's picker focuses its saved cover; the
/// covers before and after it wrap around the ends of the walk.
#[tokio::test(flavor = "multi_thread")]
async fn a_release_focuses_its_saved_cover_unless_asked() {
    let (tables, _db, _temp, _files) = seeded().await;
    let gallery = read_focused(&tables, CoverFilter::All, None).await;
    assert_eq!(
        focus_of(&gallery),
        (
            CoverKey::Saved,
            0,
            Some((file_key("file-back"), remote_key("https://caa.example/front")))
        )
    );
}

/// The picker focuses the cover asked for at its place in the walk: after
/// the saved cover and the catalog covers before it.
#[tokio::test(flavor = "multi_thread")]
async fn the_cover_asked_for_is_focused_where_it_sits() {
    let (tables, _db, _temp, _files) = seeded().await;
    let gallery =
        read_focused(&tables, CoverFilter::All, Some(remote_key("https://discogs.example/1")))
            .await;
    assert_eq!(
        focus_of(&gallery),
        (
            remote_key("https://discogs.example/1"),
            2,
            Some((
                remote_key("https://caa.example/front"),
                remote_key("https://discogs.example/2")
            ))
        )
    );
    let file = read_focused(&tables, CoverFilter::All, Some(file_key("file-art"))).await;
    assert_eq!(focus_of(&file).0, file_key("file-art"));
    assert_eq!(focus_of(&file).1, 4);
}

/// The picker never focuses a cover the source hides. It focuses its first
/// cover instead, and a lone cover has none before or after it.
#[tokio::test(flavor = "multi_thread")]
async fn a_hidden_cover_leaves_the_focus_on_the_first() {
    let (tables, _db, _temp, _files) = seeded().await;
    let discogs = read_focused(
        &tables,
        CoverFilter::Catalog(Catalog::Discogs),
        Some(remote_key("https://caa.example/front")),
    )
    .await;
    assert_eq!(
        focus_of(&discogs),
        (
            remote_key("https://discogs.example/1"),
            0,
            Some((
                remote_key("https://discogs.example/2"),
                remote_key("https://discogs.example/2")
            ))
        )
    );
    let archive = read_focused(&tables, CoverFilter::Catalog(Catalog::MusicBrainz), None).await;
    assert_eq!(focus_of(&archive), (remote_key("https://caa.example/front"), 0, None));
}

/// A picker that shows no cover focuses none.
#[tokio::test(flavor = "multi_thread")]
async fn an_empty_picker_focuses_nothing() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    let gallery =
        read_focused(&ImportTables::new(db), CoverFilter::All, Some(CoverKey::Saved)).await;
    assert_eq!(gallery.focus, None);
}

/// A cover made from one of the release's image files is that file's entry:
/// the picker shows the picture once, and focuses it unless asked for another.
#[tokio::test(flavor = "multi_thread")]
async fn a_cover_made_from_an_image_file_shows_once_as_that_file() {
    let (tables, db, _temp, _files) = seeded().await;
    let back = bae_util::test_ids::test_uuid("file-back");
    bae_records::test_fixtures::test_records(&db)
        .write_cover(bae_records::NewCover {
            picture: bae_records::NewCoverPicture::ReleaseFile { file_id: back },
            ..bae_records::test_fixtures::test_cover(RELEASE_ID, b"copy")
        })
        .await
        .unwrap();

    let gallery = read_focused(&tables, CoverFilter::All, None).await;

    assert!(gallery.current.is_none(), "no second entry for the picture");
    assert_eq!(gallery.total, 5);
    assert_eq!(names(files(&gallery)), ["art 2.png", "Back.jpg"]);
    assert_eq!(focus_of(&gallery).0, file_key("file-back"));
}

/// Make the release's cover a copy of the image `url` of `catalog`.
async fn cover_from_catalog_image(db: &Store, catalog: Catalog, url: &str) {
    bae_records::test_fixtures::test_records(db)
        .write_cover(bae_records::NewCover {
            picture: bae_records::NewCoverPicture::Original {
                bytes: b"copy".to_vec(),
                catalog,
                url: url.to_string(),
            },
            ..bae_records::test_fixtures::test_cover(RELEASE_ID, b"copy")
        })
        .await
        .unwrap();
}

/// A cover kept from a catalog image the last fetch stored is that catalog's
/// entry: the picker shows the picture once and focuses it.
#[tokio::test(flavor = "multi_thread")]
async fn a_cover_kept_from_an_offered_catalog_image_shows_once_as_that_entry() {
    let (tables, db, _temp, _files) = seeded().await;
    cover_from_catalog_image(&db, Catalog::Discogs, "https://discogs.example/1").await;

    let gallery = read_focused(&tables, CoverFilter::All, None).await;

    assert!(gallery.current.is_none(), "no second entry for the picture");
    assert_eq!(gallery.total, 5);
    let focus = focus_of(&gallery);
    assert_eq!((focus.0, focus.1), (remote_key("https://discogs.example/1"), 1));
}

/// When the catalogs no longer offer the image, the saved entry shows first
/// and the picker focuses it.
#[tokio::test(flavor = "multi_thread")]
async fn a_cover_kept_from_an_image_no_catalog_offers_shows_as_the_saved_cover() {
    let (tables, db, _temp, _files) = seeded().await;
    cover_from_catalog_image(&db, Catalog::Discogs, "https://discogs.example/gone").await;

    let gallery = read_focused(&tables, CoverFilter::All, None).await;

    assert!(gallery.current.is_some());
    assert_eq!(gallery.total, 6);
    assert_eq!(focus_of(&gallery).0, CoverKey::Saved);
}

/// The same address under another catalog is another image.
#[tokio::test(flavor = "multi_thread")]
async fn the_same_address_under_another_catalog_is_not_the_cover() {
    let (tables, db, _temp, _files) = seeded().await;
    cover_from_catalog_image(&db, Catalog::MusicBrainz, "https://discogs.example/1").await;

    let gallery = read_focused(&tables, CoverFilter::All, None).await;

    assert!(gallery.current.is_some());
    assert_eq!(gallery.total, 6);
}

/// With no fetch stored there is no entry to match, so the saved entry shows.
#[tokio::test(flavor = "multi_thread")]
async fn a_cover_kept_from_a_catalog_image_shows_as_saved_while_nothing_is_fetched() {
    let (db, _temp) = live_db(crate::TEST_SCHEMA).await;
    cover_from_catalog_image(&db, Catalog::Discogs, "https://discogs.example/1").await;

    let gallery = read_focused(&ImportTables::new(db), CoverFilter::All, None).await;

    assert!(gallery.current.is_some());
    assert_eq!(gallery.fetch, CoverFetch::NotFetched);
}

/// Write the embedded picture `hash` of the release, held by the audio files
/// `holders`, at `position` in the picker.
async fn embedded(
    db: &Store,
    hash: &str,
    position: u32,
    picture_type: bae_catalogs::remote_image::CoverImageType,
    holders: &[&str],
) -> String {
    let id = bae_util::test_ids::test_uuid(hash);
    bae_records::test_fixtures::test_records(db)
        .write_embedded_picture_for_test(bae_records::NewEmbeddedPicture {
            id: id.clone(),
            release_id: RELEASE_ID.to_string(),
            hash: hash.to_string(),
            position,
            picture_type,
            original: hash.as_bytes().to_vec(),
            original_content_type: ContentType::Jpeg,
            preview: bae_records::NewEmbeddedPreview::Original,
            release_file_ids: holders
                .iter()
                .map(|name| bae_util::test_ids::test_uuid(name))
                .collect(),
        })
        .await
        .unwrap();
    id
}

fn embedded_section(gallery: &CoverGallery) -> &CoverSection {
    gallery.embedded.as_ref().expect("the filter shows the embedded pictures")
}

/// What each entry of the embedded section says: its key, type and number of
/// files.
fn embedded_entries(
    section: &CoverSection,
) -> Vec<(CoverKey, bae_catalogs::remote_image::CoverImageType, u32)> {
    section
        .items
        .iter()
        .map(|item| match &item.label {
            GalleryLabel::Embedded { picture_type, file_count, .. } => {
                (item.key.clone(), *picture_type, *file_count)
            }
            other => panic!("an embedded entry is labelled {other:?}"),
        })
        .collect()
}

/// A release with two embedded pictures lists them after its image files, in
/// the order they were stored, under all and under the release's files, and
/// not under a catalog; each entry counts the files that hold it.
#[tokio::test(flavor = "multi_thread")]
async fn embedded_pictures_are_listed_under_all_and_the_release_files_only() {
    use bae_catalogs::remote_image::CoverImageType;
    let (tables, db, _temp, _files) = seeded().await;
    // Stored out of order, listed by position.
    embedded(&db, "back-hash", 1, CoverImageType::Back, &["file-art"]).await;
    embedded(&db, "front-hash", 0, CoverImageType::Front, &["file-back", "file-art"]).await;
    let expected = vec![
        (CoverKey::Embedded("front-hash".to_string()), CoverImageType::Front, 2),
        (CoverKey::Embedded("back-hash".to_string()), CoverImageType::Back, 1),
    ];

    let all = read(&tables, CoverFilter::All).await;
    assert_eq!(embedded_entries(embedded_section(&all)), expected);
    assert_eq!(embedded_section(&all).count, 2);
    assert_eq!(all.total, 8);
    let files_only = read(&tables, CoverFilter::ReleaseFiles).await;
    assert_eq!(embedded_entries(embedded_section(&files_only)), expected);
    let catalog = read(&tables, CoverFilter::Catalog(Catalog::Discogs)).await;
    assert!(catalog.embedded.is_none());
    let seeded_only = {
        let (tables, _db, _temp, _files) = seeded().await;
        read(&tables, CoverFilter::All).await
    };
    assert!(seeded_only.embedded.is_none(), "a release with no embedded pictures has no section");
}

/// A cover made from an embedded picture is that picture's entry: the saved
/// entry does not show, and the picker focuses the picture.
#[tokio::test(flavor = "multi_thread")]
async fn a_cover_made_from_an_embedded_picture_shows_once_as_that_picture() {
    use bae_catalogs::remote_image::CoverImageType;
    let (tables, db, _temp, _files) = seeded().await;
    embedded(&db, "front-hash", 0, CoverImageType::Front, &["file-back"]).await;
    let back = embedded(&db, "back-hash", 1, CoverImageType::Back, &[]).await;
    bae_records::test_fixtures::test_records(&db)
        .write_cover(bae_records::NewCover {
            picture: bae_records::NewCoverPicture::Embedded { picture_id: back },
            ..bae_records::test_fixtures::test_cover(RELEASE_ID, b"copy")
        })
        .await
        .unwrap();

    let gallery = read_focused(&tables, CoverFilter::All, None).await;

    assert!(gallery.current.is_none(), "no second entry for the picture");
    assert_eq!(gallery.total, 7);
    assert_eq!(
        embedded_entries(embedded_section(&gallery)),
        [
            (CoverKey::Embedded("front-hash".to_string()), CoverImageType::Front, 1),
            (CoverKey::Embedded("back-hash".to_string()), CoverImageType::Back, 0),
        ],
        "a picture only audio the import left out holds counts no files"
    );
    assert_eq!(focus_of(&gallery).0, CoverKey::Embedded("back-hash".to_string()));
}

/// A candidate's picker lists the pictures its tags embed, counting the audio
/// files that hold each, and focuses the one its draft chose.
#[tokio::test(flavor = "multi_thread")]
async fn a_candidates_picker_lists_its_embedded_pictures_and_focuses_its_chosen_one() {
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
    let asked = CoverGalleryRequest {
        owner: CoverGalleryOwner::Candidate(key.clone()),
        filter: CoverFilter::All,
        focus: None,
    };
    let mut live = tables.subscribe_cover_gallery(Some(asked.clone()));

    let gallery = gallery_until(&mut live, &asked, |_| true).await;

    assert_eq!(
        embedded_entries(embedded_section(&gallery)),
        [
            (CoverKey::Embedded(front.hash.clone()), CoverImageType::Front, 2),
            (CoverKey::Embedded(back.hash.clone()), CoverImageType::Back, 1),
        ]
    );
    assert_eq!(focus_of(&gallery).0, CoverKey::Embedded(back.hash.clone()));
    assert!(matches!(
        &gallery.embedded.as_ref().unwrap().items[1].image,
        CoverImageSource::Import(crate::ImportPicture::Embedded { candidate, hash })
            if *candidate == key && *hash == back.hash
    ));
}
