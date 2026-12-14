//! What a library search finds and the track a spoken "play" of it plays,
//! each woken by the writes that change it, its own or another device's.

use super::*;
use bae_records::test_fixtures::aggregate_ordering::aggregate_db;
use bae_records::test_fixtures::composed_work::*;
use bae_records::test_fixtures::credited_albums::ALBUM_AB;
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::live_query::*;
use bae_records::test_fixtures::*;
use bae_records::DbPerson;
use bae_store::test_fixtures::query_plan::query_plan_steps;
use bae_store::test_fixtures::*;
use bae_types::credit_role::{CreditRole, CreditRoleKind, CreditedAs, RoleQualifier};

/// What a search for `query` finds, at most `limit` of each kind, read once.
async fn search(db: &Store, query: &str, limit: usize) -> BridgeSearchResults {
    let query = LibrarySearchQuery::parse(query).expect("a query that is not blank");
    let rows = db.read_rows(library_search(&query, limit)).await.unwrap();
    search_results(rows).unwrap()
}

/// The release and the track a spoken "play" of `query` plays.
async fn played(db: &Store, query: &str) -> Option<(String, String)> {
    let query = LibrarySearchQuery::parse(query).expect("a query that is not blank");
    let top = top_playable(db, &query).await.unwrap();
    top.map(|top| (top.release_id, top.track_id))
}

/// A library of 300 albums, each with an artist, a release, files, tracks and
/// a work.
async fn large_library() -> (Store, bae_util::test_files::TestFolder) {
    let (db, tmp) = temp_db(bae_app_base::SCHEMA).await;
    db.write(|sql| bae_records::test_fixtures::bulk_library::insert_on(&sql, 0, 300))
        .await
        .unwrap();
    (db, tmp)
}

/// B's search tables are local, written by B's triggers as it applies A's
/// writes: an album A writes, then renames, is found on B by each title in
/// turn.
#[test]
fn library_search_finds_rows_applied_from_another_device() {
    bae_store::test_devices::run_two_store_test(bae_app_base::SCHEMA, async |devices| {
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
            search(&reader, "écrin", 10).await;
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
        assert!(search(&reader, "écrin", 10).await
            .albums
            .is_empty());
        assert_eq!(
            search(&reader, "renamed album", 10).await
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
    let (db, _tmp) = composed_work_db(bae_app_base::SCHEMA).await;

    let results =
        search(&db, "Album Artist A", 10).await;
    assert_eq!(results.albums.len(), 1);
    assert_eq!(results.albums[0].id, ALBUM_A);
}

#[tokio::test]
async fn search_library_returns_artist_hits() {
    let (db, _tmp) = composed_work_db(bae_app_base::SCHEMA).await;

    let results =
        search(&db, "Album Artist A", 10).await;
    assert_eq!(results.artists.len(), 1);
    assert_eq!(results.artists[0].person_id, PERSON_ALBUM);
    assert_eq!(results.artists[0].count_line.count, 1);

    // Composer artists are artist rows too, but only surface as artist
    // hits when they have albums; the seeded composer has none.
    let composer =
        search(&db, "Displayed Composer A", 10).await;
    assert_eq!(composer.composers.len(), 1);
    assert!(composer.artists.is_empty());
}

/// Library search finds an artist, and a composer, by any other name its
/// credits print, as it finds their albums.
#[tokio::test]
async fn search_library_finds_an_artist_by_another_printed_name() {
    let (db, _tmp) = composed_work_db(bae_app_base::SCHEMA).await;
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
        search(&db, "printed alias", 10).await;
    assert_eq!(
        artist.artists.iter().map(|found| found.person_id.as_str()).collect::<Vec<_>>(),
        [PERSON_ALBUM]
    );
    let composer =
        search(&db, "composer alias", 10).await;
    assert_eq!(
        composer.composers.iter().map(|found| found.person_id.as_str()).collect::<Vec<_>>(),
        [PERSON_COMPOSER]
    );
}

#[tokio::test]
async fn search_library_matches_composer_and_work_sort_names() {
    let (db, _tmp) = composed_work_db(bae_app_base::SCHEMA).await;

    let composer_results =
        search(&db, "Hidden Composer", 10).await;
    assert_eq!(composer_results.composers.len(), 1);
    assert_eq!(composer_results.composers[0].person_id, PERSON_COMPOSER);

    write_cover(&test_records(&db), RELEASE_A, "cover bytes").await;
    let work_results =
        search(&db, "Displayed Work", 10).await;
    assert_eq!(work_results.works.len(), 1);
    assert_eq!(work_results.works[0].work_id, WORK_CHILD_A);
    assert_eq!(
        work_results.works[0].representative_cover.as_ref().map(|cover| cover.id.as_str()),
        Some(RELEASE_A)
    );
}

#[tokio::test]
async fn search_library_treats_like_metacharacters_as_literals() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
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
        search(&db, "50%", 10).await;
    assert_eq!(percent_results.albums.len(), 1);
    assert_eq!(percent_results.albums[0].id, ALBUM_PERCENT);
    assert_eq!(percent_results.tracks.len(), 1);
    assert_eq!(percent_results.tracks[0].track_id, TRACK_PERCENT);

    let underscore_results =
        search(&db, "A_B", 10).await;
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

/// The spoken-play read returns the track that a spoken "play" of a search
/// plays: the first track found, else the first track of the first album
/// found, and nothing when the search finds neither, as the library's SQL
/// orders them.
#[tokio::test]
async fn a_search_names_the_track_a_spoken_play_plays() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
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
    let top = async |query: &str| played(&db, query).await;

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
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .artist(NEEDLE_PERSON, "Needle Artist Name")
        .album(ALBUM_FOO, "Foo Album Title", Some(2026), &[NEEDLE_PERSON])
        .release(ALBUM_FOO, RELEASE_FOO)
        .tracks(RELEASE_FOO, &[(TRACK_FOO_FIRST, "Opening Title")])
        .write(&test_records(&db))
        .await;
    let found = async |query: &str| search(&db, query, 10).await.found;

    assert!(found("Opening Title").await, "a track found");
    assert!(found("Foo Album").await, "an album found");
    assert!(found("Needle Artist").await, "an artist found");
    assert!(!found("Nothing Matches This").await);

    let counts = search(&db, "Title", 10).await.section_counts;
    assert_eq!(
        counts,
        BridgeSearchSectionCounts { albums: 1, artists: 0, tracks: 1, composers: 0, works: 0 },
        "each section counts the rows it lists"
    );
    let capped = search(&db, "Title", 0).await.section_counts;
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
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .artist(NEEDLE_PERSON, "Needle Artist Name")
        .album(EMPTY_ALBUM, "Alpha Probe", Some(2026), &[NEEDLE_PERSON])
        .release(EMPTY_ALBUM, EMPTY_RELEASE)
        .album(PLAYABLE_ALBUM, "Beta Probe", Some(2026), &[NEEDLE_PERSON])
        .release(PLAYABLE_ALBUM, PLAYABLE_RELEASE)
        .tracks(PLAYABLE_RELEASE, &[(PLAYABLE_TRACK, "Only Title")])
        .write(&test_records(&db))
        .await;

    let top = played(&db, "Probe").await;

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
    let results = search(&db, query, 10).await;
    [
        results.albums.into_iter().map(|album| album.id).collect(),
        results.tracks.into_iter().map(|track| track.track_id).collect(),
        results.artists.into_iter().map(|artist| artist.person_id).collect(),
        results.composers.into_iter().map(|composer| composer.person_id).collect(),
        results.works.into_iter().map(|work| work.work_id).collect(),
    ]
}

#[tokio::test]
async fn search_library_ignores_case_outside_ascii() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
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
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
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
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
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
    bae_store::test_devices::run_two_store_test(bae_app_base::SCHEMA, async |devices| {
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

/// Searching with a limit keeps the first results in title order, tracks and
/// works included: the same ones the unlimited search lists first.
#[tokio::test]
async fn a_limited_search_keeps_the_first_titles() {
    let (db, _tmp) = large_library().await;
    let all = search(&db, "1", 300).await;
    let few = search(&db, "1", 5).await;
    let tracks = |found: &BridgeSearchResults| {
        found.tracks.iter().map(|track| track.track_id.clone()).take(5).collect::<Vec<_>>()
    };
    let works = |found: &BridgeSearchResults| {
        found.works.iter().map(|work| work.work_id.clone()).take(5).collect::<Vec<_>>()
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
    let (db, _tmp) = large_library().await;
    let plan = query_plan_steps(
        &db,
        LibrarySearchParams {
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
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    let plan = query_plan_steps(
        &db,
        TopPlayableParams { pattern: Some("Probe*".into()) },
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

/// The albums of [`bae_records::test_fixtures::credited_albums`] in a library.
async fn credited_library() -> (Store, bae_util::test_files::TestFolder) {
    let (db, dir) = temp_db(bae_app_base::SCHEMA).await;
    bae_records::test_fixtures::credited_albums::credited_albums().write(&test_records(&db)).await;
    (db, dir)
}

#[tokio::test]
async fn an_album_is_found_by_any_of_its_credits() {
    let (db, _dir) = credited_library().await;

    let results = search(&db, "Artist B", 10).await;

    let albums: Vec<(&str, String)> = results
        .albums
        .iter()
        .map(|album| (album.id.as_str(), album.artist_line.plain_text()))
        .collect();
    assert_eq!(albums, [(ALBUM_AB, "Artist A, Artist B".to_string())]);
}

#[tokio::test]
async fn a_track_search_row_names_its_own_credits_else_its_albums() {
    let (db, _dir) = credited_library().await;

    let results = search(&db, "Track", 10).await;

    let tracks: Vec<(&str, String)> = results
        .tracks
        .iter()
        .map(|track| (track.display.title.as_str(), track.display.artist_line.plain_text()))
        .collect();
    assert_eq!(
        tracks,
        [
            ("Track Credited", "Artist C".to_string()),
            ("Track Uncredited", "Various Artists".to_string()),
        ]
    );
}

#[tokio::test]
async fn work_summary_orders_composer_names_inside_the_aggregate() {
    let (db, _tmp) = aggregate_db(bae_app_base::SCHEMA).await;
    let results =
        search(&db, "Work Title A", 10).await;
    let summary = results.works.first().expect("work summary row");

    assert_eq!(
        summary.composer_names.as_deref(),
        Some("Composer Name First, Composer Name Second")
    );
}

/// Only the writing credits of a work name it: an artist the work credits as
/// its arranger is not among its composers.
#[tokio::test]
async fn a_found_work_names_its_writers_only() {
    let (db, _tmp) = temp_db(bae_app_base::SCHEMA).await;
    RecordsFixture::new()
        .artist(PERSON_PRIMARY, "Composer Name Writer")
        .artist(PERSON_ALBUM, "Composer Name Arranger")
        .work(SEARCHED_WORK, "Work Title One")
        .work_credit(SEARCHED_WORK, PERSON_PRIMARY, CreditedAs::of(CreditRoleKind::Writer))
        .work_credit(
            SEARCHED_WORK,
            PERSON_ALBUM,
            CreditedAs {
                role: CreditRole::Kind(CreditRoleKind::Arranger),
                qualifiers: vec![RoleQualifier::Stated("lead vocals".to_string())],
            },
        )
        .write(&test_records(&db))
        .await;

    let results = search(&db, "Work Title One", 10).await;
    assert_eq!(
        results.works.first().expect("the work").composer_names.as_deref(),
        Some("Composer Name Writer")
    );
}
