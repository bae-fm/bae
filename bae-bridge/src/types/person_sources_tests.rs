use super::*;
use bae_catalogs::artist_search::{CatalogArtistMatch, CatalogSays, CatalogSearchState};

fn found(record_id: &str) -> CatalogArtistMatch {
    CatalogArtistMatch {
        record_id: record_id.into(),
        name: "Juno Vale".into(),
        says: CatalogSays::Discogs { thumbnail: None },
    }
}

#[test]
fn a_search_selects_its_best_match() {
    let state = BridgeCatalogSearchState::from_core(CatalogSearchState::Found(vec![
        found("7d1c0e52"),
        found("3a9f21b0"),
    ]));
    let BridgeCatalogSearchState::Found { selected_record_id, .. } = state else {
        panic!("a search that found artists answers Found");
    };
    assert_eq!(selected_record_id.as_deref(), Some("7d1c0e52"));
}

#[test]
fn a_search_that_found_no_artist_selects_none() {
    let state = BridgeCatalogSearchState::from_core(CatalogSearchState::Found(Vec::new()));
    let BridgeCatalogSearchState::Found { selected_record_id, .. } = state else {
        panic!("a search that found no artist still answers Found");
    };
    assert_eq!(selected_record_id, None);
}
