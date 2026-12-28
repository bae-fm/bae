use super::*;
use bae_util::test_channels::HANG_GUARD;
use bae_util::test_files::TestFolder;

async fn people_asking(
    catalogs: bae_catalogs::fake_catalogs::FakeCatalogs,
) -> (PeopleServices, String, TestFolder) {
    let temp = TestFolder::new();
    let library = bae_app_base::test_libraries::open_test_library_with(
        temp.path(),
        catalogs.providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    let artist = bae_util::test_ids::test_uuid("e36744a5-1a36-460f-891c-e7e558034edf");
    library
        .records()
        .insert_person(&bae_records::DbPerson {
            id: artist.clone(),
            name: "Test Artist".to_string(),
            sort_name: None,
            discogs_artist_id: None,
            musicbrainz_artist_id: None,
            created_at: time::UtcDateTime::now(),
        })
        .await
        .unwrap();
    let opened = bae_app_base::test_libraries::start_services(&library).await.unwrap();
    (PeopleServices::new(opened), artist, temp)
}

/// Catalogs that take each request and hold it until the returned sender
/// sends `true`, then drop its connection, which the catalogs take as out of
/// reach.
async fn held_catalogs(
) -> (bae_catalogs::fake_catalogs::FakeCatalogs, tokio::sync::watch::Sender<bool>) {
    let listener =
        tokio::net::TcpListener::bind("127.0.0.1:0").await.expect("test listener should bind");
    let origin = format!("http://{}", listener.local_addr().expect("the listener has an address"));
    let (release, released) = tokio::sync::watch::channel(false);
    bae_util::test_spawn::task(async move {
        while let Ok((stream, _)) = listener.accept().await {
            let mut released = released.clone();
            bae_util::test_spawn::task(async move {
                let held = stream;
                // The sender dropping ends the wait too, with the test over.
                drop(released.wait_for(|released| *released).await);
                drop(held);
            });
        }
    });
    let http = bae_util::http::Http::for_test().serve_every_host(origin.parse().unwrap());
    (bae_catalogs::fake_catalogs::FakeCatalogs::over(http), release)
}

/// A person's source menus list the sources the records the person links lead
/// to, each asking while the catalogs hold their answers, and name every
/// source they cannot reach in one line once the catalogs can't be reached; a
/// person linking no record has none.
#[tokio::test]
async fn a_persons_menus_follow_their_linked_records_until_each_answers() {
    use crate::MenuState;
    use bae_catalogs::person_sources::FetchedSource;
    use bae_records::PersonSource;
    let (catalogs, release) = held_catalogs().await;
    let (services, artist, _temp_dir) = people_asking(catalogs).await;

    let unlinked = services.subscribe_person_source_menus(&artist, Some("en")).await.unwrap();
    let nobody = unlinked.next().await.unwrap();
    assert!(nobody.name.rows.is_empty() && nobody.name.unreachable.is_none());

    // The link stores what the sources give, which the held catalogs hold
    // back, so the artist links the record with no answer.
    services
        .library
        .records()
        .link_person_catalog_record_for_test(
            &artist,
            bae_catalogs::catalog::LookupCatalog::MusicBrainz,
            "mb-1",
        )
        .await
        .unwrap();
    let watch = services.subscribe_person_source_menus(&artist, Some("en")).await.unwrap();
    let first = tokio::time::timeout(HANG_GUARD, watch.next()).await.unwrap().unwrap();
    let listed: Vec<_> = first.name.rows.iter().map(|row| row.source).collect();
    assert_eq!(listed, [PersonSource::MusicBrainz, PersonSource::Wikipedia]);
    assert!(first.name.rows.iter().all(|row| row.state == MenuState::Asking));

    let pictures = services.subscribe_person_source_pictures(&artist).await.unwrap();
    let mut shown = tokio::time::timeout(HANG_GUARD, pictures.next()).await.unwrap().unwrap();
    assert_eq!(shown.asking, Some(AskingSources::Named(vec![FetchedSource::Commons])));
    assert!(shown.sections.is_empty() && shown.unreachable.is_none());

    release.send(true).expect("the held requests are waiting");
    let mut last = first;
    while !last.name.rows.is_empty() {
        last = tokio::time::timeout(HANG_GUARD, watch.next()).await.unwrap().unwrap();
    }
    assert_eq!(
        last.bio.unreachable,
        Some(vec![PersonSource::MusicBrainz, PersonSource::Wikipedia])
    );

    while shown.asking.is_some() {
        shown = tokio::time::timeout(HANG_GUARD, pictures.next()).await.unwrap().unwrap();
    }
    assert!(shown.sections.is_empty());
    assert_eq!(shown.unreachable, Some(vec![FetchedSource::Commons]));
}

/// A source picture's bytes come from core's cache on every platform, and a
/// picture it can't fetch is an error, not an empty picture.
#[tokio::test]
async fn a_source_pictures_bytes_come_from_the_cache() {
    let (services, _, _temp_dir) =
        people_asking(bae_catalogs::fake_catalogs::FakeCatalogs::offline()).await;
    let url = "https://img.example.test/one.jpg";
    services.library.remote_images().put_for_test(url, b"jpeg bytes").await;

    assert_eq!(services.source_picture_bytes(url).await.unwrap(), b"jpeg bytes");
    assert!(services.source_picture_bytes("https://img.example.test/none.jpg").await.is_err());
}

/// The catalogs' people for a typed name leave out the person whose record a
/// library person links, and Discogs, which this device keeps no key for, is
/// neither searched nor named as out of reach.
#[tokio::test]
async fn catalog_people_leave_out_the_records_the_library_holds() {
    use bae_catalogs::artist_search::CatalogPeopleState;
    let host = bae_util::test_host::FakeHost::start().await;
    host.route(
        "",
        200,
        r#"{"artists":[{"id":"mb-1","name":"Test Artist"},{"id":"mb-2","name":"Test Artist","disambiguation":"another"}]}"#,
    );
    let catalogs = bae_catalogs::fake_catalogs::FakeCatalogs::over(
        bae_util::http::Http::for_test().serve_every_host(host.base_url().parse().unwrap()),
    );
    let (services, artist, _temp_dir) = people_asking(catalogs).await;
    services
        .library
        .records()
        .link_person_catalog_record_for_test(
            &artist,
            bae_catalogs::catalog::LookupCatalog::MusicBrainz,
            "mb-1",
        )
        .await
        .unwrap();

    let watch = services.subscribe_catalog_people("Test Artist").await.unwrap();
    let mut state = tokio::time::timeout(HANG_GUARD, watch.next()).await.unwrap().unwrap();
    while matches!(state, CatalogPeopleState::Searching { .. }) {
        state = tokio::time::timeout(HANG_GUARD, watch.next()).await.unwrap().unwrap();
    }

    let CatalogPeopleState::Answered { people, unreachable, discogs_page } = state else {
        panic!("the search answered");
    };
    let records: Vec<_> = people.iter().map(|person| person.found.record_id.as_str()).collect();
    assert_eq!(records, ["mb-2"]);
    assert!(unreachable.is_empty());
    assert_eq!(discogs_page, None);
}

use bae_catalogs::catalog::LookupCatalog;

/// Linking a person to a catalog record whose source can't be asked about
/// fails with an error naming the person, and leaves the person unlinked.
#[tokio::test]
async fn a_link_whose_source_is_unreachable_fails_naming_the_person() {
    let dir = bae_util::test_files::TestFolder::new();
    let fakes = bae_catalogs::fake_catalogs::FakeCatalogs::offline();
    let library = bae_app_base::test_libraries::open_test_library_with(
        dir.path(),
        fakes.providers(),
        bae_util::http::Http::for_test(),
    )
    .await;
    library
        .catalogs()
        .store_discogs_key("test-discogs-token", bae_preferences::DiscogsValidation::Valid)
        .await
        .unwrap();
    fakes.seed_discogs_artist_refused("4242");
    let services = PeopleServices::new(
        bae_app_base::test_libraries::start_services(&library)
            .await
            .expect("the test library's services start"),
    );
    let person = bae_records::DbPerson {
        id: bae_util::test_ids::test_uuid("person-to-link"),
        name: "Person To Link".to_string(),
        sort_name: None,
        discogs_artist_id: None,
        musicbrainz_artist_id: None,
        created_at: time::UtcDateTime::now(),
    };
    library.records().insert_person(&person).await.unwrap();

    let error = services
        .link_person_catalog_record(&person.id, LookupCatalog::Discogs, "4242", None)
        .await
        .expect_err("an unreachable source fails the link");

    assert_eq!(
        error.category(),
        bae_diagnostics::UiErrorCategory::PersonLookupFailed {
            person: "Person To Link".to_string()
        }
    );
    let kept =
        library.records().find_person_by_id(&person.id).await.unwrap().expect("the person stays");
    assert_eq!(kept.discogs_artist_id, None, "the failed link linked nothing");
}

/// While MusicBrainz turns everyone away, the link says it waits, and then
/// links the person as MusicBrainz answers.
#[tokio::test]
async fn a_link_says_musicbrainz_is_busy_until_it_answers() {
    const LOOKUP: &str = "/ws/2/artist/mb-1";
    let host = bae_util::test_host::FakeHost::start().await;
    host.reroute_with_headers(LOOKUP, 503, "x-ratelimit-zone: global\r\nretry-after: 1\r\n");
    host.hold(LOOKUP);
    let catalogs = bae_catalogs::fake_catalogs::FakeCatalogs::over(
        bae_util::http::Http::for_test().serve_every_host(host.base_url().parse().unwrap()),
    );
    let (services, artist, _temp_dir) = people_asking(catalogs).await;
    let link = crate::BridgePersonRecordLink::new();
    let waits = link.watch();
    assert!(!waits.next().await.unwrap());

    let linking = services.link_person_catalog_record(
        &artist,
        LookupCatalog::MusicBrainz,
        "mb-1",
        Some(&link),
    );
    let answering = async {
        // The first refusal begins the row, and the second goes on with it.
        host.wait_for_request(LOOKUP, 1).await;
        host.let_one_through();
        host.wait_for_request(LOOKUP, 2).await;
        assert!(waits.next().await.unwrap(), "the link says it waits");
        host.reroute(LOOKUP, 200, r#"{"id":"mb-1","name":"Test Artist"}"#);
        host.release();
    };
    let (linked, ()) = tokio::time::timeout(HANG_GUARD, async { tokio::join!(linking, answering) })
        .await
        .expect("the link finishes");
    linked.expect("the person links the record");

    assert!(!waits.next().await.unwrap(), "the link no longer waits");
    let person = services.library.records().find_person_by_id(&artist).await.unwrap().unwrap();
    assert_eq!(person.musicbrainz_artist_id.as_deref(), Some("mb-1"));
}
