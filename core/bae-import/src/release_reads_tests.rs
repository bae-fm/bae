use super::*;
use bae_catalogs::album_links::AlbumLinks;
use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::records::PayloadSource;
use bae_catalogs::search::SourceFailure;
use bae_catalogs::source_release::{
    CatalogFacts, SourceRelease, UnfetchedDocument, UnfetchedReason,
};
use bae_catalogs::test_releases::mb_release_json;
use bae_catalogs::LookupFailure;
use bae_util::test_host::FakeHost;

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
    let reads = ReleaseReads::new(
        crate::tables::ImportTables::new(database),
        sessions,
        bae_diagnostics::Diagnostics::noop(),
        super::test_tasks(),
    );

    let error = reads
        .release(
            &LookupRef::new(LookupCatalog::MusicBrainz, "mb-release-1"),
            ReadDepth::Complete,
            CallClass::REQUESTED,
            None,
        )
        .await
        .unwrap_err();

    assert!(
        matches!(error, ImportError::CatalogSession(crate::CatalogSessionError::Preferences(_))),
        "{error:?}"
    );
}

/// Reads over catalogs a test answers, with MusicBrainz release `mb-1` stored
/// from a complete read whose release group page failed. Its group links a
/// Wikidata item naming a second group, which a complete read alone follows.
async fn reads_of_a_stored_release(
    host: &FakeHost,
) -> (ReleaseReads, SourceRelease, bae_util::test_files::TestFolder) {
    host.route("/release/mb-1?", 200, mb_release_json("mb-1", "rg-1", &[1_000]));
    host.route(
        "/release-group/rg-1?",
        200,
        r#"{"id":"rg-1","relations":[{"url":{"resource":"https://www.wikidata.org/wiki/Q1"}}]}"#,
    );
    host.route(
        "/w/api.php?action=wbgetentities&ids=Q1&",
        200,
        r#"{"entities":{"Q1":{"id":"Q1","claims":{"P436":[{"mainsnak":{"datavalue":{"value":"rg-2"}}}]}}}}"#,
    );
    let (_, database, temp_dir) =
        bae_import_base::test_fixtures::test_sessions_over(crate::TEST_SCHEMA).await;
    let http = bae_util::http::Http::for_test()
        .serve("musicbrainz.org", host.base_url())
        .serve("www.wikidata.org", host.base_url());
    #[expect(
        clippy::disallowed_methods,
        reason = "test code: it takes the runtime the test runs on"
    )]
    let sessions = crate::CatalogSessions::new(
        bae_catalogs::fake_catalogs::FakeCatalogs::over(http).providers(),
        database.clone(),
        bae_preferences::PreferencesRow::new(database.clone()),
        bae_diagnostics::Diagnostics::noop(),
        tokio::runtime::Handle::current(),
    );
    let tables = crate::tables::ImportTables::new(database);
    let mut stored = SourceRelease::for_test(LookupRef::new(LookupCatalog::MusicBrainz, "mb-1"));
    stored.unfetched = vec![UnfetchedDocument {
        document: PayloadSource::MusicBrainzReleaseGroup,
        key: "missing".to_string(),
        reason: UnfetchedReason::Failed(bae_catalogs::LookupFailure::Timeout),
    }];
    if let CatalogFacts::MusicBrainz { album_links, .. } = &mut stored.catalog {
        *album_links = AlbumLinks::Unread;
    }
    tables.save_source_release(&stored).await.unwrap();
    let reads = ReleaseReads::new(
        tables,
        sessions,
        bae_diagnostics::Diagnostics::noop(),
        super::test_tasks(),
    );
    (reads, stored, temp_dir)
}

/// A release stored from a complete read is read again completely when an
/// identification read asks for it, so the reading the run judges can take
/// the stored one's place.
#[tokio::test]
async fn a_release_stored_complete_is_read_again_completely() {
    let host = FakeHost::start().await;
    host.route("/release-group/rg-2?", 200, r#"{"id":"rg-2"}"#);
    let (reads, stored, _temp) = reads_of_a_stored_release(&host).await;

    let read = reads
        .release(stored.release(), ReadDepth::Identification, CallClass::REQUESTED, None)
        .await
        .unwrap();

    assert_eq!(host.count_containing("/release-group/rg-2?"), 1);
    assert_eq!(read.stored.unfetched, Vec::new());
}

/// A Disc ID answer's release stored from a complete read is read again with a
/// release lookup, its own page included, not from the answer.
#[tokio::test]
async fn a_disc_id_release_stored_complete_is_read_with_a_release_lookup() {
    let host = FakeHost::start().await;
    host.route("/release-group/rg-2?", 200, r#"{"id":"rg-2"}"#);
    let (reads, _, _temp) = reads_of_a_stored_release(&host).await;
    let answered =
        DiscIdRelease::new("mb-1".to_string(), mb_release_json("mb-1", "rg-1", &[1_000]));

    let read = reads.disc_id_release(&answered, CallClass::REQUESTED, None).await.unwrap();

    assert_eq!(host.count_containing("/release/mb-1?"), 1);
    assert_eq!(read.stored.unfetched, Vec::new());
}

/// Where the new reading is no fuller than the stored one, the stored one is
/// the answer, and a run judges it by its own failed page, not by the page the
/// new reading failed to get.
#[tokio::test]
async fn a_reading_no_fuller_than_the_stored_one_gives_way_to_it() {
    let host = FakeHost::start().await;
    host.route("/release-group/rg-2?", 400, "Rejected group request");
    let (reads, stored, _temp) = reads_of_a_stored_release(&host).await;

    let read = reads
        .release(stored.release(), ReadDepth::Identification, CallClass::REQUESTED, None)
        .await
        .unwrap();

    assert_eq!(host.count_containing("/release-group/rg-2?"), 1);
    assert_eq!(read.stored, stored);
    assert_eq!(read.stored.musicbrainz_failure(), Some(LookupFailure::Timeout));
    assert_eq!(
        read.stored.album_failure(),
        Some(SourceFailure { source: Catalog::MusicBrainz, failure: LookupFailure::Timeout })
    );
}
