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
    let services = bae_bridge::test_services::start_services(&library)
        .await
        .expect("the test library's services start");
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
        .link_person_catalog_record(&person.id, LookupCatalog::Discogs, "4242")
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
