/// An id that names no album and no track fails the resolve instead of
/// being taken for a track id.
#[tokio::test]
async fn resolving_an_unknown_id_fails_naming_it() {
    let dir = bae_util::test_files::TestFolder::new();
    let library = bae_app_base::test_libraries::open_test_library(dir.path()).await;
    let services = bae_bridge::test_services::start_services(&library)
        .await
        .expect("the test library's services start");

    let error = services
        .resolve_to_track_ids(&["missing-id".to_string()])
        .await
        .expect_err("an unknown id fails");

    assert!(
        matches!(error, bae_app_base::LibraryError::TrackMapping(message) if message.contains("missing-id")),
        "unknown ids must fail instead of being treated as track ids"
    );
}
