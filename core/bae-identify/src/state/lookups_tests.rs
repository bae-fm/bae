//! Which of a run's lookups answer a question asked again.

use super::*;
use crate::state::{CatalogSearch, PressingLookup};
use bae_catalogs::servers::AskedServers;

const MB: LookupCatalog = LookupCatalog::MusicBrainz;
const DG: LookupCatalog = LookupCatalog::Discogs;

fn searched(artist: Option<&str>, source: LookupCatalog) -> CatalogSearch {
    CatalogSearch {
        artist: artist.map(str::to_string),
        providers: vec![ProviderLookup { source, state: LookupState::Done { results: vec![] } }],
    }
}

fn catalog_effect(source: LookupCatalog, number: &str, artist: Option<&str>) -> Effect {
    Effect::LookupCatalog {
        source,
        catalog: number.to_string(),
        artist: artist.map(str::to_string),
    }
}

#[test]
fn a_catalog_search_answers_the_number_however_spelled_and_under_the_artists_it_covers() {
    let lookups = RunLookups {
        catalogs: vec![CatalogLookup {
            value: "MR-2002".to_string(),
            searches: vec![searched(None, MB), searched(Some("Mara Quill"), DG)],
        }],
        ..RunLookups::default()
    };
    let asks_again = |source, number: &str, artist| {
        lookups.answer(&catalog_effect(source, number, artist)).is_none()
    };

    assert!(!asks_again(MB, "MR 2002", None));
    // A search naming no artist returned every artist's releases.
    assert!(!asks_again(MB, "MR-2002", Some("Mara Quill")));
    assert!(!asks_again(DG, "MR-2002", Some("mara quill")));
    // A search under one artist says nothing of another's releases.
    assert!(asks_again(DG, "MR-2002", Some("Ivo Brandt")));
    assert!(asks_again(DG, "MR-2002", None));
    assert!(asks_again(MB, "MR-2003", None));
}

#[test]
fn a_pressings_barcode_search_answers_the_barcode_on_its_catalog_alone() {
    let failure = LookupFailure::Network;
    let lookups = RunLookups {
        pressings: vec![PressingLookup {
            source: DG,
            key: PressingKey::Barcode { barcode: "0 36000 29145 2".to_string() },
            state: PressingState::Failed(failure.clone()),
        }],
        ..RunLookups::default()
    };
    let barcode = |source| Effect::LookupBarcode { source, barcode: "036000291452".to_string() };

    let Some(IdentifyEvent::BarcodeLookupAnswered { outcome, .. }) = lookups.answer(&barcode(DG))
    else {
        panic!("the pressing's search answers the barcode");
    };
    assert_eq!(outcome, Err(failure));
    assert!(lookups.answer(&barcode(MB)).is_none());
}

#[test]
fn a_run_of_other_servers_or_choices_asked_otherwise() {
    let lookups = RunLookups { servers: AskedServers::official(&[MB]), ..RunLookups::default() };
    let choices = LookupChoices::default();

    assert!(lookups.asked_the_same(AskedServers::official(&[MB]), &choices));
    assert!(!lookups.asked_the_same(AskedServers::official(&[MB, DG]), &choices));
    let left_out = LookupChoices { disc_id_excluded: true, ..LookupChoices::default() };
    assert!(!lookups.asked_the_same(AskedServers::official(&[MB]), &left_out));
}
