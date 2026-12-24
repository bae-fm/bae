use super::*;
use bae_diagnostics::LookupFailure;

fn lookup_failed(catalog: &str, failure: LookupFailure) -> UiErrorCategory {
    UiErrorCategory::CatalogLookupFailed { catalog: catalog.to_string(), failure }
}

#[test]
fn a_failed_musicbrainz_request_names_musicbrainz() {
    let error = CatalogError::from(crate::musicbrainz::MusicBrainzError::Timeout);
    assert_eq!(error.category(), lookup_failed("MusicBrainz", LookupFailure::Timeout));
}

#[test]
fn a_failed_discogs_request_names_discogs() {
    let error = CatalogError::from(crate::discogs::client::DiscogsError::Provider {
        status: reqwest::StatusCode::SERVICE_UNAVAILABLE,
        told_wait: None,
    });
    assert_eq!(
        error.category(),
        lookup_failed("Discogs", LookupFailure::Provider { status: Some(503) })
    );
}

#[test]
fn a_musicbrainz_error_answer_keeps_its_status() {
    let error = CatalogError::from(crate::musicbrainz::MusicBrainzError::Provider {
        status: Some(500),
        told_wait: None,
    });
    assert_eq!(
        error.category(),
        lookup_failed("MusicBrainz", LookupFailure::Provider { status: Some(500) })
    );
}

#[test]
fn a_release_musicbrainz_does_not_have_is_its_error_answer() {
    let error =
        CatalogError::from(crate::musicbrainz::MusicBrainzError::NotFound("release-1".to_string()));
    assert_eq!(
        error.category(),
        lookup_failed("MusicBrainz", LookupFailure::Provider { status: Some(404) })
    );
}

#[test]
fn a_release_discogs_does_not_have_is_its_error_answer() {
    let error = CatalogError::from(crate::discogs::client::DiscogsError::NotFound);
    assert_eq!(
        error.category(),
        lookup_failed("Discogs", LookupFailure::Provider { status: Some(404) })
    );
}

#[test]
fn a_key_discogs_refuses_is_its_error_answer() {
    let error = CatalogError::from(crate::discogs::client::DiscogsError::InvalidApiKey);
    assert_eq!(
        error.category(),
        lookup_failed("Discogs", LookupFailure::Provider { status: Some(401) })
    );
}

/// An answer from MusicBrainz that bae cannot read is no failed lookup.
#[test]
fn an_unreadable_musicbrainz_answer_is_unusable_data() {
    let error =
        CatalogError::from(crate::musicbrainz::MusicBrainzError::Other("bad json".to_string()));
    assert_eq!(error.category(), UiErrorCategory::ImportData);
}

/// The Cover Art Archive answers for a MusicBrainz release's pictures, and
/// its failure names the archive, not MusicBrainz.
#[tokio::test]
async fn a_failed_cover_art_archive_request_names_the_archive() {
    let unreached = bae_util::http::Http::for_test();
    let error = crate::remote_image::musicbrainz_gallery(&unreached, "release-1", None)
        .await
        .expect_err("no route takes the request");
    assert_eq!(error.category(), lookup_failed("Cover Art Archive", LookupFailure::Network));
}

/// A picture list that bae cannot read is no failed lookup: the archive
/// answered.
#[test]
fn an_unreadable_picture_list_is_unusable_data() {
    let error = CatalogError::CoverArtArchive(crate::remote_image::RemoteImageError::Unusable {
        detail: "Invalid Cover Art Archive gallery".to_string(),
    });
    assert_eq!(error.category(), UiErrorCategory::ImportData);
}
