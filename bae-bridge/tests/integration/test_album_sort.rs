use bae_bridge::reads::album_grid::{subscribe_album_page, subscribe_album_place};
use bae_bridge::{BridgeSortCriterion, BridgeSortField};
use bae_bridge_shared::BridgeAlbum;
use bae_bridge_shared::BridgeSortDirection;
use bae_records::{DbAlbum, DbAlbumPerson, DbPerson, DbRelease};
use time::{Duration, UtcDateTime};

/// The albums of the flat grid under `sort`, in the grid's order.
async fn get_albums(db: &bae_store::Store, sort: &[BridgeSortCriterion]) -> Vec<BridgeAlbum> {
    subscribe_album_page(db, sort, bae_store::ListPage { offset: 0, limit: 100 })
        .next_inline()
        .await
        .expect("the page's read stays open")
        .unwrap()
        .into_iter()
        .map(|row| row.album)
        .collect()
}

/// Where the flat grid under `sort` places the album `album_id`'s card, as
/// the grid's live read of it first answers.
async fn position_of(
    db: &bae_store::Store,
    sort: &[BridgeSortCriterion],
    album_id: &str,
) -> Option<u64> {
    subscribe_album_place(db, sort, album_id, false, None)
        .next_inline()
        .await
        .expect("the place's read stays open")
        .unwrap()
        .map(|place| place.position)
}

/// A test album and its one credit, inserted together.
struct ListedAlbum {
    album: DbAlbum,
    credit: DbAlbumPerson,
}

fn make_album(
    title: &str,
    person_id: &str,
    year: Option<i32>,
    created_offset_hours: i64,
) -> ListedAlbum {
    let now = UtcDateTime::now();
    let album = DbAlbum {
        id: coven::IdSource::new_id(&coven::UuidIds).to_string(),
        title: title.to_string(),
        year,
        is_compilation: false,
        created_at: now + Duration::hours(created_offset_hours),
    };
    let credit = DbAlbumPerson::new_test(&album.id, person_id);
    ListedAlbum { album, credit }
}

/// Insert `listed` with one release: listings show only albums that hold one.
async fn insert_listed_album(records: &bae_records::Records, listed: &ListedAlbum) {
    records.insert_album(&listed.album).await.unwrap();
    records.insert_album_person(&listed.credit).await.unwrap();
    records
        .insert_release(&DbRelease::new_test(
            &listed.album.id,
            &coven::IdSource::new_id(&coven::UuidIds).to_string(),
        ))
        .await
        .unwrap();
}

async fn insert_default_person(records: &bae_records::Records) -> String {
    let artist = DbPerson {
        id: bae_util::test_ids::test_uuid("default-test-artist"),
        name: "Default Artist".to_string(),
        sort_name: None,
        discogs_artist_id: None,
        musicbrainz_artist_id: None,
        created_at: UtcDateTime::now(),
    };
    records.insert_person(&artist).await.unwrap();
    artist.id
}

fn make_person(name: &str, sort_name: Option<&str>) -> DbPerson {
    let now = UtcDateTime::now();
    DbPerson {
        id: coven::IdSource::new_id(&coven::UuidIds).to_string(),
        name: name.to_string(),
        sort_name: sort_name.map(|s| s.to_string()),
        discogs_artist_id: None,
        musicbrainz_artist_id: None,
        created_at: now,
    }
}

#[tokio::test]
async fn test_default_sort_is_date_added_desc() {
    let (db, _dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let aid = insert_default_person(&records).await;

    let old = make_album("Old Album", &aid, Some(2020), -2);
    let new = make_album("New Album", &aid, Some(2024), 0);
    insert_listed_album(&records, &old).await;
    insert_listed_album(&records, &new).await;

    // Empty criteria = default = created_at DESC (newest first)
    let albums = get_albums(&db, &[]).await;
    assert_eq!(albums.len(), 2);
    assert_eq!(albums[0].title, "New Album");
    assert_eq!(albums[1].title, "Old Album");
}

#[tokio::test]
async fn test_sort_by_title_ascending() {
    let (db, _dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let aid = insert_default_person(&records).await;

    let c = make_album("Charlie", &aid, Some(2020), 0);
    let a = make_album("Alpha", &aid, Some(2021), 1);
    let b = make_album("Bravo", &aid, Some(2022), 2);
    insert_listed_album(&records, &c).await;
    insert_listed_album(&records, &a).await;
    insert_listed_album(&records, &b).await;

    let albums = get_albums(
        &db,
        &[BridgeSortCriterion {
            field: BridgeSortField::Title,
            direction: BridgeSortDirection::Ascending,
        }],
    )
    .await;

    assert_eq!(albums[0].title, "Alpha");
    assert_eq!(albums[1].title, "Bravo");
    assert_eq!(albums[2].title, "Charlie");
}

#[tokio::test]
async fn test_sort_by_title_descending() {
    let (db, _dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let aid = insert_default_person(&records).await;

    let a = make_album("Alpha", &aid, Some(2020), 0);
    let b = make_album("Bravo", &aid, Some(2021), 1);
    insert_listed_album(&records, &a).await;
    insert_listed_album(&records, &b).await;

    let albums = get_albums(
        &db,
        &[BridgeSortCriterion {
            field: BridgeSortField::Title,
            direction: BridgeSortDirection::Descending,
        }],
    )
    .await;

    assert_eq!(albums[0].title, "Bravo");
    assert_eq!(albums[1].title, "Alpha");
}

#[tokio::test]
async fn test_sort_by_title_is_case_insensitive() {
    let (db, _dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let aid = insert_default_person(&records).await;

    let lower = make_album("alpha", &aid, Some(2020), 0);
    let upper = make_album("Bravo", &aid, Some(2021), 1);
    insert_listed_album(&records, &lower).await;
    insert_listed_album(&records, &upper).await;

    let albums = get_albums(
        &db,
        &[BridgeSortCriterion {
            field: BridgeSortField::Title,
            direction: BridgeSortDirection::Ascending,
        }],
    )
    .await;

    assert_eq!(albums[0].title, "alpha");
    assert_eq!(albums[1].title, "Bravo");
}

#[tokio::test]
async fn test_sort_by_year_ascending_nulls_last() {
    let (db, _dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let aid = insert_default_person(&records).await;

    let no_year = make_album("No Year", &aid, None, 0);
    let y2020 = make_album("Year 2020", &aid, Some(2020), 1);
    let y2010 = make_album("Year 2010", &aid, Some(2010), 2);
    insert_listed_album(&records, &no_year).await;
    insert_listed_album(&records, &y2020).await;
    insert_listed_album(&records, &y2010).await;

    let albums = get_albums(
        &db,
        &[BridgeSortCriterion {
            field: BridgeSortField::Year,
            direction: BridgeSortDirection::Ascending,
        }],
    )
    .await;

    assert_eq!(albums[0].title, "Year 2010");
    assert_eq!(albums[1].title, "Year 2020");
    assert_eq!(albums[2].title, "No Year"); // NULL last for ascending
}

#[tokio::test]
async fn test_sort_by_year_descending_nulls_first() {
    let (db, _dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let aid = insert_default_person(&records).await;

    let no_year = make_album("No Year", &aid, None, 0);
    let y2020 = make_album("Year 2020", &aid, Some(2020), 1);
    let y2010 = make_album("Year 2010", &aid, Some(2010), 2);
    insert_listed_album(&records, &no_year).await;
    insert_listed_album(&records, &y2020).await;
    insert_listed_album(&records, &y2010).await;

    let albums = get_albums(
        &db,
        &[BridgeSortCriterion {
            field: BridgeSortField::Year,
            direction: BridgeSortDirection::Descending,
        }],
    )
    .await;

    assert_eq!(albums[0].title, "No Year"); // NULL first for descending
    assert_eq!(albums[1].title, "Year 2020");
    assert_eq!(albums[2].title, "Year 2010");
}

#[tokio::test]
async fn test_sort_by_date_added_ascending() {
    let (db, _dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let aid = insert_default_person(&records).await;

    let oldest = make_album("Oldest", &aid, Some(2024), -3);
    let newest = make_album("Newest", &aid, Some(2024), 0);
    let middle = make_album("Middle", &aid, Some(2024), -1);
    insert_listed_album(&records, &oldest).await;
    insert_listed_album(&records, &newest).await;
    insert_listed_album(&records, &middle).await;

    let albums = get_albums(
        &db,
        &[BridgeSortCriterion {
            field: BridgeSortField::DateAdded,
            direction: BridgeSortDirection::Ascending,
        }],
    )
    .await;

    assert_eq!(albums[0].title, "Oldest");
    assert_eq!(albums[1].title, "Middle");
    assert_eq!(albums[2].title, "Newest");
}

#[tokio::test]
async fn test_sort_by_artist_ascending() {
    let (db, _dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);

    let person_z = make_person("Zebra", None);
    let person_a = make_person("Alpha", None);
    records.insert_person(&person_z).await.unwrap();
    records.insert_person(&person_a).await.unwrap();

    let album_z = make_album("Some Album", &person_z.id, Some(2020), 0);
    let album_a = make_album("Another Album", &person_a.id, Some(2021), 1);
    insert_listed_album(&records, &album_z).await;
    insert_listed_album(&records, &album_a).await;

    let albums = get_albums(
        &db,
        &[BridgeSortCriterion {
            field: BridgeSortField::Artist,
            direction: BridgeSortDirection::Ascending,
        }],
    )
    .await;

    assert_eq!(albums[0].title, "Another Album"); // artist Alpha
    assert_eq!(albums[1].title, "Some Album"); // artist Zebra
}

#[tokio::test]
async fn test_sort_by_artist_uses_sort_name() {
    let (db, _dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);

    let person_the = make_person("The Zebras", Some("Zebras, The"));
    let person_a = make_person("Alpha", None);
    records.insert_person(&person_the).await.unwrap();
    records.insert_person(&person_a).await.unwrap();

    let album_the = make_album("Album By The Zebras", &person_the.id, Some(2020), 0);
    let album_a = make_album("Album By Alpha", &person_a.id, Some(2021), 1);
    insert_listed_album(&records, &album_the).await;
    insert_listed_album(&records, &album_a).await;

    let albums = get_albums(
        &db,
        &[BridgeSortCriterion {
            field: BridgeSortField::Artist,
            direction: BridgeSortDirection::Ascending,
        }],
    )
    .await;

    // Alpha sorts before "Zebras, The" (sort_name)
    assert_eq!(albums[0].title, "Album By Alpha");
    assert_eq!(albums[1].title, "Album By The Zebras");
}

#[tokio::test]
async fn test_multi_criteria_artist_then_year() {
    let (db, _dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);

    let artist = make_person("Same Artist", None);
    records.insert_person(&artist).await.unwrap();

    let album_2020 = make_album("Album 2020", &artist.id, Some(2020), 0);
    let album_2024 = make_album("Album 2024", &artist.id, Some(2024), 1);
    let album_2022 = make_album("Album 2022", &artist.id, Some(2022), 2);

    for album in [&album_2020, &album_2024, &album_2022] {
        insert_listed_album(&records, album).await;
    }

    // Sort by artist ASC, then year DESC
    let albums = get_albums(
        &db,
        &[
            BridgeSortCriterion {
                field: BridgeSortField::Artist,
                direction: BridgeSortDirection::Ascending,
            },
            BridgeSortCriterion {
                field: BridgeSortField::Year,
                direction: BridgeSortDirection::Descending,
            },
        ],
    )
    .await;

    // All same artist, so secondary sort by year descending
    assert_eq!(albums[0].title, "Album 2024");
    assert_eq!(albums[1].title, "Album 2022");
    assert_eq!(albums[2].title, "Album 2020");
}

#[tokio::test]
async fn test_album_index_matches_page_position() {
    let (db, _dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let aid = insert_default_person(&records).await;

    // A handful of albums with distinct titles so a title sort is total.
    let titles = ["Delta", "alpha", "Charlie", "Bravo", "echo"];
    for (i, title) in titles.iter().enumerate() {
        insert_listed_album(&records, &make_album(title, &aid, Some(2000), i as i64)).await;
    }

    let sort = [BridgeSortCriterion {
        field: BridgeSortField::Title,
        direction: BridgeSortDirection::Ascending,
    }];

    // The paged list is the ground truth; the index query must agree with it.
    let page = get_albums(&db, &sort).await;
    assert_eq!(page.len(), titles.len());

    for (position, summary) in page.iter().enumerate() {
        let index = position_of(&db, &sort, &summary.id).await;
        assert_eq!(index, Some(position as u64), "album {}", summary.title);
    }

    // An id that isn't in the library has no position.
    let missing = position_of(&db, &sort, "no-such-album").await;
    assert_eq!(missing, None);
}

#[tokio::test]
async fn test_album_index_matches_page_position_default_sort() {
    let (db, _dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let aid = insert_default_person(&records).await;

    for i in 0..4 {
        insert_listed_album(&records, &make_album(&format!("Album {i}"), &aid, Some(2000), i))
            .await;
    }

    // Empty sort exercises the default `created_at DESC` order, which needs no
    // artist join — same path the page takes for the default sort.
    let page = get_albums(&db, &[]).await;
    for (position, summary) in page.iter().enumerate() {
        let index = position_of(&db, &[], &summary.id).await;
        assert_eq!(index, Some(position as u64));
    }
}

#[tokio::test]
async fn test_album_index_matches_page_position_on_ties() {
    let (db, _dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let aid = insert_default_person(&records).await;

    // Many albums sharing one title and one created_at offset: the sort value
    // ties on every row, so only the `a.id` tiebreaker gives a total order.
    // The window-function index query and the LIMIT/OFFSET page query must
    // still agree row-for-row.
    for _ in 0..8 {
        insert_listed_album(&records, &make_album("Same Title", &aid, Some(2000), 0)).await;
    }

    let sort = [BridgeSortCriterion {
        field: BridgeSortField::Title,
        direction: BridgeSortDirection::Ascending,
    }];
    let page = get_albums(&db, &sort).await;
    assert_eq!(page.len(), 8);
    for (position, summary) in page.iter().enumerate() {
        let index = position_of(&db, &sort, &summary.id).await;
        assert_eq!(index, Some(position as u64), "album {}", summary.id);
    }
}

#[tokio::test]
async fn test_multi_criteria_year_asc_then_title_asc() {
    let (db, _dir) = bae_store::test_fixtures::temp_db(bae_app_base::SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let aid = insert_default_person(&records).await;

    let a = make_album("Bravo", &aid, Some(2020), 0);
    let b = make_album("Alpha", &aid, Some(2020), 1);
    let c = make_album("Charlie", &aid, Some(2019), 2);
    insert_listed_album(&records, &a).await;
    insert_listed_album(&records, &b).await;
    insert_listed_album(&records, &c).await;

    let albums = get_albums(
        &db,
        &[
            BridgeSortCriterion {
                field: BridgeSortField::Year,
                direction: BridgeSortDirection::Ascending,
            },
            BridgeSortCriterion {
                field: BridgeSortField::Title,
                direction: BridgeSortDirection::Ascending,
            },
        ],
    )
    .await;

    assert_eq!(albums[0].title, "Charlie"); // 2019
    assert_eq!(albums[1].title, "Alpha"); // 2020, "Alpha" < "Bravo"
    assert_eq!(albums[2].title, "Bravo"); // 2020
}
