use bae_bridge_import::BridgeCatalogFailure;
use bae_bridge_shared::BridgeLookupFailure;

use super::{strings, CatalogFailureWords, LookupFailureWords};
use crate::BridgeCatalog;

#[test]
fn a_failure_line_states_the_status_where_one_was_seen() {
    let strings = strings("en-US");
    let seen = BridgeLookupFailure::Provider { status: Some(503) };
    assert_eq!(seen.badge_line(&strings), "The metadata provider returned an error (503)");
    assert_eq!(
        seen.unread_document_line(&strings),
        "Failed to load release details: The metadata provider returned an error (503)"
    );
    let unseen = BridgeLookupFailure::Provider { status: None };
    assert!(!unseen.badge_line(&strings).contains("503"));
}

#[test]
fn a_catalog_line_names_the_catalog() {
    let strings = strings("en-US");
    let failure = BridgeCatalogFailure {
        source: BridgeCatalog::Discogs,
        failure: BridgeLookupFailure::Timeout,
    };
    assert_eq!(failure.line(&strings), "Discogs did not answer in time.");
}
