//! A release's gallery: its groups and their order, which picture is the
//! saved cover, what each picture is, and what each catalog shows while this
//! device has no stored list.

use super::*;
use bae_bridge_shared::BridgeCoverImageType;
use bae_catalogs::records::{MetadataRef, ReleaseRecord};
use bae_catalogs::remote_image::{CoverLabel, CoverService, CoverStanding, RemoteImageSet};
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::live_query::{live_db, RELEASE_ID};
use bae_store::test_fixtures::temp_db;
use bae_store::Store;
use bae_util::content_type::ContentType;

/// A cover `catalog`'s service offers at `url`, a Discogs one listed on the
/// page of release 1.
fn offered(url: &str, catalog: Catalog) -> RemoteCover {
    let page = (catalog == Catalog::Discogs)
        .then(|| MetadataRef::stored(Catalog::Discogs, "1").release_page());
    RemoteCover {
        image: RemoteImageSet::original(url.to_string()),
        label: CoverLabel::Lead { release_group: false },
        source: CoverService::from_columns(catalog, page).expect("a catalog that serves covers"),
        standing: CoverStanding::Stated,
    }
}

fn records(db: &Store) -> bae_records::Records {
    bae_records::test_fixtures::test_records(db)
}

async fn image_file(
    db: &Store,
    dir: &bae_util::test_files::TestFolder,
    name: &str,
    kind: ContentType,
) -> String {
    let id = bae_util::test_ids::test_uuid(name);
    bae_records::test_fixtures::aggregate_ordering::insert_file(
        db,
        dir,
        bae_records::NewReleaseFile::new(
            RELEASE_ID,
            name,
            kind,
            bae_records::ReleaseFileRole::Artwork,
            id.clone(),
            time::UtcDateTime::now(),
        ),
        1,
    )
    .await;
    id
}

async fn embedded(db: &Store, hash: &str, position: u32, picture_type: CoverImageType) -> String {
    let id = bae_util::test_ids::test_uuid(hash);
    records(db)
        .write_embedded_picture_for_test(bae_records::NewEmbeddedPicture {
            id: id.clone(),
            release_id: RELEASE_ID.to_string(),
            hash: hash.to_string(),
            position,
            picture_type,
            original: hash.as_bytes().to_vec(),
            original_content_type: ContentType::Jpeg,
            preview: bae_records::NewEmbeddedPreview::Original,
            release_file_ids: Vec::new(),
        })
        .await
        .unwrap();
    id
}

async fn fetched(db: &Store, covers: Option<Vec<RemoteCover>>) {
    bae_records::test_fixtures::test_cover_lists(db).replace(RELEASE_ID, covers).await.unwrap();
}

async fn cover_from(db: &Store, picture: bae_records::NewCoverPicture) {
    records(db)
        .write_cover(bae_records::NewCover {
            picture,
            ..bae_records::test_fixtures::test_cover(RELEASE_ID, b"copy")
        })
        .await
        .unwrap();
}

async fn cover_from_catalog_image(db: &Store, catalog: Catalog, url: &str) {
    cover_from(
        db,
        bae_records::NewCoverPicture::Original {
            bytes: b"copy".to_vec(),
            catalog,
            url: url.to_string(),
        },
    )
    .await;
}

type Gallery = coven::ReconfigurableLiveQuery<
    Option<BridgeReleaseGalleryRequest>,
    Option<BridgeReleaseGallerySnapshot>,
    bae_store::DbError,
>;

/// The request for `release`, focused on nothing.
fn request(release: &str) -> BridgeReleaseGalleryRequest {
    BridgeReleaseGalleryRequest { release_id: release.to_string(), focus: None }
}

/// The read of a desktop's gallery, asked for `request`.
fn subscribe(db: &Store, request: BridgeReleaseGalleryRequest) -> Gallery {
    let gallery = subscribe_release_gallery(db, true);
    gallery.requests().set(Some(request)).unwrap();
    gallery
}

/// The first gallery the read gives for `release` that `accept` takes.
async fn gallery_until(
    gallery: &mut Gallery,
    release: &str,
    accept: impl Fn(&Option<BridgeReleaseGallery>) -> bool,
) -> Option<BridgeReleaseGallery> {
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let event = gallery.next_inline().await.expect("the read runs");
            let Some(snapshot) = event.result.unwrap() else {
                continue;
            };
            if snapshot.request.release_id == release && accept(&snapshot.gallery) {
                break snapshot.gallery;
            }
        }
    })
    .await
    .expect("the read delivered the gallery asked for")
}

/// The gallery of the release now.
async fn read(db: &Store) -> BridgeReleaseGallery {
    let mut gallery = subscribe(db, request(RELEASE_ID));
    gallery_until(&mut gallery, RELEASE_ID, |_| true).await.expect("the library holds the release")
}

fn names(pictures: &[BridgeReleasePicture]) -> Vec<String> {
    pictures
        .iter()
        .map(|picture| match &picture.key {
            BridgeCoverKey::Saved => "saved".to_string(),
            BridgeCoverKey::File { .. } => match &picture.name {
                BridgePictureName::File { name } => name.clone(),
                other => panic!("a file is named {other:?}"),
            },
            BridgeCoverKey::Embedded { hash } => hash.clone(),
            BridgeCoverKey::Remote { url } => url.clone(),
        })
        .collect()
}

/// The pictures of the group of `kind`, none when the gallery has no such
/// group.
fn group_of(
    gallery: &BridgeReleaseGallery,
    kind: BridgeGalleryGroupKind,
) -> Vec<BridgeReleasePicture> {
    gallery
        .groups
        .iter()
        .find(|group| group.kind == kind)
        .map(|group| group.pictures.clone())
        .unwrap_or_default()
}

/// The saved cover's own entry, none when a picture is the cover.
fn cover_entry(gallery: &BridgeReleaseGallery) -> Vec<BridgeReleasePicture> {
    group_of(gallery, BridgeGalleryGroupKind::Cover)
}

fn files(gallery: &BridgeReleaseGallery) -> Vec<BridgeReleasePicture> {
    group_of(gallery, BridgeGalleryGroupKind::ReleaseFiles)
}

fn embedded_pictures(gallery: &BridgeReleaseGallery) -> Vec<BridgeReleasePicture> {
    group_of(gallery, BridgeGalleryGroupKind::Embedded)
}

/// Each catalog group's source name, whether it waits, its count and its
/// pictures' names.
fn catalogs(gallery: &BridgeReleaseGallery) -> Vec<(String, bool, u32, Vec<String>)> {
    gallery
        .groups
        .iter()
        .filter_map(|group| match &group.kind {
            BridgeGalleryGroupKind::Catalog { source_name } => {
                Some((source_name.clone(), group.waiting, group.count, names(&group.pictures)))
            }
            _ => None,
        })
        .collect()
}

/// The names of the pictures that are the saved cover.
fn covers(gallery: &BridgeReleaseGallery) -> Vec<String> {
    let all = gallery.groups.iter().flat_map(|group| &group.pictures);
    let cover = all.filter(|picture| picture.choice == BridgeCoverChoice::Cover);
    names(&cover.cloned().collect::<Vec<_>>())
}

/// The release has a saved cover, image files of four kinds (two images, and
/// a PDF and a BMP the gallery never shows), two embedded pictures and the covers of
/// two catalogs.
async fn seeded() -> (Store, bae_util::test_files::TestFolder, bae_util::test_files::TestFolder) {
    let (db, temp) = live_db(bae_app_base::SCHEMA).await;
    let files = bae_util::test_files::TestFolder::new();
    bae_records::test_fixtures::write_cover(&records(&db), RELEASE_ID, "saved cover").await;
    image_file(&db, &files, "Back 10.jpg", ContentType::Jpeg).await;
    image_file(&db, &files, "Back 2.png", ContentType::Png).await;
    image_file(&db, &files, "booklet.pdf", ContentType::Pdf).await;
    image_file(&db, &files, "scan.bmp", ContentType::Bmp).await;
    // Stored out of order, listed by position.
    embedded(&db, "back-hash", 1, CoverImageType::Back).await;
    embedded(&db, "front-hash", 0, CoverImageType::Front).await;
    fetched(
        &db,
        Some(vec![
            offered("https://discogs.example/1", Catalog::Discogs),
            offered("https://caa.example/front", Catalog::MusicBrainz),
            offered("https://discogs.example/2", Catalog::Discogs),
        ]),
    )
    .await;
    (db, temp, files)
}

/// A gallery lists the release's image files, its embedded pictures, then each
/// catalog that offered pictures, and shows the saved cover first when no
/// picture is it.
#[tokio::test(flavor = "multi_thread")]
async fn a_gallery_groups_files_embedded_pictures_and_catalogs_in_order() {
    let (db, _temp, _files) = seeded().await;

    let gallery = read(&db).await;

    assert_eq!(names(&cover_entry(&gallery)), ["saved"]);
    assert_eq!(names(&files(&gallery)), ["Back 2.png", "Back 10.jpg"]);
    assert_eq!(names(&embedded_pictures(&gallery)), ["front-hash", "back-hash"]);
    assert_eq!(
        catalogs(&gallery),
        [
            (
                "Discogs".to_string(),
                false,
                2,
                vec![
                    "https://discogs.example/1".to_string(),
                    "https://discogs.example/2".to_string()
                ]
            ),
            (
                "Cover Art Archive".to_string(),
                false,
                1,
                vec!["https://caa.example/front".to_string()]
            ),
        ],
        "the catalog that offered first comes first, each with its pictures in offered order"
    );
    assert_eq!(covers(&gallery), ["saved"]);
    let embedded_kinds: Vec<_> = embedded_pictures(&gallery)
        .iter()
        .map(|picture| match &picture.name {
            BridgePictureName::Embedded { picture_type, file_count } => {
                (*picture_type, *file_count)
            }
            other => panic!("an embedded picture is {other:?}"),
        })
        .collect();
    assert_eq!(embedded_kinds, [(BridgeCoverImageType::Front, 0), (BridgeCoverImageType::Back, 0)]);
}

/// A release with nothing to show has empty groups, and a release the library
/// does not hold has no gallery.
#[tokio::test(flavor = "multi_thread")]
async fn a_release_with_nothing_has_empty_groups_and_a_missing_release_none() {
    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    let gallery = read(&db).await;
    assert_eq!(
        gallery,
        BridgeReleaseGallery {
            groups: vec![],
            pending: vec![],
            waiting: false,
            catalog_linked: false,
            cover: None,
            shows_strip: false,
            keeps_discogs_line: false,
            shown: None,
        }
    );

    let missing = bae_util::test_ids::test_uuid("no such release");
    let mut read = subscribe(&db, request(&missing));
    assert_eq!(gallery_until(&mut read, &missing, |_| true).await, None);
}

/// A cover made from one of the release's image files is that file's entry.
#[tokio::test(flavor = "multi_thread")]
async fn a_cover_made_from_an_image_file_is_that_file() {
    let (db, _temp, _files) = seeded().await;
    let back = bae_util::test_ids::test_uuid("Back 2.png");
    cover_from(&db, bae_records::NewCoverPicture::ReleaseFile { file_id: back }).await;

    let gallery = read(&db).await;

    assert_eq!(cover_entry(&gallery), vec![], "no second entry for the picture");
    assert_eq!(covers(&gallery), ["Back 2.png"]);
}

/// A cover made from an embedded picture is that picture's entry.
#[tokio::test(flavor = "multi_thread")]
async fn a_cover_made_from_an_embedded_picture_is_that_picture() {
    let (db, _temp, _files) = seeded().await;
    let back = bae_util::test_ids::test_uuid("back-hash");
    cover_from(&db, bae_records::NewCoverPicture::Embedded { picture_id: back }).await;

    let gallery = read(&db).await;

    assert_eq!(cover_entry(&gallery), vec![]);
    assert_eq!(covers(&gallery), ["back-hash"]);
}

/// A cover kept from a catalog image the last fetch stored is that catalog's
/// entry; the same address under another catalog is another image.
#[tokio::test(flavor = "multi_thread")]
async fn a_cover_kept_from_an_offered_catalog_image_is_that_entry() {
    let (db, _temp, _files) = seeded().await;
    cover_from_catalog_image(&db, Catalog::Discogs, "https://discogs.example/2").await;

    let gallery = read(&db).await;

    assert_eq!(cover_entry(&gallery), vec![]);
    assert_eq!(covers(&gallery), ["https://discogs.example/2"]);

    cover_from_catalog_image(&db, Catalog::MusicBrainz, "https://discogs.example/2").await;
    let other = read(&db).await;
    assert_eq!(names(&cover_entry(&other)), ["saved"]);
}

/// A cover made from an image the catalog no longer offers is the saved cover,
/// first.
#[tokio::test(flavor = "multi_thread")]
async fn a_cover_kept_from_an_image_no_catalog_offers_is_the_saved_cover() {
    let (db, _temp, _files) = seeded().await;
    cover_from_catalog_image(&db, Catalog::Discogs, "https://discogs.example/gone").await;

    let gallery = read(&db).await;

    assert_eq!(names(&cover_entry(&gallery)), ["saved"]);
    assert_eq!(covers(&gallery), ["saved"]);
}

fn pressing(catalog: Catalog, key: &str) -> ReleaseRecord {
    ReleaseRecord::stored(&MetadataRef::stored(catalog, key), None)
}

/// With no stored list, each catalog the release's records name shows as a
/// group no list has answered for, in the order surfaces list catalogs, and
/// catalogs that offer no pictures are left out.
#[tokio::test(flavor = "multi_thread")]
async fn with_no_stored_list_each_catalog_the_records_name_is_unlisted() {
    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    records(&db)
        .insert_release_records(
            RELEASE_ID,
            &[
                pressing(Catalog::Discogs, "d-1"),
                pressing(Catalog::Bandcamp, "b-1"),
                pressing(Catalog::MusicBrainz, "mb-1"),
            ],
        )
        .await
        .unwrap();

    let gallery = read(&db).await;

    assert_eq!(catalogs(&gallery), vec![], "a catalog with no picture is not a group");
    assert_eq!(
        gallery.pending,
        ["Cover Art Archive", "Discogs"],
        "the sheet draws none of them, and the strip names each, in the order surfaces list catalogs"
    );
    assert!(gallery.waiting);
}

/// While no list is stored, a cover made from a catalog's image is the first
/// entry of that catalog's group, which waits for its list behind it, and
/// the cover has no entry of its own.
#[tokio::test(flavor = "multi_thread")]
async fn with_no_stored_list_the_cover_is_first_in_its_own_catalog() {
    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    records(&db)
        .insert_release_records(
            RELEASE_ID,
            &[pressing(Catalog::Discogs, "d-1"), pressing(Catalog::MusicBrainz, "mb-1")],
        )
        .await
        .unwrap();
    cover_from_catalog_image(&db, Catalog::Discogs, "https://discogs.example/1").await;

    let gallery = read(&db).await;

    assert_eq!(cover_entry(&gallery), vec![]);
    assert_eq!(catalogs(&gallery), [("Discogs".to_string(), true, 1, vec!["saved".to_string()])]);
    assert_eq!(gallery.pending, ["Cover Art Archive"]);
    assert_eq!(covers(&gallery), ["saved"]);
}

/// The cover's own catalog shows even when the release's records do not name
/// it.
#[tokio::test(flavor = "multi_thread")]
async fn with_no_stored_list_the_covers_catalog_shows_without_a_record() {
    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    cover_from_catalog_image(&db, Catalog::MusicBrainz, "https://caa.example/front").await;

    let gallery = read(&db).await;

    assert_eq!(cover_entry(&gallery), vec![]);
    assert_eq!(
        catalogs(&gallery),
        [("Cover Art Archive".to_string(), true, 1, vec!["saved".to_string()])]
    );
    assert_eq!(covers(&gallery), ["saved"]);
}

/// A release no catalog links has no catalog groups once a fetch stored that,
/// and its catalog cover is the saved cover.
#[tokio::test(flavor = "multi_thread")]
async fn an_unlinked_release_has_no_catalog_groups() {
    let (db, _temp, _files) = seeded().await;
    cover_from_catalog_image(&db, Catalog::Discogs, "https://discogs.example/1").await;
    fetched(&db, None).await;

    let gallery = read(&db).await;

    assert_eq!(catalogs(&gallery), vec![]);
    assert_eq!(names(&cover_entry(&gallery)), ["saved"]);
}

/// A fetch reaches an open gallery: its catalogs turn from waiting to listed,
/// and a release with another id is a new request on the same read.
#[tokio::test(flavor = "multi_thread")]
async fn a_fetch_reaches_an_open_gallery() {
    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    records(&db)
        .insert_release_records(RELEASE_ID, &[pressing(Catalog::Discogs, "d-1")])
        .await
        .unwrap();
    let mut gallery = subscribe(&db, request(RELEASE_ID));
    let before = gallery_until(&mut gallery, RELEASE_ID, |_| true).await.unwrap();
    assert_eq!(before.pending, ["Discogs"]);
    assert!(before.waiting);

    fetched(&db, Some(vec![offered("https://discogs.example/9", Catalog::Discogs)])).await;

    let after = gallery_until(&mut gallery, RELEASE_ID, |read| {
        read.as_ref().is_some_and(|gallery| !gallery.waiting)
    })
    .await
    .unwrap();
    assert_eq!(
        catalogs(&after),
        [("Discogs".to_string(), false, 1, vec!["https://discogs.example/9".to_string()])]
    );
}

/// A release is linked to a catalog while its records name one that offers
/// pictures and no fetch says otherwise, and once a fetch stored that a
/// catalog links it; one no catalog links is not, whatever a fetch stored
/// before.
#[tokio::test(flavor = "multi_thread")]
async fn a_release_is_linked_when_a_fetch_or_its_records_say_a_catalog_links_it() {
    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    assert!(!read(&db).await.catalog_linked, "no records and no fetch name no catalog");

    records(&db)
        .insert_release_records(RELEASE_ID, &[pressing(Catalog::Discogs, "d-1")])
        .await
        .unwrap();
    assert!(read(&db).await.catalog_linked, "the records name a catalog");

    fetched(&db, None).await;
    assert!(!read(&db).await.catalog_linked, "the fetch found no linked catalog release");

    fetched(&db, Some(vec![])).await;
    assert!(read(&db).await.catalog_linked, "the fetch found a linked release with no pictures");
}

/// The gallery shows the picture the request focuses while the gallery has
/// it, otherwise the saved cover, otherwise the first picture, with its place
/// and the pictures around it.
#[tokio::test(flavor = "multi_thread")]
async fn the_gallery_shows_the_focused_picture_else_the_cover_else_the_first() {
    let (db, _temp, _files) = seeded().await;
    let back = bae_util::test_ids::test_uuid("Back 2.png");
    cover_from(&db, bae_records::NewCoverPicture::ReleaseFile { file_id: back.clone() }).await;

    let resting = read(&db).await.shown.expect("the gallery has pictures");
    assert_eq!(resting.picture.key, BridgeCoverKey::File { file_id: back });

    let first = files(&read(&db).await)[0].key.clone();
    let mut gallery = subscribe(
        &db,
        BridgeReleaseGalleryRequest {
            release_id: RELEASE_ID.to_string(),
            focus: Some(first.clone()),
        },
    );
    let shown = gallery_until(&mut gallery, RELEASE_ID, |_| true)
        .await
        .and_then(|gallery| gallery.shown)
        .expect("the gallery has pictures");
    assert_eq!((shown.picture.key, shown.position), (first, 0));
    let around = shown.neighbours.expect("the gallery has several pictures");
    assert_ne!(around.previous, around.next);
}

/// The gallery tells the saved cover's key, and shows its strip when it has
/// several pictures or waits for a list.
#[tokio::test(flavor = "multi_thread")]
async fn the_gallery_names_the_cover_and_says_whether_the_strip_shows() {
    let (db, _temp, _files) = seeded().await;
    let gallery = read(&db).await;
    assert_eq!(gallery.cover, Some(BridgeCoverKey::Saved));
    assert!(gallery.shows_strip, "several pictures");

    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    records(&db)
        .insert_release_records(RELEASE_ID, &[pressing(Catalog::Discogs, "d-1")])
        .await
        .unwrap();
    let waiting = read(&db).await;
    assert!(waiting.shows_strip, "a lone catalog still to arrive shows the strip");

    let (db, _temp) = live_db(bae_app_base::SCHEMA).await;
    let files = bae_util::test_files::TestFolder::new();
    let only = image_file(&db, &files, "front.png", ContentType::Png).await;
    cover_from(&db, bae_records::NewCoverPicture::ReleaseFile { file_id: only }).await;
    let lone = read(&db).await;
    assert!(!lone.shows_strip, "one picture and nothing awaited");
}

/// A device that does not download catalog pictures has no catalog group and
/// awaits no list, and a cover kept from a catalog's image is its own entry.
#[tokio::test(flavor = "multi_thread")]
async fn a_device_that_downloads_no_catalog_pictures_has_none() {
    let (db, _temp, _files) = seeded().await;
    cover_from_catalog_image(&db, Catalog::Discogs, "https://discogs.example/2").await;
    let mut read = subscribe_release_gallery(&db, false);
    read.requests().set(Some(request(RELEASE_ID))).unwrap();

    let gallery = gallery_until(&mut read, RELEASE_ID, |_| true).await.unwrap();

    assert_eq!(catalogs(&gallery), vec![]);
    assert!(!gallery.waiting && gallery.pending.is_empty());
    assert_eq!(names(&cover_entry(&gallery)), ["saved"]);
}

/// Each picture is keyed, sourced and selected by what it is: a file by its
/// id from the release's own copy, an embedded picture by its hash, a catalog's
/// picture by its address from the catalog, and the saved cover by no file,
/// with nothing to select.
#[tokio::test(flavor = "multi_thread")]
async fn each_picture_is_keyed_sourced_and_selected_by_what_it_is() {
    let (db, _temp, _files) = seeded().await;

    let gallery = read(&db).await;

    let saved = &cover_entry(&gallery)[0];
    assert!(matches!(&saved.key, BridgeCoverKey::Saved));
    assert!(matches!(
        &saved.image,
        BridgeCoverImageSource::ReleaseImage { source: BridgeGallerySource::Cover { .. }, .. }
    ));
    assert_eq!(saved.choice, BridgeCoverChoice::Cover);
    let file = &files(&gallery)[0];
    let id = bae_util::test_ids::test_uuid("Back 2.png");
    assert_eq!(file.key, BridgeCoverKey::File { file_id: id.clone() });
    assert_eq!(
        file.image,
        BridgeCoverImageSource::ReleaseImage {
            release_id: RELEASE_ID.to_string(),
            source: BridgeGallerySource::ReleaseFile { file_id: id.clone() },
        }
    );
    let selection = BridgeCoverSelection::ReleaseImage { file_id: id };
    assert_eq!(file.choice, BridgeCoverChoice::Offered { selection });
    let embedded = &embedded_pictures(&gallery)[0];
    let hash = "front-hash".to_string();
    assert_eq!(embedded.key, BridgeCoverKey::Embedded { hash: hash.clone() });
    let selection = BridgeCoverSelection::EmbeddedCover { hash };
    assert_eq!(embedded.choice, BridgeCoverChoice::Offered { selection });
    let remote = &gallery
        .groups
        .iter()
        .find(|group| matches!(group.kind, BridgeGalleryGroupKind::Catalog { .. }))
        .expect("a catalog offered pictures")
        .pictures[0];
    assert!(matches!(&remote.image, BridgeCoverImageSource::Remote { .. }));
    assert!(matches!(
        &remote.name,
        BridgePictureName::Catalog { label: BridgeCoverLabel::Lead { .. } }
    ));
    assert!(matches!(
        &remote.choice,
        BridgeCoverChoice::Offered { selection: BridgeCoverSelection::RemoteCover { .. } }
    ));
}

/// The page of the Discogs release `7`, the record that `discogs_record` gives
/// the release.
const RECORD_PAGE: &str = "https://www.discogs.com/release/7";

/// The page the release's values came from.
const VALUES_PAGE: &str = "https://www.discogs.com/release/99";

async fn discogs_record(db: &Store) {
    records(db)
        .insert_release_records(RELEASE_ID, &[pressing(Catalog::Discogs, "7")])
        .await
        .unwrap();
}

/// A release whose values came from [`VALUES_PAGE`], with no record, and one
/// Discogs picture in its stored list.
async fn release_with_a_values_page() -> (Store, bae_util::test_files::TestFolder) {
    let (db, temp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .album("album", "Album Title", None, &[])
        .release("album", RELEASE_ID)
        .edit(|rows| rows.releases[0].discogs_page = Some(url::Url::parse(VALUES_PAGE).unwrap()))
        .write(&records(&db))
        .await;
    fetched(&db, Some(vec![offered("https://discogs.example/1", Catalog::Discogs)])).await;
    (db, temp)
}

/// The page the notice of the group of `kind` opens.
fn group_page(gallery: &BridgeReleaseGallery, kind: &BridgeGalleryGroupKind) -> Option<String> {
    let group = gallery.groups.iter().find(|group| &group.kind == kind).expect("the group");
    group.discogs_page.clone().map(String::from)
}

fn discogs_group() -> BridgeGalleryGroupKind {
    BridgeGalleryGroupKind::Catalog { source_name: "Discogs".to_string() }
}

/// The page the notice beside the shown picture opens, for a gallery focused
/// on `focus`.
async fn shown_page(db: &Store, focus: BridgeCoverKey) -> Option<String> {
    let request = BridgeReleaseGalleryRequest { focus: Some(focus), ..request(RELEASE_ID) };
    let mut gallery = subscribe(db, request);
    let gallery = gallery_until(&mut gallery, RELEASE_ID, |_| true).await.unwrap();
    gallery.shown.expect("a picture is shown").discogs_page.map(String::from)
}

#[tokio::test(flavor = "multi_thread")]
async fn the_discogs_group_opens_the_page_of_the_releases_discogs_record() {
    let (db, _temp, _files) = seeded().await;
    discogs_record(&db).await;

    let gallery = read(&db).await;

    assert_eq!(group_page(&gallery, &discogs_group()).as_deref(), Some(RECORD_PAGE));
    assert!(gallery.keeps_discogs_line);
    let other_pages: Vec<_> = gallery
        .groups
        .iter()
        .filter(|group| group.kind != discogs_group())
        .filter_map(|group| group.discogs_page.clone())
        .collect();
    assert_eq!(other_pages, vec![]);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shown_discogs_picture_has_the_notices_page() {
    let (db, _temp, _files) = seeded().await;
    discogs_record(&db).await;

    let url = "https://discogs.example/2".to_string();
    let shown = shown_page(&db, BridgeCoverKey::Remote { url }).await;

    assert_eq!(shown.as_deref(), Some(RECORD_PAGE));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_shown_picture_from_elsewhere_has_no_notice() {
    let (db, _temp, _files) = seeded().await;
    discogs_record(&db).await;

    let file_id = bae_util::test_ids::test_uuid("Back 2.png");
    let shown = shown_page(&db, BridgeCoverKey::File { file_id }).await;

    assert_eq!(shown, None);
}

#[tokio::test(flavor = "multi_thread")]
async fn with_no_discogs_record_the_notice_opens_the_page_the_values_came_from() {
    let (db, _temp) = release_with_a_values_page().await;

    let gallery = read(&db).await;

    assert_eq!(group_page(&gallery, &discogs_group()).as_deref(), Some(VALUES_PAGE));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_discogs_picture_with_no_page_to_open_has_no_notice() {
    let (db, _temp, _files) = seeded().await;

    let gallery = read(&db).await;

    assert_eq!(group_page(&gallery, &discogs_group()), None);
    assert!(!gallery.keeps_discogs_line);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_saved_cover_from_discogs_has_the_page_in_its_own_group() {
    let (db, _temp, _files) = seeded().await;
    discogs_record(&db).await;
    cover_from_catalog_image(&db, Catalog::Discogs, "https://discogs.example/gone").await;

    let gallery = read(&db).await;

    let page = group_page(&gallery, &BridgeGalleryGroupKind::Cover);
    assert_eq!(page.as_deref(), Some(RECORD_PAGE));
}

#[tokio::test(flavor = "multi_thread")]
async fn a_saved_cover_from_another_source_has_no_notice() {
    let (db, _temp, _files) = seeded().await;
    discogs_record(&db).await;

    let gallery = read(&db).await;

    assert_eq!(group_page(&gallery, &BridgeGalleryGroupKind::Cover), None);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_phones_saved_cover_from_discogs_has_the_page() {
    let (db, _temp, _files) = seeded().await;
    discogs_record(&db).await;
    cover_from_catalog_image(&db, Catalog::Discogs, "https://discogs.example/2").await;
    let mut read = subscribe_release_gallery(&db, false);
    read.requests().set(Some(request(RELEASE_ID))).unwrap();

    let gallery = gallery_until(&mut read, RELEASE_ID, |_| true).await.unwrap();

    let page = group_page(&gallery, &BridgeGalleryGroupKind::Cover);
    assert_eq!(page.as_deref(), Some(RECORD_PAGE));
    assert!(gallery.keeps_discogs_line);
}

/// A release's image file as the gallery lists it, its cover or not.
fn listed_file(file_id: &str, is_cover: bool) -> BridgeReleasePicture {
    BridgeReleasePicture {
        key: BridgeCoverKey::File { file_id: file_id.to_string() },
        image: BridgeCoverImageSource::ReleaseImage {
            release_id: RELEASE_ID.to_string(),
            source: BridgeGallerySource::ReleaseFile { file_id: file_id.to_string() },
        },
        name: BridgePictureName::File { name: file_id.to_string() },
        choice: BridgeCoverChoice::of(
            is_cover,
            BridgeCoverSelection::ReleaseImage { file_id: file_id.to_string() },
        ),
    }
}

fn file_group(pictures: Vec<BridgeReleasePicture>) -> BridgeReleasePictureGroup {
    BridgeReleasePictureGroup {
        kind: BridgeGalleryGroupKind::ReleaseFiles,
        count: pictures.len() as u32,
        #[cfg(desktop)]
        waiting: false,
        discogs_page: None,
        pictures,
    }
}

#[test]
fn a_gallery_with_no_focus_shows_the_cover() {
    let groups = [file_group(vec![listed_file("front", false), listed_file("back", true)])];
    let shown = BridgeReleaseShown::of(&groups, 2, None).unwrap();
    assert_eq!((shown.picture, shown.position), (listed_file("back", true), 1));
}

#[test]
fn a_lone_picture_of_a_gallery_has_no_neighbours() {
    let groups = [file_group(vec![listed_file("front", true)])];
    assert_eq!(BridgeReleaseShown::of(&groups, 1, None).unwrap().neighbours, None);
}
