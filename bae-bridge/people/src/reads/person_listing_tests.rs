//! A person page's listing: what the library holds and what the catalogs list
//! beyond it, in windows across the two, and where each list stands.

use super::*;
use crate::types::{
    BridgeAlbumLayout, BridgeListedAlbum, BridgeListedWork, BridgeListsNotice, BridgePersonListing,
};
use bae_catalogs::artist_lists::{
    AlbumPage, AlbumSection, ArtistList, ListedAlbum, ListedItem, ListedWork as CatalogWork,
};
use bae_catalogs::catalog::Catalog;
use bae_catalogs::musicbrainz::DiscogsPage;
use bae_catalogs::records::{MetadataRef, ReleaseRecord};
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::{delete_release, test_records};
use bae_records::Records;
use bae_store::test_fixtures::temp_db;
use bae_views::person_page::PersonSectionKind;

const PERSON: &str = "0a1b2c3d-0001-4000-8000-000000000001";
const COMPOSER: &str = "0a1b2c3d-0001-4000-8000-000000000002";
const MUSICBRAINZ_ARTIST: &str = "7c000000-0000-4000-8000-000000000007";
const DISCOGS_ARTIST: &str = "4242";

const ALBUM_HELD: &str = "0a1b2c3d-0002-4000-8000-000000000001";
const ALBUM_UNCREDITED: &str = "0a1b2c3d-0002-4000-8000-000000000002";
const RELEASE_HELD: &str = "0a1b2c3d-0003-4000-8000-000000000001";
const RELEASE_UNCREDITED: &str = "0a1b2c3d-0003-4000-8000-000000000002";

const GROUP_HELD: &str = "11111111-0000-4000-8000-000000000001";
const GROUP_LACKED: &str = "11111111-0000-4000-8000-000000000002";
const GROUP_UNCREDITED: &str = "11111111-0000-4000-8000-000000000003";

const WORK_CREDITED: &str = "0a1b2c3d-0005-4000-8000-000000000001";
const WORK_UNCREDITED: &str = "0a1b2c3d-0005-4000-8000-000000000002";

/// A page whose rows of tiles hold four.
const FOUR_TILES: BridgeAlbumLayout = BridgeAlbumLayout::Tiles { per_row: 4 };

async fn library() -> (Store, Records, bae_util::test_files::TestFolder) {
    let (db, folder) = temp_db(bae_app_base::SCHEMA).await;
    let records = test_records(&db);
    RecordsFixture::new()
        .artist(PERSON, "Person Name")
        .catalog_ids(PERSON, Some(DISCOGS_ARTIST), Some(MUSICBRAINZ_ARTIST))
        .artist(COMPOSER, "Composer Name")
        .album(ALBUM_HELD, "Album Held", Some(1999), &[PERSON])
        .release(ALBUM_HELD, RELEASE_HELD)
        .album(ALBUM_UNCREDITED, "Album Uncredited", Some(2001), &[COMPOSER])
        .release(ALBUM_UNCREDITED, RELEASE_UNCREDITED)
        .work(WORK_CREDITED, "Work Credited")
        .composer(WORK_CREDITED, PERSON)
        .work(WORK_UNCREDITED, "Work Uncredited")
        .composer(WORK_UNCREDITED, COMPOSER)
        .write(&records)
        .await;
    records.insert_release_records(RELEASE_HELD, &[musicbrainz_group(GROUP_HELD)]).await.unwrap();
    (db, records, folder)
}

fn musicbrainz_group(id: &str) -> ReleaseRecord {
    ReleaseRecord::album(&MetadataRef::new(Catalog::MusicBrainz, id).expect("a MusicBrainz id"))
}

/// A release group as MusicBrainz lists it.
fn group_album(group: &str, title: &str, year: i32) -> ListedItem {
    album(AlbumPage::ReleaseGroup(group.to_string()), title, year)
}

/// A master as Discogs lists it, with the release group that links it.
fn master_album(master: &str, title: &str, year: i32, group: Option<&str>) -> ListedItem {
    let page = DiscogsPage::Master(master.to_string());
    album(AlbumPage::Discogs { page, release_group: group.map(str::to_string) }, title, year)
}

fn album(page: AlbumPage, title: &str, year: i32) -> ListedItem {
    ListedItem::Album(ListedAlbum {
        page,
        title: title.to_string(),
        credit: Some("Person Name".to_string()),
        year: Some(year),
        cover_url: None,
        sections: vec![AlbumSection::Albums],
    })
}

fn work(id: String, title: &str, part_of: Option<&str>) -> ListedItem {
    ListedItem::Work(CatalogWork {
        id,
        title: title.to_string(),
        credit: Some("Person Name".to_string()),
        part_of: part_of.map(str::to_string),
    })
}

/// MusicBrainz lists the held album, one the library lacks and one it holds
/// without crediting the person; Discogs lists the lacked one too, and one that
/// no release group links.
async fn save_album_lists(records: &Records) {
    records
        .save_artist_list_for_test(
            ArtistList::MusicBrainzAlbums,
            MUSICBRAINZ_ARTIST,
            vec![
                group_album(GROUP_HELD, "Album Held", 1999),
                group_album(GROUP_LACKED, "Album Lacked", 1990),
                group_album(GROUP_UNCREDITED, "Album Uncredited", 2001),
            ],
        )
        .await
        .unwrap();
    records
        .save_artist_list_for_test(
            ArtistList::Discogs,
            DISCOGS_ARTIST,
            vec![
                master_album("10", "Album Lacked", 1990, Some(GROUP_LACKED)),
                master_album("11", "Album Unlinked", 1980, None),
            ],
        )
        .await
        .unwrap();
}

async fn listing(db: &Store) -> BridgePersonListing {
    listing_laid_out(db, FOUR_TILES).await
}

async fn listing_laid_out(db: &Store, layout: BridgeAlbumLayout) -> BridgePersonListing {
    subscribe_person_listing(db, PERSON, layout)
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap()
}

/// How many items the section `kind` lists and how many the library holds.
fn counts(
    listing: &BridgePersonListing,
    kind: crate::types::BridgePersonSectionKind,
) -> (u64, u64) {
    let section = listing.sections.iter().find(|section| section.kind == kind).expect("a section");
    (section.count, section.held)
}

/// A window of a section's list: its position, what each row names (a held
/// album's title, a work's, or a lacked item's id), where it says the page ends
/// the section (an album section's count, the *Works* section's rows shown),
/// and whether the whole list's Discogs notice has a page.
struct Window {
    before: u64,
    names: Vec<String>,
    end: u64,
    discogs: bool,
}

async fn window(db: &Store, section: PersonSectionKind, window: ListWindow) -> Window {
    let read = subscribe_person_listing_window(db, PERSON, section, window)
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap();
    match read {
        ListingWindow::Albums { read, count, discogs_page } => Window {
            before: read.before.row,
            names: read.rows.into_iter().map(|(row, _key)| album_name(row)).collect(),
            end: count,
            discogs: discogs_page.is_some(),
        },
        ListingWindow::Works { read, shown } => Window {
            before: read.before.row,
            names: read.rows.into_iter().map(|(row, _key)| work_name(row)).collect(),
            end: shown,
            discogs: false,
        },
    }
}

fn album_name(row: BridgeListedAlbum) -> String {
    match row {
        BridgeListedAlbum::Held { album } => {
            assert_eq!(album.display_artist_line, None, "an Albums tile shows its year alone");
            album.album.title
        }
        BridgeListedAlbum::Lacked { item } => {
            assert_eq!(item.credit, None, "an Albums tile shows its year alone");
            item.id
        }
    }
}

fn work_name(row: BridgeListedWork) -> String {
    match row {
        BridgeListedWork::Credited { work } => work.work.title,
        BridgeListedWork::Catalogued { work } => format!("held {}", work.title),
        BridgeListedWork::Lacked { item } => item.id,
    }
}

#[tokio::test]
async fn an_album_both_catalogs_list_is_one_item_after_the_held_ones() {
    let (db, records, _folder) = library().await;
    records
        .insert_release_records(RELEASE_UNCREDITED, &[musicbrainz_group(GROUP_UNCREDITED)])
        .await
        .unwrap();
    save_album_lists(&records).await;

    let listing = listing(&db).await;
    assert_eq!(counts(&listing, crate::types::BridgePersonSectionKind::Albums), (4, 2));
    let read = window(&db, PersonSectionKind::Albums, ListWindow { from: None, limit: 10 }).await;
    assert_eq!((read.before, read.end), (0, 4));
    assert_eq!(read.names, ["Album Held", "Album Uncredited", "master:11", GROUP_LACKED]);
    // Discogs named the lacked albums, among those the page shows too.
    assert!(listing.sections[0].discogs_page.is_some());
    assert!(read.discogs);
}

/// The limit of a section of albums, what it shows, its **See all** and its
/// Discogs notice follow how the page lays albums out.
#[tokio::test]
async fn a_section_of_albums_shows_two_rows_of_tiles_or_five_rows() {
    let (db, records, _folder) = library().await;
    // The library's one album, five that only MusicBrainz lists, and after
    // those one that only Discogs does.
    let lacked = (1..=5)
        .map(|at| group_album(&format!("11111111-0000-4000-8000-00000000001{at}"), "Lacked", 1990));
    records
        .save_artist_list_for_test(
            ArtistList::MusicBrainzAlbums,
            MUSICBRAINZ_ARTIST,
            lacked.collect(),
        )
        .await
        .unwrap();
    records
        .save_artist_list_for_test(
            ArtistList::Discogs,
            DISCOGS_ARTIST,
            vec![master_album("11", "Album Unlinked", 1995, None)],
        )
        .await
        .unwrap();

    let albums = |listing: BridgePersonListing| {
        let section = listing
            .sections
            .into_iter()
            .find(|section| section.kind == crate::types::BridgePersonSectionKind::Albums)
            .expect("an Albums section");
        let notice = section.discogs_page.is_some();
        (section.count, section.most, section.shown, section.shows_see_all, notice)
    };

    let one_tile = listing_laid_out(&db, BridgeAlbumLayout::Tiles { per_row: 1 }).await;
    assert_eq!(albums(one_tile), (7, 2, 2, true, false));
    let rows = listing_laid_out(&db, BridgeAlbumLayout::Rows).await;
    assert_eq!(albums(rows), (7, 5, 5, true, false));
    let four_tiles = listing_laid_out(&db, FOUR_TILES).await;
    assert_eq!(albums(four_tiles), (7, 8, 7, false, true));
}

#[tokio::test]
async fn a_window_from_a_key_in_either_part_starts_at_its_position() {
    let (db, records, _folder) = library().await;
    save_album_lists(&records).await;
    let count = subscribe_person_listing_count(&db, PERSON, &PersonSectionKind::Albums)
        .next_inline()
        .await
        .unwrap()
        .unwrap();
    assert_eq!(count, (4, 4));

    let all =
        window(&db, PersonSectionKind::Albums, ListWindow { from: None, limit: 10 }).await.names;
    for position in 0..4 {
        let key = person_listing_key_at(&db, PERSON, PersonSectionKind::Albums, position)
            .await
            .unwrap()
            .expect("a key");
        let from = ListWindow { from: Some(key), limit: 10 };
        let read = window(&db, PersonSectionKind::Albums, from).await;
        // A window that starts in the catalog part says the same end and notice.
        assert_eq!((read.before, read.end, read.discogs), (position, 4, true));
        assert_eq!(read.names, all[position as usize..]);
    }
    let past = person_listing_key_at(&db, PERSON, PersonSectionKind::Albums, 9).await.unwrap();
    let last = person_listing_key_at(&db, PERSON, PersonSectionKind::Albums, 3).await.unwrap();
    assert_eq!(past, last);
}

#[tokio::test]
async fn an_album_imported_after_its_list_was_saved_moves_to_held_and_back() {
    let (db, records, _folder) = library().await;
    save_album_lists(&records).await;
    let albums = crate::types::BridgePersonSectionKind::Albums;
    assert_eq!(counts(&listing(&db).await, albums.clone()), (4, 1));

    RecordsFixture::new()
        .album("0a1b2c3d-0002-4000-8000-000000000003", "Album Lacked", Some(1990), &[PERSON])
        .release("0a1b2c3d-0002-4000-8000-000000000003", "0a1b2c3d-0003-4000-8000-000000000003")
        .write(&records)
        .await;
    records
        .insert_release_records(
            "0a1b2c3d-0003-4000-8000-000000000003",
            &[musicbrainz_group(GROUP_LACKED)],
        )
        .await
        .unwrap();
    assert_eq!(counts(&listing(&db).await, albums.clone()), (4, 2));

    delete_release(&records, "0a1b2c3d-0003-4000-8000-000000000003").await;
    assert_eq!(counts(&listing(&db).await, albums), (4, 1));
}

#[tokio::test]
async fn an_album_held_with_its_discogs_record_alone_is_held_in_both_lists() {
    let (db, records, _folder) = library().await;
    let master = MetadataRef::new(Catalog::Discogs, "10".to_string()).expect("a Discogs id");
    records
        .insert_release_records(RELEASE_UNCREDITED, &[ReleaseRecord::album(&master)])
        .await
        .unwrap();
    save_album_lists(&records).await;

    // Both rows of master 10's album find the held one, and are one item.
    assert_eq!(counts(&listing(&db).await, crate::types::BridgePersonSectionKind::Albums), (4, 2));
}

#[tokio::test]
async fn works_list_the_held_ones_and_no_part_of_a_lacked_work() {
    let (db, records, _folder) = library().await;
    let credited = format!("mb-work-{WORK_CREDITED}");
    let uncredited = format!("mb-work-{WORK_UNCREDITED}");
    let uncredited_key = uncredited.clone();
    records
        .save_artist_list_for_test(
            ArtistList::MusicBrainzWorks,
            MUSICBRAINZ_ARTIST,
            vec![
                work(credited, "Work Credited", None),
                work(uncredited, "Work Uncredited", None),
                work("mb-lacked".to_string(), "Work Lacked", None),
                work("mb-part".to_string(), "Part of Lacked", Some("mb-lacked")),
                work("mb-held-part".to_string(), "Part of Held", Some(&uncredited_key)),
            ],
        )
        .await
        .unwrap();

    let listing = listing(&db).await;
    assert_eq!(counts(&listing, crate::types::BridgePersonSectionKind::Works), (4, 2));
    let rows =
        window(&db, PersonSectionKind::Works, ListWindow { from: None, limit: 10 }).await.names;
    assert_eq!(rows, ["Work Credited", "held Work Uncredited", "mb-held-part", "mb-lacked"]);
    for position in 0..4 {
        let key = person_listing_key_at(&db, PERSON, PersonSectionKind::Works, position)
            .await
            .unwrap()
            .expect("a key");
        let from = ListWindow { from: Some(key), limit: 10 };
        let read = window(&db, PersonSectionKind::Works, from).await;
        assert_eq!(read.before, position);
        assert_eq!(read.names, rows[position as usize..]);
    }
}

/// The window of the *Works* list and the listing each say how many of its rows
/// the person's page shows.
#[tokio::test]
async fn the_works_window_ends_where_the_listing_does_with_parts_beneath_held_works() {
    let (db, records, _folder) = library().await;
    let parts = ["0a1b2c3d-0005-4000-8000-000000000011", "0a1b2c3d-0005-4000-8000-000000000012"];
    RecordsFixture::new()
        .work(parts[0], "First Part")
        .work(parts[1], "Second Part")
        .part(WORK_CREDITED, parts[0])
        .part(WORK_CREDITED, parts[1])
        .composer(parts[0], PERSON)
        .composer(parts[1], PERSON)
        .write(&records)
        .await;
    let lacked = (1..=8).map(|at| work(format!("mb-{at}"), &format!("Work {at}"), None));
    records
        .save_artist_list_for_test(
            ArtistList::MusicBrainzWorks,
            MUSICBRAINZ_ARTIST,
            lacked.collect(),
        )
        .await
        .unwrap();

    let listing = listing(&db).await;
    let works = listing
        .sections
        .iter()
        .find(|section| section.kind == crate::types::BridgePersonSectionKind::Works)
        .expect("a Works section");
    // The held work and its two parts, then the four works that the five leave
    // room for.
    assert_eq!((works.count, works.held, works.shown), (9, 1, 7));
    let all = window(&db, PersonSectionKind::Works, ListWindow { from: None, limit: 20 }).await;
    assert_eq!((all.names.len(), all.end), (11, 7));
    let key = person_listing_key_at(&db, PERSON, PersonSectionKind::Works, 5)
        .await
        .unwrap()
        .expect("a key");
    let from = ListWindow { from: Some(key), limit: 20 };
    assert_eq!(window(&db, PersonSectionKind::Works, from).await.end, 7);
}

#[tokio::test]
async fn a_list_says_why_it_is_not_saved_whole() {
    let (db, records, _folder) = library().await;
    assert_eq!(listing(&db).await.notice, Some(BridgeListsNotice::Fetching { share: None }));

    records.queue_artist_lists_for_test(PERSON).await.unwrap();
    records
        .hold_artist_list_for_test(ArtistList::MusicBrainzWorks, MUSICBRAINZ_ARTIST, None, false)
        .await
        .unwrap();
    records
        .hold_artist_list_for_test(ArtistList::Discogs, DISCOGS_ARTIST, None, true)
        .await
        .unwrap();
    assert_eq!(listing(&db).await.notice, Some(BridgeListsNotice::Unreachable));
}

#[tokio::test]
async fn a_list_is_unreachable_while_the_device_has_no_network() {
    let folder = bae_util::test_files::TestFolder::new();
    let clock = std::sync::Arc::new(coven::FixedClock::new(std::time::UNIX_EPOCH));
    let sources = bae_store::TestSources::on(&(clock as coven::ClockRef));
    let (installation, handle) = bae_store::test_fixtures::kept_store::blank_store_in(
        bae_app_base::SCHEMA,
        folder.path(),
        &sources,
        |builder| builder,
    )
    .await;
    let db = sources.store(handle);
    let records = test_records(&db);
    RecordsFixture::new()
        .artist(PERSON, "Person Name")
        .catalog_ids(PERSON, None, Some(MUSICBRAINZ_ARTIST))
        .write(&records)
        .await;
    installation.lose_network();

    // The listing answers again once coven has heard of the loss.
    let mut followed = subscribe_person_listing(&db, PERSON, FOUR_TILES);
    tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
        loop {
            let read = followed.next_inline().await.expect("the query stays open").unwrap();
            if read.notice == Some(BridgeListsNotice::Unreachable) {
                return;
            }
        }
    })
    .await
    .expect("the lists read as unreachable");
}

#[tokio::test]
async fn a_person_with_no_catalog_record_has_no_lists() {
    let (db, _records, _folder) = library().await;
    let listing = subscribe_person_listing(&db, COMPOSER, FOUR_TILES)
        .next_inline()
        .await
        .expect("the query stays open")
        .unwrap();
    assert_eq!(listing.notice, Some(BridgeListsNotice::NoRecord));
}
