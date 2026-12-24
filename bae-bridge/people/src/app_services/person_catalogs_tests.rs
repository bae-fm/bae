//! What a person's page says when asking the catalogs, or fetching a source's
//! picture, fails.

use super::*;
use bae_diagnostics::{LookupFailure, UiErrorCategory};

fn lookup_failed(catalog: &str, failure: LookupFailure) -> UiErrorCategory {
    UiErrorCategory::CatalogLookupFailed { catalog: catalog.to_string(), failure }
}

#[test]
fn a_musicbrainz_timeout_names_musicbrainz() {
    let error = PersonCatalogError::from(bae_catalogs::CatalogError::from(
        bae_catalogs::musicbrainz::MusicBrainzError::Timeout,
    ));
    assert_eq!(error.category(), lookup_failed("MusicBrainz", LookupFailure::Timeout));
}

#[test]
fn a_source_picture_its_service_does_not_give_names_the_service() {
    let error = PersonCatalogError::from(bae_local_cache::images::ImageCacheError::from(
        bae_catalogs::remote_image::RemoteImageError::no_image(
            "https://commons.wikimedia.org/wiki/Special:FilePath/Picture.jpg",
        ),
    ));
    assert_eq!(
        error.category(),
        lookup_failed("Wikimedia Commons", LookupFailure::Provider { status: Some(404) })
    );
}
