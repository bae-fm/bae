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
