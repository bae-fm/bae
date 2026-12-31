use super::*;

/// A transport failure as reqwest reports it: a connection to a port nothing
/// listens on is refused.
async fn transport_error() -> DiscogsError {
    let refusing = bae_util::test_ports::ReservedPort::reserve();
    let error = reqwest::Client::new()
        .get(format!("http://127.0.0.1:{}/", refusing.number()))
        .send()
        .await
        .expect_err("nothing listens on the port");
    DiscogsError::Transport(error)
}

#[test]
fn a_key_discogs_accepts_is_valid() {
    assert!(matches!(DiscogsCheck::of(Ok(())), Ok(DiscogsCheck::Valid)));
}

#[test]
fn a_key_discogs_turns_down_is_rejected() {
    assert!(matches!(
        DiscogsCheck::of(Err(DiscogsError::InvalidApiKey)),
        Ok(DiscogsCheck::Rejected)
    ));
}

/// A request that never reached Discogs says nothing about the key, and says
/// the person is offline.
#[tokio::test]
async fn a_request_that_never_reached_discogs_is_offline() {
    let check = DiscogsCheck::of(Err(transport_error().await));
    let Ok(DiscogsCheck::Offline(error)) = check else {
        panic!("a transport failure is the person being offline: {check:?}");
    };
    assert!(matches!(error, DiscogsError::Transport(_)), "{error}");
}

/// Discogs answering with something that is neither a verdict on the key nor
/// a lost connection is not offline: it stays an error, with its cause.
#[test]
fn an_answer_that_is_no_verdict_is_a_failure_not_offline() {
    for unusable in [
        DiscogsError::Provider {
            status: reqwest::StatusCode::SERVICE_UNAVAILABLE,
            told_wait: None,
        },
        DiscogsError::NotFound,
        DiscogsError::Serialization(serde_json::from_str::<i32>("nope").unwrap_err()),
    ] {
        let reason = unusable.to_string();
        let Err(kept) = DiscogsCheck::of(Err(unusable)) else {
            panic!("{reason} is not a verdict on the key and not offline");
        };
        assert_eq!(kept.to_string(), reason);
    }
}

#[test]
fn a_gallery_request_that_cannot_be_made_is_reported_once() {
    let (diagnostics, bugs) = crate::test_fixtures::recording_diagnostics();
    let providers = Providers::new(Http::for_test(), diagnostics);
    let unmakeable = crate::remote_image::RemoteImageError::at(
        crate::remote_image::ARCHIVE,
        crate::remote_image::RemoteImageFailure::Transport {
            context: "Failed to fetch image",
            error: bae_util::http::unbuildable_request_error(),
        },
    );

    assert!(providers.reporting_gallery(Err(unmakeable.into())).is_err());

    assert_eq!(
        crate::test_fixtures::reported(&bugs),
        [(
            "Cover Art Archive gallery".to_string(),
            "RemoteImageError > RemoteImageFailure::Transport".to_string()
        )]
    );
}

#[tokio::test]
async fn a_gallery_that_loses_its_connection_is_no_bug() {
    let (diagnostics, bugs) = crate::test_fixtures::recording_diagnostics();
    let providers = Providers::new(Http::for_test(), diagnostics);
    let session = CatalogSession::new(None, vec![LookupCatalog::MusicBrainz], providers);

    assert!(session.musicbrainz_group_gallery("group-1").await.is_err());

    assert_eq!(bugs.reports(), []);
}

/// *Pictures* lists Discogs' pictures with discogs.com the server picked, with
/// a key or without one, and in a build with no mirrors whatever is switched
/// on.
#[test]
fn pictures_lists_discogs_only_where_discogs_com_adds_it() {
    let (diagnostics, _bugs) = crate::test_fixtures::recording_diagnostics();
    let official = Providers::new(Http::for_test(), diagnostics);
    let mirrored = official.clone().with_mirrors("https://mirror.test");
    let lists_discogs = |providers: &Providers, discogs: Option<CatalogServer>, key: bool| {
        let client =
            key.then(|| Arc::new(providers.discogs_client("test-token".to_string(), None)));
        let asked = AskedServers::new(Some(CatalogServer::Official), discogs);
        CatalogSession::with_servers(client, asked, providers.clone())
            .browsed_picture_sources()
            .contains(&FetchedSource::Discogs)
    };

    assert!(lists_discogs(&mirrored, Some(CatalogServer::Official), true));
    assert!(lists_discogs(&mirrored, Some(CatalogServer::Official), false));
    assert!(!lists_discogs(&mirrored, Some(CatalogServer::Mirror), true));
    assert!(!lists_discogs(&mirrored, Some(CatalogServer::Mirror), false));
    // A phone of the build with mirrors asks for no server of Discogs.
    assert!(!lists_discogs(&mirrored, None, true));
    assert!(lists_discogs(&official, Some(CatalogServer::Official), true));
    assert!(lists_discogs(&official, None, false));
}
