//! The album views' live queries: the grid, its selection, an album's detail
//! and library search, each taking new requests on the same live query and
//! woken by the writes that change what it shows, its own or another device's.

use super::*;
use bae_records::test_fixtures::composed_work::*;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::live_query::*;
use bae_records::test_fixtures::*;
use bae_records::DbPerson;
use bae_store::test_fixtures::query_plan::query_plan_steps;
use bae_store::test_fixtures::*;
use bae_types::credits::PersonPageLink;

/// B's search tables are local, written by B's triggers as it applies A's
/// writes: an album A writes, then renames, is found on B by each title in
/// turn.
#[test]
fn library_search_finds_rows_applied_from_another_device() {
    bae_store::test_devices::run_two_store_test(crate::TEST_SCHEMA, async |devices| {
        let writer = devices.a();
        let reader = devices.b();
        RecordsFixture::new()
            .artist(PERSON_ID, "Artist Name")
            .album(ALBUM_ID, "Écrin Album Title", None, &[PERSON_ID])
            .release(ALBUM_ID, RELEASE_ID)
            .write(&test_records(writer))
            .await;
        devices
            .settle("the remote album", async |_, db| {
                bae_records::test_fixtures::test_records(db)
                    .find_album_by_id(ALBUM_ID)
                    .await
                    .unwrap()
                    .is_some()
            })
            .await;
        let found =
            crate::LibraryViews::new(reader.clone()).search_rows("écrin", 10).await.unwrap();
        assert_eq!(
            found.albums.iter().map(|album| album.id.as_str()).collect::<Vec<_>>(),
            vec![ALBUM_ID]
        );

        test_records(writer).rename_album_for_test(ALBUM_ID, "Renamed Album Title").await.unwrap();
        devices
            .settle("the remote rename", async |_, db| {
                bae_records::test_fixtures::test_records(db)
                    .find_album_by_id(ALBUM_ID)
                    .await
                    .unwrap()
                    .unwrap()
                    .title
                    == "Renamed Album Title"
            })
            .await;
        assert!(crate::LibraryViews::new(reader.clone())
            .search_rows("écrin", 10)
            .await
            .unwrap()
            .albums
            .is_empty());
        assert_eq!(
            crate::LibraryViews::new(reader.clone())
                .search_rows("renamed album", 10)
                .await
                .unwrap()
                .albums
                .len(),
            1
        );
    });
}

const ALBUM_PERCENT: &str = "7e9948c4-f2d0-4a73-8e5c-a885eda086ff";
const ALBUM_UNDERSCORE: &str = "2dd55a3f-3208-4faf-8737-453f474074cb";
const TRACK_PERCENT: &str = "4dc8cde9-15fb-470d-802c-b7e5f1ccc63d";
const TRACK_UNDERSCORE: &str = "b2930937-dae6-4719-8150-aa61422eeeac";

#[tokio::test]
async fn search_library_matches_album_artist_names() {
    let (db, _tmp) = composed_work_db(crate::TEST_SCHEMA).await;

    let results =
        crate::LibraryViews::new(db.clone()).search_rows("Album Artist A", 10).await.unwrap();
    assert_eq!(results.albums.len(), 1);
    assert_eq!(results.albums[0].id, ALBUM_A);
}

#[tokio::test]
async fn search_library_returns_artist_hits() {
    let (db, _tmp) = composed_work_db(crate::TEST_SCHEMA).await;

    let results =
        crate::LibraryViews::new(db.clone()).search_rows("Album Artist A", 10).await.unwrap();
    assert_eq!(results.artists.len(), 1);
    assert_eq!(results.artists[0].artist.id, PERSON_ALBUM);
    assert_eq!(results.artists[0].album_count, 1);

    // Composer artists are artist rows too, but only surface as artist
    // hits when they have albums; the seeded composer has none.
    let composer =
        crate::LibraryViews::new(db.clone()).search_rows("Displayed Composer A", 10).await.unwrap();
    assert_eq!(composer.composers.len(), 1);
    assert!(composer.artists.is_empty());
}

/// Library search finds an artist, and a composer, by any other name its
/// credits print, as it finds their albums.
#[tokio::test]
async fn search_library_finds_an_artist_by_another_printed_name() {
    let (db, _tmp) = composed_work_db(crate::TEST_SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    for (artist, name) in [(PERSON_ALBUM, "Printed Alias"), (PERSON_COMPOSER, "Composer Alias")] {
        records
            .edit_person(
                artist,
                bae_records::PersonEdit {
                    added_names: vec![bae_store::EnteredName::parse(name).unwrap()],
                    ..Default::default()
                },
            )
            .await
            .unwrap();
    }

    let artist =
        crate::LibraryViews::new(db.clone()).search_rows("printed alias", 10).await.unwrap();
    assert_eq!(
        artist.artists.iter().map(|found| found.artist.id.as_str()).collect::<Vec<_>>(),
        [PERSON_ALBUM]
    );
    let composer =
        crate::LibraryViews::new(db.clone()).search_rows("composer alias", 10).await.unwrap();
    assert_eq!(
        composer.composers.iter().map(|found| found.artist.id.as_str()).collect::<Vec<_>>(),
        [PERSON_COMPOSER]
    );
}

#[tokio::test]
async fn search_library_matches_composer_and_work_sort_names() {
    let (db, _tmp) = composed_work_db(crate::TEST_SCHEMA).await;

    let composer_results =
        crate::LibraryViews::new(db.clone()).search_rows("Hidden Composer", 10).await.unwrap();
    assert_eq!(composer_results.composers.len(), 1);
    assert_eq!(composer_results.composers[0].artist.id, PERSON_COMPOSER);

    write_cover(&test_records(&db), RELEASE_A, "cover bytes").await;
    let work_results =
        crate::LibraryViews::new(db.clone()).search_rows("Displayed Work", 10).await.unwrap();
    assert_eq!(work_results.works.len(), 1);
    assert_eq!(work_results.works[0].work.id, WORK_CHILD_A);
    assert_eq!(
        work_results.works[0].representative_cover.as_ref().map(|cover| cover.id.as_str()),
        Some(RELEASE_A)
    );
}

#[tokio::test]
async fn search_library_treats_like_metacharacters_as_literals() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let mut library = RecordsFixture::new().artist(PERSON_PRIMARY, "Artist Name Primary");
    for (album, title, release, track, track_title) in [
        (
            ALBUM_PERCENT,
            "50% Album Title",
            "94d062dd-9dc8-4e59-8c13-e5731b702157",
            TRACK_PERCENT,
            "50% Track Title",
        ),
        (
            "531c76e6-3ed8-45cd-8ee8-63366ef42031",
            "500 Album Title",
            "7a4de476-4ce8-4e2f-805a-d4c23dffaf8e",
            "37610729-bd6c-4511-81a9-8848a832ac73",
            "500 Track Title",
        ),
        (
            ALBUM_UNDERSCORE,
            "A_B Album Title",
            "07d51116-f6e3-4b4c-8ae2-601d5a972bf9",
            TRACK_UNDERSCORE,
            "A_B Track Title",
        ),
        (
            "e00e6a4d-b8c9-4dce-8b2a-9a4c69553abc",
            "ACB Album Title",
            "3dc45e4f-fe7f-47aa-84fc-4d6027c57276",
            "1f084b57-7c9c-457f-80fb-c61688c31175",
            "ACB Track Title",
        ),
    ] {
        library = library
            .album(album, title, Some(2026), &[PERSON_PRIMARY])
            .release(album, release)
            .tracks(release, &[(track, track_title)]);
    }
    library.write(&test_records(&db)).await;

    let percent_results =
        crate::LibraryViews::new(db.clone()).search_rows("50%", 10).await.unwrap();
    assert_eq!(percent_results.albums.len(), 1);
    assert_eq!(percent_results.albums[0].id, ALBUM_PERCENT);
    assert_eq!(percent_results.tracks.len(), 1);
    assert_eq!(percent_results.tracks[0].track_id, TRACK_PERCENT);

    let underscore_results =
        crate::LibraryViews::new(db.clone()).search_rows("A_B", 10).await.unwrap();
    assert_eq!(underscore_results.albums.len(), 1);
    assert_eq!(underscore_results.albums[0].id, ALBUM_UNDERSCORE);
    assert_eq!(underscore_results.tracks.len(), 1);
    assert_eq!(underscore_results.tracks[0].track_id, TRACK_UNDERSCORE);
}

const NEEDLE_PERSON: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a1111";
const ALBUM_FOO: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a2001";
const RELEASE_FOO: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a2002";
const TRACK_FOO_FIRST: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a2003";
const TRACK_FOO_SECOND: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a2004";
const ALBUM_NEEDLE_FIRST: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a3001";
const RELEASE_NEEDLE_FIRST: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a3002";
const TRACK_NEEDLE_FIRST: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a3003";
const ALBUM_NEEDLE_LAST: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a4001";
const RELEASE_NEEDLE_LAST: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a4002";
const TRACK_NEEDLE_SONG: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a4003";

/// `search_top_playable` returns the track that a spoken "play" of a search
/// plays: the first track found, else the first track of the first album
/// found, and nothing when the search finds neither, as the library's SQL
/// orders them.
#[tokio::test]
async fn a_search_names_the_track_a_spoken_play_plays() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    RecordsFixture::new()
        .artist(NEEDLE_PERSON, "Needle Artist Name")
        .album(ALBUM_FOO, "Foo Album Title", Some(2026), &[NEEDLE_PERSON])
        .release(ALBUM_FOO, RELEASE_FOO)
        .tracks(
            RELEASE_FOO,
            &[(TRACK_FOO_FIRST, "Opening Title"), (TRACK_FOO_SECOND, "Second Title")],
        )
        .album(ALBUM_NEEDLE_FIRST, "Needle Aardvark Album", Some(2026), &[NEEDLE_PERSON])
        .release(ALBUM_NEEDLE_FIRST, RELEASE_NEEDLE_FIRST)
        .tracks(RELEASE_NEEDLE_FIRST, &[(TRACK_NEEDLE_FIRST, "Zzz Title")])
        .album(ALBUM_NEEDLE_LAST, "Zed Needle Album", Some(2026), &[NEEDLE_PERSON])
        .release(ALBUM_NEEDLE_LAST, RELEASE_NEEDLE_LAST)
        .tracks(RELEASE_NEEDLE_LAST, &[(TRACK_NEEDLE_SONG, "Needle Song")])
        .write(&test_records(&db))
        .await;
    let top = |query: &'static str| {
        let views = crate::LibraryViews::new(db.clone());
        async move {
            let query = crate::LibrarySearchQuery::parse(query).unwrap();
            let top = views.search_top_playable(&query).await.unwrap();
            top.map(|top| (top.release_id, top.track_id))
        }
    };

    assert_eq!(
        top("Second Title").await,
        Some((RELEASE_FOO.to_string(), TRACK_FOO_SECOND.to_string())),
        "a track found is the track to play"
    );
    assert_eq!(
        top("Foo Album").await,
        Some((RELEASE_FOO.to_string(), TRACK_FOO_FIRST.to_string())),
        "an album found plays its main release's first track"
    );
    assert_eq!(
        top("Needle").await,
        Some((RELEASE_NEEDLE_LAST.to_string(), TRACK_NEEDLE_SONG.to_string())),
        "a track found outranks the albums found, whatever their order"
    );
    assert_eq!(top("Nothing Matches This").await, None);
}

/// A search says whether it found anything of any kind, so no app screen
/// tests the album, track, artist, composer and work lists to show that
/// nothing matched: a track title, an album title and an artist's name each
/// count, and a query that matches none does not. A search also counts the
/// rows in each section.
#[tokio::test]
async fn a_search_says_whether_it_found_anything() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    RecordsFixture::new()
        .artist(NEEDLE_PERSON, "Needle Artist Name")
        .album(ALBUM_FOO, "Foo Album Title", Some(2026), &[NEEDLE_PERSON])
        .release(ALBUM_FOO, RELEASE_FOO)
        .tracks(RELEASE_FOO, &[(TRACK_FOO_FIRST, "Opening Title")])
        .write(&test_records(&db))
        .await;
    let found = |query: &'static str| {
        let views = crate::LibraryViews::new(db.clone());
        async move { views.search_rows(query, 10).await.unwrap().found }
    };

    assert!(found("Opening Title").await, "a track found");
    assert!(found("Foo Album").await, "an album found");
    assert!(found("Needle Artist").await, "an artist found");
    assert!(!found("Nothing Matches This").await);

    let views = crate::LibraryViews::new(db.clone());
    let counts = views.search_rows("Title", 10).await.unwrap().section_counts;
    assert_eq!(
        counts,
        crate::SearchSectionCounts { albums: 1, artists: 0, tracks: 1, composers: 0, works: 0 },
        "each section counts the rows it lists"
    );
    let capped = views.search_rows("Title", 0).await.unwrap().section_counts;
    assert_eq!(capped.albums, 0, "a section counts no more rows than it lists");
}

const EMPTY_ALBUM: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a5001";
const EMPTY_RELEASE: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a5002";
const PLAYABLE_ALBUM: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a5011";
const PLAYABLE_RELEASE: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a5012";
const PLAYABLE_TRACK: &str = "f3a0e3a4-8c3d-4e6b-9f0b-4a6f3f6a5013";

/// An album found whose main release has no track plays nothing, so the spoken
/// "play" takes the next album found that has one.
#[tokio::test]
async fn a_search_skips_a_found_album_with_no_track_to_play() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    RecordsFixture::new()
        .artist(NEEDLE_PERSON, "Needle Artist Name")
        .album(EMPTY_ALBUM, "Alpha Probe", Some(2026), &[NEEDLE_PERSON])
        .release(EMPTY_ALBUM, EMPTY_RELEASE)
        .album(PLAYABLE_ALBUM, "Beta Probe", Some(2026), &[NEEDLE_PERSON])
        .release(PLAYABLE_ALBUM, PLAYABLE_RELEASE)
        .tracks(PLAYABLE_RELEASE, &[(PLAYABLE_TRACK, "Only Title")])
        .write(&test_records(&db))
        .await;

    let query = crate::LibrarySearchQuery::parse("Probe").unwrap();
    let top = crate::LibraryViews::new(db.clone())
        .search_top_playable(&query)
        .await
        .unwrap()
        .map(|top| (top.release_id, top.track_id));

    assert_eq!(top, Some((PLAYABLE_RELEASE.to_string(), PLAYABLE_TRACK.to_string())));
}

const SEARCHED_ARTIST: &str = "0373bb67-3abb-48e7-8a5b-6d29ef24308e";
const SEARCHED_MUSICBRAINZ_ARTIST: &str = "mb-artist-asel";
const SEARCHED_ALBUM: &str = "e307f0f5-e518-4d5e-bea8-83e439780ca0";
const SEARCHED_TRACK: &str = "b2140894-e938-4143-9c9a-5e054c2d7dde";
const SEARCHED_WORK: &str = "cef1d7ca-5e1b-4144-9e95-3ece6a68725e";
const SEARCHED_RELEASE: &str = "45397b28-ee0e-4e87-921e-4fd7f9f07478";

/// One album by `artist`, on one release of one track performing one work
/// the artist wrote; every title and name starts with a letter outside ASCII.
fn searched_library(artist: &str) -> RecordsFixture {
    RecordsFixture::new()
        .album(SEARCHED_ALBUM, "Écrin Album Title", Some(2026), &[artist])
        .release(SEARCHED_ALBUM, SEARCHED_RELEASE)
        .tracks(SEARCHED_RELEASE, &[(SEARCHED_TRACK, "Übel Track Title")])
        .work(SEARCHED_WORK, "Œvra Work Title")
        .composer(SEARCHED_WORK, artist)
        .performs(SEARCHED_TRACK, SEARCHED_WORK)
}

/// [`searched_library`] by the artist `SEARCHED_ARTIST`, named "Åsel Artist
/// Name", on `db`.
async fn write_searched_library(db: &Store) {
    RecordsFixture::new()
        .artist(SEARCHED_ARTIST, "Åsel Artist Name")
        .write(&test_records(db))
        .await;
    searched_library(SEARCHED_ARTIST).write(&test_records(db)).await;
}

/// What a search for `query` finds: the ids of its albums, tracks, artists,
/// composers and works.
async fn found(db: &Store, query: &str) -> [Vec<String>; 5] {
    let results = crate::LibraryViews::new(db.clone()).search_rows(query, 10).await.unwrap();
    [
        results.albums.into_iter().map(|album| album.id).collect(),
        results.tracks.into_iter().map(|track| track.track_id).collect(),
        results.artists.into_iter().map(|artist| artist.artist.id).collect(),
        results.composers.into_iter().map(|composer| composer.artist.id).collect(),
        results.works.into_iter().map(|work| work.work.id).collect(),
    ]
}

#[tokio::test]
async fn search_library_ignores_case_outside_ascii() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    write_searched_library(&db).await;

    let ids = |id: &str| vec![id.to_string()];
    assert_eq!(found(&db, "écrin").await[0], ids(SEARCHED_ALBUM));
    assert_eq!(found(&db, "ÉCRIN").await[0], ids(SEARCHED_ALBUM));
    assert_eq!(found(&db, "übel").await[1], ids(SEARCHED_TRACK));
    let artist = found(&db, "åsel").await;
    assert_eq!(artist[0], ids(SEARCHED_ALBUM), "the album by its artist's name");
    assert_eq!(artist[2], ids(SEARCHED_ARTIST));
    assert_eq!(artist[3], ids(SEARCHED_ARTIST));
    assert_eq!(found(&db, "œvra").await[4], ids(SEARCHED_WORK));
    // Folding is case only: an unaccented query doesn't find accented text.
    assert!(found(&db, "ecrin").await[0].is_empty());
}

#[tokio::test]
async fn search_library_reads_wildcards_as_themselves() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    write_searched_library(&db).await;
    test_records(&db).rename_album_for_test(SEARCHED_ALBUM, "Écrin*[x]?Album").await.unwrap();

    assert_eq!(found(&db, "n*[x]?a").await[0], vec![SEARCHED_ALBUM.to_string()]);
    assert!(found(&db, "nx").await[0].is_empty());
    assert!(found(&db, "n?[").await[0].is_empty());
    assert!(found(&db, "*album").await[0].is_empty());
}

/// A credit printing another of the artist's names finds the album by it.
#[tokio::test]
async fn search_library_follows_the_names_credits_print() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    write_searched_library(&db).await;

    test_records(&db)
        .save_release_metadata_for_test(SEARCHED_RELEASE, |rows| {
            rows.album_people[0].credit = Some(bae_records::credits::OtherName::of("Printed Näme"));
        })
        .await
        .unwrap();
    assert_eq!(found(&db, "printed näme").await[0], vec![SEARCHED_ALBUM.to_string()]);

    // Deleting the album's one release takes its track, the album and the work
    // no track performs, and search finds none of them.
    delete_release(&test_records(&db), SEARCHED_RELEASE).await;
    let after = found(&db, "title").await;
    assert!(after[0].is_empty() && after[1].is_empty());
    assert!(after[4].is_empty());
}

/// Two devices apart each name one MusicBrainz artist, so one artist row,
/// differently; once both apply both writes the later name holds, and search
/// on the device whose name lost finds the album by the other.
#[test]
fn search_library_follows_an_artist_named_otherwise_on_another_device() {
    bae_store::test_devices::run_two_store_test(crate::TEST_SCHEMA, async |devices| {
        let artist = bae_records::identity::person_id(Some(SEARCHED_MUSICBRAINZ_ARTIST), None)
            .expect("a catalog artist's id");
        let named = |name: &str| DbPerson {
            musicbrainz_artist_id: Some(SEARCHED_MUSICBRAINZ_ARTIST.to_string()),
            ..credit(name)
        };
        devices.pause().await;
        let first = test_records(devices.a());
        assert_eq!(
            first.find_or_create_people(&[named("Åsel Artist Name")]).await.unwrap(),
            [artist.as_str()]
        );
        searched_library(&artist).write(&first).await;
        assert_eq!(found(devices.a(), "åsel").await[0], vec![SEARCHED_ALBUM.to_string()]);
        let second = test_records(devices.b());
        assert_eq!(
            second.find_or_create_people(&[named("Renamed Artist Name")]).await.unwrap(),
            [artist.as_str()]
        );
        devices.resume().await;

        devices
            .settle("the later name", async |_, db| {
                test_records(db).find_person_by_id(&artist).await.unwrap().map(|found| found.name)
                    == Some("Renamed Artist Name".to_string())
            })
            .await;
        assert!(found(devices.a(), "åsel").await[0].is_empty());
        assert_eq!(found(devices.a(), "renamed artist").await[0], vec![SEARCHED_ALBUM.to_string()]);
    });
}

/// A release's detail reports no catalog records until the test writes one,
/// and reports the record after.
#[tokio::test]
async fn a_release_says_whether_a_catalog_describes_it() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let records = test_records(&db);
    RecordsFixture::new()
        .artist(PERSON_ALBUM, "Album Artist A")
        .album(ALBUM_A, "Album Title A", None, &[PERSON_ALBUM])
        .release(ALBUM_A, RELEASE_A)
        .tracks(RELEASE_A, &[(TRACK_A, "Track A")])
        .write(&records)
        .await;
    let views = crate::LibraryViews::new(db.clone());

    let before = views.find_release_detail(RELEASE_A).await.unwrap().unwrap();
    records
        .insert_release_records(
            RELEASE_A,
            &[bae_catalogs::records::ReleaseRecord::album(
                &bae_catalogs::records::MetadataRef::new(
                    bae_catalogs::catalog::Catalog::MusicBrainz,
                    "group-a",
                )
                .unwrap(),
            )],
        )
        .await
        .unwrap();
    let after = views.find_release_detail(RELEASE_A).await.unwrap().unwrap();

    assert_eq!(before.records.len(), 0);
    assert_eq!(after.records.len(), 1);
}

/// An album no one rated shows no stars of this person's, no one who rated
/// it, and no stars on its tracks.
#[tokio::test]
async fn an_album_no_one_rated_shows_no_ratings() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    RecordsFixture::new()
        .artist(PERSON_ALBUM, "Album Artist A")
        .album(ALBUM_A, "Album Title A", None, &[PERSON_ALBUM])
        .release(ALBUM_A, RELEASE_A)
        .tracks(RELEASE_A, &[(TRACK_A, "Track A")])
        .write(&test_records(&db))
        .await;

    let views = crate::LibraryViews::new(db.clone());
    let head = views.find_album_head(ALBUM_A).await.unwrap().unwrap();
    let list = views
        .find_album_track_list(&crate::album_detail::AlbumDetailRequest::album(ALBUM_A.to_string()))
        .await
        .unwrap()
        .unwrap();

    assert_eq!(head.rating, crate::album_detail::AlbumRating::Stars { mine: None, raters: None });
    assert_eq!(
        list.track_groups[0].tracks[0].rating,
        crate::album_detail::TrackRating::Stars(None)
    );

    use bae_members::profiles::{RatedItems, RatingSystem};
    bae_members::Profiles::new(db.clone(), coven::FileBudget::for_test())
        .set_rating_system(RatedItems::Albums, RatingSystem::Heart)
        .await
        .unwrap();
    let head = crate::LibraryViews::new(db).find_album_head(ALBUM_A).await.unwrap().unwrap();
    assert_eq!(
        head.rating,
        crate::album_detail::AlbumRating::Heart { hearted: false, hearters: None }
    );
}

/// The album's artist line names the id of each artist it credits, which the
/// apps link to the artist's page.
#[tokio::test]
async fn the_album_detail_artist_line_names_each_artist_it_credits() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    RecordsFixture::new()
        .artist(PERSON_ALBUM, "Album Artist A")
        .album(ALBUM_A, "Album Title A", None, &[PERSON_ALBUM])
        .release(ALBUM_A, RELEASE_A)
        .tracks(RELEASE_A, &[(TRACK_A, "Track A")])
        .write(&test_records(&db))
        .await;

    let head = crate::LibraryViews::new(db).find_album_head(ALBUM_A).await.unwrap().unwrap();

    let linked: Vec<(&str, Option<PersonPageLink>)> = head
        .album
        .artist_line
        .names
        .iter()
        .map(|credited| (credited.name.as_str(), credited.link.clone()))
        .collect();
    let album_artist = PersonPageLink::Artist { id: PERSON_ALBUM.to_string() };
    assert_eq!(linked, [("Album Artist A", Some(album_artist))]);
}

/// Searching with a limit keeps the first results in title order, tracks and
/// works included: the same ones the unlimited search lists first.
#[tokio::test]
async fn a_limited_search_keeps_the_first_titles() {
    let (db, _tmp) = crate::tests::library().await;
    let views = crate::LibraryViews::new(db.clone());
    let all = views.search_rows("1", 300).await.unwrap();
    let few = views.search_rows("1", 5).await.unwrap();
    let tracks = |found: &DbLibrarySearchResults| {
        found.tracks.iter().map(|track| track.track_id.clone()).take(5).collect::<Vec<_>>()
    };
    let works = |found: &DbLibrarySearchResults| {
        found.works.iter().map(|work| work.work.id.clone()).take(5).collect::<Vec<_>>()
    };
    assert_eq!(few.tracks.len(), 5);
    assert_eq!(tracks(&few), tracks(&all));
    assert_eq!(works(&few), works(&all));
}

/// A search picks its first albums, tracks and works in title order from
/// their stored title keys: it walks each kind's title index and sorts nothing
/// before its limit, so it reads what its hits show for those rows alone.
#[tokio::test]
async fn a_search_reads_its_albums_tracks_and_works_from_the_title_indexes() {
    let (db, _tmp) = crate::tests::library().await;
    let plan = query_plan_steps(
        &db,
        crate::library_search::LibrarySearchParams {
            pattern: Some(search_pattern("1")),
            places: "[1,2]".into(),
            limit: 2,
        },
    )
    .await;
    for index in
        ["idx_album_listing_title", "idx_track_search_entry_title", "idx_work_search_entry_title"]
    {
        let walk = plan
            .iter()
            .position(|step| step.detail.ends_with(&format!("USING COVERING INDEX {index}")))
            .unwrap_or_else(|| panic!("no walk of {index}: {plan:?}"));
        let picking: Vec<_> =
            plan[walk..].iter().take_while(|step| step.detail != "SCAN picked").collect();
        assert!(
            !picking.iter().any(|step| step.detail.ends_with("FOR ORDER BY")),
            "{index}: {plan:?}"
        );
    }
}

/// A spoken "play" reads the tracks and the albums a search finds in order
/// from their stored title keys: it walks each title index, and sorts only the
/// tracks of one release and the two hits it picks between.
#[tokio::test]
async fn a_spoken_play_reads_tracks_and_albums_from_the_stored_title_keys() {
    let (db, _tmp) = temp_db(crate::TEST_SCHEMA).await;
    let plan = query_plan_steps(
        &db,
        crate::library_search::TopPlayableParams { pattern: Some("Probe*".into()) },
    )
    .await;
    for index in ["idx_track_search_entry_title", "idx_album_listing_title"] {
        assert!(
            plan.iter().any(|step| step.detail.ends_with(&format!("USING COVERING INDEX {index}"))),
            "no walk of {index}: {plan:?}"
        );
    }
    assert!(
        !plan.iter().any(|step| !step.own() && step.detail == "USE TEMP B-TREE FOR ORDER BY"),
        "{plan:?}"
    );
}
