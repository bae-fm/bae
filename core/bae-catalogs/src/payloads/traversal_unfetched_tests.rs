//! What a read names as not got: a source that failed, and a document on a
//! catalog the read did not ask.

use super::*;
use crate::discogs::client::DiscogsError;
use crate::musicbrainz::MusicBrainzError;
use crate::search::SourceFailure;
use crate::source_release::SourceRelease;
use crate::LookupFailure;

/// What a fetch followed a link to and did not get is named with the
/// release: a source that failed, and a Discogs document with no key to ask
/// with. A catalog answering that there is none is not missing anything.
#[tokio::test]
async fn documents_a_fetch_could_not_get_are_named() {
    let selected = LookupRef::new(LookupCatalog::MusicBrainz, "missing-parts-release");
    let server = ProviderServer::start(HashMap::from([
        (
            "/ws/2/release/missing-parts-release".into(),
            (
                200,
                release_json(
                    selected.key(),
                    Some("missing-parts-group"),
                    &["https://www.discogs.com/release/950001"],
                ),
            ),
        ),
        ("/ws/2/release-group/missing-parts-group".into(), (400, "Rejected group request".into())),
    ]))
    .await;
    let fetched = server
        .providers
        .fetch_payloads(
            None,
            &LookupCatalog::ALL,
            &selected,
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();
    let mut unfetched = fetched.unfetched.clone();
    unfetched.sort_by_key(|document| document.key.clone());
    assert_eq!(
        unfetched,
        vec![
            UnfetchedDocument {
                document: PayloadSource::Discogs,
                key: "950001".into(),
                reason: UnfetchedReason::NotAsked,
            },
            UnfetchedDocument {
                document: PayloadSource::MusicBrainzReleaseGroup,
                key: "missing-parts-group".into(),
                reason: UnfetchedReason::Failed(crate::LookupFailure::Provider {
                    status: Some(400)
                }),
            },
        ]
    );
    let stored = fetched.extract().unwrap();
    assert!(
        stored.fetch_could_add(ReadDepth::Complete, &[LookupCatalog::MusicBrainz]),
        "the failed group can be asked again"
    );
    let mut only_the_key_missing = stored.clone();
    only_the_key_missing.unfetched.retain(|document| document.reason == UnfetchedReason::NotAsked);
    assert!(
        !only_the_key_missing.fetch_could_add(ReadDepth::Complete, &[LookupCatalog::MusicBrainz]),
        "without a key, asking again gets no Discogs document"
    );
    assert!(
        only_the_key_missing.fetch_could_add(ReadDepth::Complete, &LookupCatalog::ALL),
        "with a key, the Discogs document can be asked for"
    );
}

/// A session with Discogs switched off reads a MusicBrainz release without
/// asking Discogs for the release and master its pages link, though it holds
/// a key: each is named as not asked, and reading again adds them once
/// Discogs is switched on.
#[tokio::test]
async fn a_read_asks_a_switched_off_discogs_nothing() {
    let server = ProviderServer::start(linked_pair_answers()).await;
    let session = crate::providers::CatalogSession::new(
        Some(Arc::new(server.fakes.discogs_client("fixture-token"))),
        vec![LookupCatalog::MusicBrainz],
        server.providers.clone(),
    );
    let payloads = session
        .fetch_payloads(
            &LookupRef::new(LookupCatalog::MusicBrainz, "cycle-release"),
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();

    assert_eq!(
        server.requests(),
        HashMap::from([
            ("/ws/2/release/cycle-release".into(), 1),
            ("/ws/2/release-group/cycle-group".into(), 1),
        ])
    );
    let mut unfetched = payloads.unfetched.clone();
    unfetched.sort_by_key(|document| document.key.clone());
    assert_eq!(
        unfetched,
        vec![
            UnfetchedDocument {
                document: PayloadSource::Discogs,
                key: "920001".into(),
                reason: UnfetchedReason::NotAsked,
            },
            UnfetchedDocument {
                document: PayloadSource::DiscogsMaster,
                key: "920002".into(),
                reason: UnfetchedReason::NotAsked,
            },
        ]
    );
    let stored = payloads.extract().unwrap();
    assert!(!stored.fetch_could_add(ReadDepth::Complete, session.asked()));
    assert!(stored.fetch_could_add(ReadDepth::Complete, &LookupCatalog::ALL));
}

/// A session with MusicBrainz switched off reads a Discogs release and its
/// master without asking MusicBrainz which of its releases and release
/// groups link them.
#[tokio::test]
async fn a_read_asks_a_switched_off_musicbrainz_nothing() {
    let server = ProviderServer::start(linked_pair_answers()).await;
    let session = crate::providers::CatalogSession::new(
        Some(Arc::new(server.fakes.discogs_client("fixture-token"))),
        vec![LookupCatalog::Discogs],
        server.providers.clone(),
    );
    let payloads = session
        .fetch_payloads(
            &LookupRef::new(LookupCatalog::Discogs, "920001"),
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();

    assert_eq!(
        server.requests(),
        HashMap::from([("/releases/920001".into(), 1), ("/masters/920002".into(), 1)])
    );
    let mut unfetched = payloads.unfetched.clone();
    unfetched.sort_by_key(|document| document.key.clone());
    assert_eq!(
        unfetched,
        vec![
            UnfetchedDocument {
                document: PayloadSource::MusicBrainzDiscogsXref,
                key: "920001".into(),
                reason: UnfetchedReason::NotAsked,
            },
            UnfetchedDocument {
                document: PayloadSource::MusicBrainzDiscogsMasterXref,
                key: "920002".into(),
                reason: UnfetchedReason::NotAsked,
            },
        ]
    );
}

/// A linked page a catalog answers 404 for is that catalog's answer: the
/// release lacks nothing a later read could add, and a read that follows its
/// links further in the same session is answered without asking for it again.
#[tokio::test]
async fn a_page_a_catalog_does_not_have_is_not_missing() {
    let selected = LookupRef::new(LookupCatalog::MusicBrainz, "gone-links-release");
    let server = ProviderServer::start(HashMap::from([
        (
            "/ws/2/release/gone-links-release".into(),
            (
                200,
                release_json(
                    selected.key(),
                    Some("gone-group"),
                    &[
                        "https://www.discogs.com/release/930001",
                        "https://www.wikidata.org/wiki/Q930002",
                    ],
                ),
            ),
        ),
        ("/ws/2/release-group/gone-group".into(), (404, String::new())),
        ("/releases/930001".into(), (404, String::new())),
        (
            "wikidata:Q930002".into(),
            (200, r#"{"entities":{"Q930002":{"id":"Q930002","missing":""}}}"#.into()),
        ),
    ]))
    .await;
    let discogs = server.fakes.discogs_client("fixture-token");

    for depth in [ReadDepth::Identification, ReadDepth::Complete] {
        let fetched = server
            .providers
            .fetch_payloads(
                Some(&discogs),
                &LookupCatalog::ALL,
                &selected,
                depth,
                CallClass::REQUESTED,
            )
            .await
            .unwrap();
        assert_eq!(fetched.unfetched, Vec::new());
        assert!(!fetched
            .extract()
            .unwrap()
            .fetch_could_add(ReadDepth::Complete, &LookupCatalog::ALL));
    }

    assert_eq!(
        server.requests(),
        HashMap::from([
            ("/ws/2/release/gone-links-release".into(), 1),
            ("/ws/2/release-group/gone-group".into(), 1),
            ("/releases/930001".into(), 1),
            ("wikidata:Q930002".into(), 1),
        ])
    );
}

/// A full read after an identification read in the same session asks for the
/// pages the identification read did not, and no other.
#[tokio::test]
async fn a_full_read_after_an_identification_read_asks_for_the_new_pages_alone() {
    let server = ProviderServer::start(linked_pair_answers()).await;
    let discogs = server.fakes.discogs_client("fixture-token");
    let selected = LookupRef::new(LookupCatalog::MusicBrainz, "cycle-release");
    let read = |depth| {
        server.providers.fetch_payloads(
            Some(&discogs),
            &LookupCatalog::ALL,
            &selected,
            depth,
            CallClass::REQUESTED,
        )
    };

    read(ReadDepth::Identification).await.unwrap();
    let mut asked = HashMap::from([
        ("/ws/2/release/cycle-release".into(), 1),
        ("/ws/2/release-group/cycle-group".into(), 1),
        ("/releases/920001".into(), 1),
    ]);
    assert_eq!(server.requests(), asked);

    read(ReadDepth::Complete).await.unwrap();
    asked.insert("/masters/920002".into(), 1);
    assert_eq!(server.requests(), asked);
}

/// A page MusicBrainz does not have, reached through two Discogs addresses,
/// is absent both times, not a failure the second: the release's address leads
/// to a release filed under the group its master's address leads to.
#[tokio::test]
async fn a_page_absent_under_one_key_is_absent_under_another() {
    let server = ProviderServer::start(HashMap::from([(
        "/ws/2/release-group/gone-shared-group".into(),
        (404, String::new()),
    )]))
    .await;
    server.fakes.seed_discogs_release(
        "910001",
        serde_json::json!({"id":910001,"title":"Album Title","master_id":910002}).to_string(),
    );
    server.fakes.seed_discogs_master("910002", serde_json::json!({"id":910002}).to_string());
    server.fakes.seed_discogs_page_lookup(&[
        (DiscogsPage::Release("910001".into()), Some("mb-release")),
        (DiscogsPage::Master("910002".into()), Some("gone-shared-group")),
    ]);
    server.fakes.seed_musicbrainz_release(
        "mb-release",
        release_json("mb-release", Some("gone-shared-group"), &[]),
    );
    let discogs = server.fakes.discogs_client("fixture-token");

    let fetched = server
        .providers
        .fetch_payloads(
            Some(&discogs),
            &LookupCatalog::ALL,
            &LookupRef::new(LookupCatalog::Discogs, "910001"),
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap();

    assert_eq!(fetched.unfetched, Vec::new());
    assert_eq!(
        server.requests(),
        HashMap::from([("/ws/2/release-group/gone-shared-group".into(), 1)])
    );
}

/// What a complete read of `release` fails with, from a catalog answering its
/// page `path` 404.
async fn failure_of_a_release_answered_404(path: &str, release: LookupRef) -> CatalogError {
    let server = ProviderServer::start(HashMap::from([(path.into(), (404, String::new()))])).await;
    let discogs = server.fakes.discogs_client("fixture-token");
    server
        .providers
        .fetch_payloads(
            Some(&discogs),
            &LookupCatalog::ALL,
            &release,
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap_err()
}

/// The release's own page is the read: MusicBrainz having none fails it.
#[tokio::test]
async fn a_release_musicbrainz_does_not_have_fails_the_read() {
    let error = failure_of_a_release_answered_404(
        "/ws/2/release/gone-release",
        LookupRef::new(LookupCatalog::MusicBrainz, "gone-release"),
    )
    .await;

    assert!(matches!(error, CatalogError::MusicBrainz(MusicBrainzError::NotFound(_))), "{error:?}");
}

/// The release's own page is the read: Discogs having none fails it.
#[tokio::test]
async fn a_release_discogs_does_not_have_fails_the_read() {
    let error = failure_of_a_release_answered_404(
        "/releases/940001",
        LookupRef::new(LookupCatalog::Discogs, "940001"),
    )
    .await;

    assert!(matches!(error, CatalogError::Discogs(DiscogsError::NotFound)), "{error:?}");
}

/// The MusicBrainz release `id`, read in full from a server answering
/// `answers`.
async fn musicbrainz_read_in_full(
    id: &str,
    answers: HashMap<String, (u16, String)>,
) -> SourceRelease {
    let server = ProviderServer::start(answers).await;
    server
        .providers
        .fetch_payloads(
            None,
            &LookupCatalog::ALL,
            &LookupRef::new(LookupCatalog::MusicBrainz, id),
            ReadDepth::Complete,
            CallClass::REQUESTED,
        )
        .await
        .unwrap()
        .extract()
        .unwrap()
}

/// A failed page says how it failed, for the lookup of MusicBrainz and for
/// the album it left unknown.
#[tokio::test]
async fn a_failed_page_says_how_it_failed() {
    // The group's page fails, so nothing names the release's album.
    let release = musicbrainz_read_in_full(
        "unread-release",
        HashMap::from([
            (
                "/ws/2/release/unread-release".into(),
                (200, release_json("unread-release", Some("failing-group"), &[])),
            ),
            ("/ws/2/release-group/failing-group".into(), (400, "Rejected group request".into())),
        ]),
    )
    .await;

    let refused = LookupFailure::Provider { status: Some(400) };
    assert_eq!(release.musicbrainz_failure(), Some(refused.clone()));
    assert_eq!(
        release.album_failure(),
        Some(SourceFailure { source: Catalog::MusicBrainz, failure: refused })
    );
}

/// A page on a catalog the read did not ask failed nothing, though it leaves
/// the album unknown.
#[tokio::test]
async fn a_catalog_a_read_did_not_ask_failed_nothing() {
    let release = musicbrainz_read_in_full(
        "unasked-release",
        HashMap::from([(
            "/ws/2/release/unasked-release".into(),
            (
                200,
                release_json("unasked-release", None, &["https://www.discogs.com/release/950001"]),
            ),
        )]),
    )
    .await;

    assert_eq!(release.album_links(), crate::album_links::AlbumLinks::Unread);
    assert_eq!(release.musicbrainz_failure(), None);
    assert_eq!(release.album_failure(), None);
}

/// A request bae could not make is bae's failure, not a page its catalog
/// failed to give; an answer it cannot read is the catalog's.
#[test]
fn a_failure_of_bae_s_own_is_not_a_page_s() {
    let own = CatalogError::MusicBrainz(MusicBrainzError::NothingAsked("nothing to search by"));
    assert_eq!(page_failure(&own), None);
    let unreadable =
        CatalogError::SourceData { catalog: Catalog::Wikidata, detail: "not an item".into() };
    assert_eq!(page_failure(&unreadable), Some(LookupFailure::Provider { status: None }));
}
