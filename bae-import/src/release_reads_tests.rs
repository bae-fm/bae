use super::*;
use bae_catalogs::catalog::LookupCatalog;

/// A MusicBrainz release is read with the library's catalog session, so a
/// read whose preferences cannot be read fails with that error, rather than
/// reading with MusicBrainz alone as though nothing were switched off.
#[tokio::test]
async fn a_release_read_fails_when_the_preferences_cannot_be_read() {
    let (sessions, database, temp_dir) =
        bae_import_base::test_fixtures::test_sessions_over(crate::TEST_SCHEMA).await;
    let directory = temp_dir.path().to_path_buf();
    bae_util::test_spawn::on_blocking_pool(move || {
        bae_preferences::plant_unknown_replay_gain_mode_for_test(&directory)
    })
    .await;
    #[expect(
        clippy::disallowed_methods,
        reason = "test code: it takes the runtime the test runs on"
    )]
    let runtime = tokio::runtime::Handle::current();
    let reads = ReleaseReads::new(
        crate::tables::ImportTables::new(database),
        sessions,
        bae_diagnostics::Diagnostics::noop(),
        runtime,
    );

    let error = reads
        .release(
            &LookupRef::new(LookupCatalog::MusicBrainz, "mb-release-1"),
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap_err();

    assert!(
        matches!(error, ImportError::CatalogSession(crate::CatalogSessionError::Preferences(_))),
        "{error:?}"
    );
}
