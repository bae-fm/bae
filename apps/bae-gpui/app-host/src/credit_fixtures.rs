//! The people a picker's tests find, and a credit field as a read finds it.

use bae_gpui_bae_kit::{
    BridgeArtistCredit, BridgeArtistField, BridgeArtistSearchResult, BridgeCatalogArtistMatch,
    BridgeCatalogPeopleState, BridgeCatalogPerson, BridgeCatalogSays, BridgeCredited,
    BridgeExistingPerson, BridgeLookupCatalog, BridgePeopleList, BridgePeopleListCount,
    BridgePeopleListRows, BridgePeopleStanding, BridgePersonAssignment, BridgePersonStanding,
    BridgeStandingCredit, BridgeSuggestedPerson,
};
use bae_gpui_fake_core::FakePeopleFixtures;

pub fn person(name: &str) -> BridgeExistingPerson {
    BridgeExistingPerson {
        person_id: name.to_lowercase().replace(' ', "-"),
        name: name.into(),
        sort_name: None,
        musicbrainz_artist_id: None,
        discogs_artist_id: None,
    }
}

/// A library person credited by their own name.
pub fn picked(name: &str) -> BridgeCredited {
    let artist = BridgePersonAssignment::Picked { artist: person(name), credit_name: None };
    BridgeCredited { artist, join: None }
}

/// A name credited as a new person.
pub fn typed(name: &str) -> BridgeCredited {
    let artist = BridgePersonAssignment::Credit { credit: credit_of(name) };
    BridgeCredited { artist, join: None }
}

fn credit_of(name: &str) -> BridgeArtistCredit {
    BridgeArtistCredit {
        name: name.into(),
        sort_name: None,
        musicbrainz_artist_id: None,
        discogs_artist_id: None,
        credited_as: None,
    }
}

/// The field of `credits`: a picked person is in the library and a named one is new, with no
/// library person suggested for them.
pub fn field_of(credits: &[BridgeCredited]) -> Option<BridgeArtistField> {
    let credits: Vec<_> = credits
        .iter()
        .map(|credited| {
            let standing = match credited.artist {
                BridgePersonAssignment::Picked { .. } => {
                    BridgePersonStanding::Library { image: None }
                }
                BridgePersonAssignment::Credit { .. } => {
                    BridgePersonStanding::New { suggested: None }
                }
            };
            BridgeStandingCredit { credited: credited.clone(), standing }
        })
        .collect();
    if credits.is_empty() {
        return None;
    }
    let new = credits
        .iter()
        .filter(|credit| matches!(credit.standing, BridgePersonStanding::New { .. }))
        .count() as u32;
    let standing = match new {
        0 => BridgePeopleStanding::Library,
        1 if credits.len() == 1 => BridgePeopleStanding::New,
        count => BridgePeopleStanding::SomeNew { count },
    };
    Some(BridgeArtistField { standing, credits })
}

/// The field of one new person typed as `name`, for whom the library suggests `suggested`.
pub fn suggesting(name: &str, suggested: &str) -> BridgeArtistField {
    let suggestion = BridgeSuggestedPerson { artist: person(suggested), image: None };
    let standing = BridgePersonStanding::New { suggested: Some(vec![suggestion]) };
    let credits = vec![BridgeStandingCredit { credited: typed(name), standing }];
    BridgeArtistField { standing: BridgePeopleStanding::New, credits }
}

/// The key of the library's search for `text` among the fake's lists.
pub fn search_list(text: &str) -> String {
    format!("{:?}", BridgePeopleList::ArtistSearch { text: text.into() })
}

/// The library people named `names`, as a search finds them.
pub fn found_people(names: &[&str]) -> Vec<BridgeArtistSearchResult> {
    names
        .iter()
        .map(|name| BridgeArtistSearchResult {
            artist: person(name),
            image: None,
            matched_other_name: None,
            says: None,
        })
        .collect()
}

/// The library's search for `text` finds the people named `names`.
pub fn library_finds(fixtures: &mut FakePeopleFixtures, text: &str, names: &[&str]) {
    let key = search_list(text);
    let rows = found_people(names);
    let total = rows.len() as u64;
    fixtures.lists.set(key.clone(), vec![Ok(BridgePeopleListRows::ArtistSearch { rows })]);
    fixtures.counts.set(key, vec![Ok(BridgePeopleListCount { rows: total, items: total })]);
}

/// What the catalogs answer for `name`: MusicBrainz's people named `names`, and the catalogs
/// bae could not reach.
pub fn catalogs_find(
    fixtures: &mut FakePeopleFixtures,
    name: &str,
    names: &[&str],
    unreachable: Option<Vec<BridgeLookupCatalog>>,
) {
    let answered = catalogs_answer(names, unreachable);
    fixtures.editor.catalog_people.set(name.into(), vec![Ok(answered)]);
}

/// The catalogs' answer of MusicBrainz's people named `names`, and the catalogs bae could not
/// reach.
pub fn catalogs_answer(
    names: &[&str],
    unreachable: Option<Vec<BridgeLookupCatalog>>,
) -> BridgeCatalogPeopleState {
    let people = names
        .iter()
        .map(|name| BridgeCatalogPerson {
            found: BridgeCatalogArtistMatch {
                record_id: name.to_lowercase().replace(' ', "-"),
                name: (*name).into(),
                says: BridgeCatalogSays::MusicBrainz {
                    disambiguation: None,
                    kind: None,
                    country: Some("NO".into()),
                    begin: None,
                    end: None,
                },
            },
            credit: credit_of(name),
        })
        .collect();
    BridgeCatalogPeopleState::Answered { people, unreachable, discogs_page: None }
}
