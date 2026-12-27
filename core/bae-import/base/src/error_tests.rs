use super::*;
use bae_catalogs::musicbrainz::MusicBrainzError;
use bae_catalogs::CatalogError;

/// A remote-image fetch that failed names the service that serves the
/// address when the service did not give the image or sent bytes that are no
/// image, and shows as bae's own failure when bae could not build the request
/// or finish its cache task.
#[tokio::test]
async fn a_failed_remote_image_fetch_shows_as_whose_failure_it_is() {
    use bae_catalogs::remote_image::{RemoteImageError, RemoteImageFailure};
    use bae_diagnostics::{LookupFailure, UiErrorCategory};
    use bae_local_cache::images::ImageCacheError;
    let category = |failure: RemoteImageFailure| {
        let url = "https://coverartarchive.org/release/release-1/front";
        ImportError::from(RemoteImageError::at(url, failure)).category()
    };
    let transport = |error: reqwest::Error| RemoteImageFailure::Transport {
        context: "Failed to fetch image",
        error,
    };
    let lookup_failed = |failure| UiErrorCategory::CatalogLookupFailed {
        catalog: "Cover Art Archive".to_string(),
        failure,
    };

    let answered = RemoteImageFailure::Status { status: 503, detail: "unavailable".to_string() };
    assert_eq!(category(answered), lookup_failed(LookupFailure::Provider { status: Some(503) }));
    let absent = RemoteImageFailure::NoImage { url: "https://example.com/front".to_string() };
    assert_eq!(category(absent), lookup_failed(LookupFailure::Provider { status: Some(404) }));
    let unreached = reqwest::Client::new()
        .get("http://127.0.0.1:1/cover.jpg")
        .send()
        .await
        .expect_err("nothing listens on port 1");
    assert_eq!(category(transport(unreached)), lookup_failed(LookupFailure::Network));
    let unbuilt =
        reqwest::Client::new().get("not a URL").build().expect_err("a relative URL does not build");
    assert_eq!(category(transport(unbuilt)), UiErrorCategory::Internal);
    let unusable =
        RemoteImageFailure::Unusable { detail: "Downloaded file is not a valid image".to_string() };
    assert_eq!(
        category(unusable),
        UiErrorCategory::CatalogAnswerUnreadable { catalog: "Cover Art Archive".to_string() }
    );
    let unfinished = ImageCacheError::Task(bae_util::task_failure::TaskFailed::Panicked(
        bae_util::task_failure::Bug::new("read the remote image cache", "the cache task fails"),
    ));
    assert_eq!(ImportError::from(unfinished).category(), UiErrorCategory::Internal);
}

/// A MusicBrainz timeout raised with `?` arrives at the terminal consumer as
/// a matchable `MusicBrainz(Timeout)`, so a retry policy can read the
/// retryability straight off the variant.
#[test]
fn musicbrainz_error_is_preserved_unflattened() {
    let err: ImportError = MusicBrainzError::Timeout.into();
    assert!(matches!(
        err,
        ImportError::Catalog(CatalogError::MusicBrainz(MusicBrainzError::Timeout))
    ));

    let err: ImportError = MusicBrainzError::Provider { status: Some(503), told_wait: None }.into();
    assert!(matches!(
        err,
        ImportError::Catalog(CatalogError::MusicBrainz(MusicBrainzError::Provider {
            status: Some(503),
            ..
        }))
    ));
}

/// A credit the library refuses shows the refusal's own line under an
/// import, as it does anywhere else.
#[test]
fn a_refused_credit_shows_its_own_line() {
    use bae_diagnostics::UiErrorCategory as C;
    use bae_records::{IdentityRefusal, IdentityWriteError};
    let refusal = IdentityRefusal::PersonGone("gone".to_string());
    let error = ImportError::from(IdentityWriteError::from(refusal));
    assert_eq!(error.category(), C::ChangedMeanwhile, "{error}");
}

/// A change of artists for a track row that another write took out of the draft
/// says that the draft changed meanwhile: it is not an import.
#[test]
fn a_change_to_a_gone_track_row_is_not_shown_as_an_import() {
    use bae_diagnostics::UiErrorCategory as C;
    let refusal = crate::candidate_standing::TrackEditRefusal::NotARow("row".into());
    let error = ImportError::from(refusal);
    assert_eq!(error.category(), C::ChangedMeanwhile, "{error}");
}

/// A cover pick refused because another cover or draft source took its place
/// says that the folder changed meanwhile: it is not an import.
#[test]
fn a_refused_cover_pick_is_not_shown_as_an_import() {
    use bae_diagnostics::UiErrorCategory as C;
    let refusal = crate::candidate_standing::CandidateStateRefusal::CoverChanged("hash".into());
    let error = ImportError::from(refusal);
    assert_eq!(error.category(), C::ChangedMeanwhile, "{error}");
}

/// A request whose candidate or watched folders changed under it says so,
/// a folder that overlaps a watched one says that, and a fill that names no
/// track is bae's own fault: none of them is an import.
#[test]
fn a_refused_request_is_not_shown_as_an_import() {
    use crate::candidate_standing::{CandidateStateRefusal, PreparationRefusal};
    use crate::watched_folder::WatchedFolderRefusal;
    use bae_diagnostics::UiErrorCategory as C;
    use std::path::PathBuf;
    let cases: [(ImportError, C); 6] = [
        (CandidateStateRefusal::Superseded("hash".into()).into(), C::ChangedMeanwhile),
        (
            CandidateStateRefusal::MetadataChanged { content_hash: "hash".into(), revision: 3 }
                .into(),
            C::ChangedMeanwhile,
        ),
        (PreparationRefusal::Imported("hash".into()).into(), C::ChangedMeanwhile),
        (WatchedFolderRefusal::NotWatched(PathBuf::from("/music")).into(), C::ChangedMeanwhile),
        (
            WatchedFolderRefusal::Overlap {
                folder: PathBuf::from("/music/a"),
                watched: PathBuf::from("/music"),
            }
            .into(),
            C::WatchedFolderOverlap,
        ),
        (crate::candidate_standing::TrackEditRefusal::NoTrackNamed.into(), C::Internal),
    ];
    for (error, expected) in cases {
        assert_eq!(error.category(), expected, "{error}");
    }
}

/// A Wikidata request that never got an answer is a provider failure,
/// as a MusicBrainz one is, not release data that could not be mapped.
#[test]
fn wikidata_error_is_a_provider_failure() {
    let err: ImportError = bae_catalogs::wikidata::WikidataError::Timeout.into();
    assert!(matches!(
        err,
        ImportError::Catalog(CatalogError::Wikidata(
            bae_catalogs::wikidata::WikidataError::Timeout
        ))
    ));
    assert_eq!(
        err.category(),
        bae_diagnostics::UiErrorCategory::CatalogLookupFailed {
            catalog: "Wikidata".to_string(),
            failure: bae_catalogs::LookupFailure::Timeout,
        }
    );
    assert_eq!(err.provider_failure(), Some(bae_catalogs::LookupFailure::Timeout));
}

/// A Discogs server error likewise survives the conversion so a retry
/// policy can distinguish it from a hard failure.
#[test]
fn discogs_error_is_preserved_unflattened() {
    let err: ImportError = bae_catalogs::discogs::client::DiscogsError::Provider {
        status: reqwest::StatusCode::SERVICE_UNAVAILABLE,
        told_wait: None,
    }
    .into();
    assert!(matches!(
        err,
        ImportError::Catalog(CatalogError::Discogs(
            bae_catalogs::discogs::client::DiscogsError::Provider {
                status: reqwest::StatusCode::SERVICE_UNAVAILABLE,
                ..
            }
        ))
    ));
}
#[test]
fn invalid_request_preserves_the_discogs_transport_cause() {
    let request_error = reqwest::Client::new().get("not a URL").build().unwrap_err();
    let error = super::ImportError::from(bae_catalogs::discogs::client::DiscogsError::Transport(
        request_error,
    ));
    assert!(error.to_string().contains("relative URL without a base"), "{error}");
    let bae_catalogs::Failure::Internal(failure) = error.failure("asking Discogs") else {
        panic!("a request bae could not build is its own failure");
    };
    assert!(failure.detail.contains("relative URL without a base"), "{}", failure.detail);
}

/// Only an error a provider answered with is a lookup that failed; one
/// bae met on its own side is not, however it happened on the way to a
/// lookup.
#[test]
fn only_a_provider_s_error_is_a_failed_lookup() {
    let refused: ImportError = bae_catalogs::musicbrainz::MusicBrainzError::Timeout.into();
    assert_eq!(refused.provider_failure(), Some(bae_catalogs::LookupFailure::Timeout));
    let local = ImportError::Internal {
        detail: "the release was stored and did not read back".to_string(),
    };
    assert_eq!(local.provider_failure(), None);
}

/// A lookup that never reached MusicBrainz names what failed underneath, the
/// DNS lookup, in the detail a surface shows, where reqwest's own text says
/// only that sending failed. The request's path and query stay out of it.
#[tokio::test]
async fn a_musicbrainz_network_failure_names_its_dns_cause_in_the_detail_a_surface_shows() {
    a_musicbrainz_lookup_names_its_cause(bae_util::http::Http::for_test(), "dns error").await;
}

/// The same for a refused connection. This is the one test of the cause that
/// opens a real connection, because only the operating system's refusal says
/// "tcp connect error"; on Windows it takes seconds, as Windows retries a
/// connection before it reports the refusal.
#[tokio::test]
async fn a_musicbrainz_network_failure_names_its_refused_connection_in_the_detail_a_surface_shows()
{
    a_musicbrainz_lookup_names_its_cause(
        bae_util::http::Http::for_test().serve_every_host("http://127.0.0.1:1".parse().unwrap()),
        "tcp connect error",
    )
    .await;
}

/// A MusicBrainz lookup over `http`, which reaches no answer, fails with a
/// detail that names `cause`.
async fn a_musicbrainz_lookup_names_its_cause(http: bae_util::http::Http, cause: &str) {
    let musicbrainz = bae_catalogs::musicbrainz::MusicBrainz::for_test(http);
    let error = musicbrainz
        .lookup_by_discid("disc-unreachable", bae_catalogs::rate_limiter::CallClass::REQUESTED)
        .await
        .expect_err("nothing answers there");
    assert!(matches!(error, MusicBrainzError::Network(_)), "{error}");
    let bae_diagnostics::UiError::Diagnostic { category, detail, .. } =
        ImportError::from(error).ui_error();
    assert_eq!(
        category,
        bae_diagnostics::UiErrorCategory::CatalogLookupFailed {
            catalog: "MusicBrainz".to_string(),
            failure: bae_catalogs::LookupFailure::Network,
        }
    );
    assert!(detail.contains(cause), "{detail}");
    assert!(!detail.contains("disc-unreachable"), "{detail}");
}

/// A request that never reached Discogs names what failed underneath in the
/// detail a surface shows, where reqwest's own text says only that sending
/// failed.
#[tokio::test]
async fn a_discogs_transport_failure_names_its_cause_in_the_detail_a_surface_shows() {
    let client = bae_catalogs::discogs::client::DiscogsClient::new(
        std::sync::Arc::new(bae_catalogs::discogs::client::Discogs::for_test(
            bae_util::http::Http::for_test(),
        )),
        "token".to_string(),
    );
    let error = client
        .get_release("510001", bae_catalogs::rate_limiter::CallClass::REQUESTED)
        .await
        .expect_err("no route takes the request");
    assert!(matches!(error, bae_catalogs::discogs::client::DiscogsError::Transport(_)), "{error}");
    let bae_diagnostics::UiError::Diagnostic { category, detail, .. } =
        ImportError::from(error).ui_error();
    assert_eq!(
        category,
        bae_diagnostics::UiErrorCategory::CatalogLookupFailed {
            catalog: "Discogs".to_string(),
            failure: bae_catalogs::LookupFailure::Network,
        }
    );
    assert!(detail.contains("dns error"), "{detail}");
}

/// An imaginary MusicBrainz release of two records, each with sides lettered
/// as printed: A and B, then C and D.
fn two_records() -> bae_catalogs::source_release::SourceRelease {
    let record = |sides: [&str; 2]| bae_catalogs::musicbrainz::MbMedium {
        discs: vec![],
        format: Some("Vinyl".to_string()),
        tracks: sides
            .iter()
            .map(|side| {
                bae_catalogs::test_releases::mb_printed_track(&format!("{side}1"), "Track Title")
            })
            .collect(),
    };
    let response = bae_catalogs::musicbrainz::MbReleaseResponse {
        media: vec![record(["A", "B"]), record(["C", "D"])],
        ..bae_catalogs::test_releases::mb_release("release-1", "group-1", "Album Title")
    };
    bae_catalogs::payloads::ReleasePayloads::for_test(
        bae_catalogs::records::LookupRef::new(
            bae_catalogs::catalog::LookupCatalog::MusicBrainz,
            "release-1",
        ),
        serde_json::to_string(&response).expect("the release serializes"),
        Vec::new(),
    )
    .extract()
    .expect("the release extracts")
}

/// A tie names the tied record's sides by their headings on the release,
/// lettered on from the record before it; a count refusal names both
/// counts.
#[tokio::test]
async fn a_reading_refusal_is_the_import_refusal_it_names() {
    use bae_catalogs::reading::ReadingRefusal;
    let (db, _temp) =
        bae_store::test_fixtures::empty_db(crate::test_fixtures::BASE_TEST_SCHEMA).await;
    let records = bae_records::test_fixtures::test_records(&db);
    let release = two_records();
    let tied = ImportError::of_reading_refusal(
        &records,
        &release,
        ReadingRefusal::Tied { mediums: vec![2] },
    )
    .await;
    let sided =
        |letter: &str| bae_types::mediums::SideHeading::Sided { side_letter: letter.to_owned() };
    assert!(
        matches!(&tied, ImportError::TiedMediums { sides } if *sides == [sided("C"), sided("D")]),
        "{tied:?}"
    );
    let counted = ImportError::of_reading_refusal(
        &records,
        &release,
        ReadingRefusal::TrackCount { folder: 2, release: 7 },
    )
    .await;
    assert!(
        matches!(counted, ImportError::MetadataTrackCount { folder_tracks: 2, release_tracks: 7 }),
        "{counted:?}"
    );
}
