//! The people that the artist field's dropdown credits, suggests and finds, as its boards draw
//! them.

use bae_gpui_bae_kit::{
    BridgeArtistCredit, BridgeArtistField, BridgeArtistSearchResult, BridgeCatalogArtistMatch,
    BridgeCatalogPeopleState, BridgeCatalogPerson, BridgeCatalogSays, BridgeCredited, BridgeError,
    BridgeErrorCategory, BridgeExistingPerson, BridgeImageRef, BridgeLibraryImageType,
    BridgeLookupCatalog, BridgePeopleList, BridgePeopleListCount, BridgePeopleListRows,
    BridgePeopleStanding, BridgePersonAssignment, BridgePersonStanding, BridgeStandingCredit,
    BridgeSuggestedPerson,
};
use bae_gpui_fake_core::FakePeopleFixtures;

use crate::{album::editor, stand_in_picture_bytes};

/// What the boards type into the dropdown's search.
pub const TYPED: &str = "Mara";

/// The library people whose pictures the dropdown's boards draw.
pub const PICTURED: [&str; 3] = ["Mara Quill", "Mara Quill Quartet", "Juno Vale"];

/// What the catalogs answer for the typed name.
#[derive(Clone, Copy)]
pub enum Catalogs {
    Answering,
    Busy,
    Answered,
    OutOfReach,
    Failed,
}

pub(crate) fn person(name: &str, id: &str) -> BridgeExistingPerson {
    BridgeExistingPerson {
        person_id: id.into(),
        name: name.into(),
        sort_name: None,
        musicbrainz_artist_id: None,
        discogs_artist_id: None,
    }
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

/// A credit of `name`, which adds a person when `new`, with the library people `suggested`
/// for it. A library person has the board's picture of their name.
pub fn standing_credit(
    name: &str,
    new: bool,
    suggested: Option<Vec<BridgeSuggestedPerson>>,
) -> BridgeStandingCredit {
    if !new {
        let standing = BridgePersonStanding::Library { image: Some(picture_of(name)) };
        return editor::credit(name, standing);
    }
    let artist = BridgePersonAssignment::Credit { credit: credit_of(name) };
    let standing = BridgePersonStanding::New { suggested };
    BridgeStandingCredit { credited: BridgeCredited { artist, join: None }, standing }
}

/// The two library people who go by a new credit's name, one of them with no picture.
pub fn suggestions() -> Vec<BridgeSuggestedPerson> {
    vec![
        BridgeSuggestedPerson {
            artist: person("Juno Vale", "juno-vale"),
            image: Some(picture_of("Juno Vale")),
        },
        BridgeSuggestedPerson { artist: person("Juno Vale", "juno-vale-unpictured"), image: None },
    ]
}

/// The field of `credits` as a read finds it.
pub fn field(credits: Vec<BridgeStandingCredit>) -> BridgeArtistField {
    let new = credits
        .iter()
        .filter(|credit| matches!(credit.standing, BridgePersonStanding::New { .. }))
        .count() as u32;
    let standing = match new {
        0 => BridgePeopleStanding::Library,
        1 if credits.len() == 1 => BridgePeopleStanding::New,
        count => BridgePeopleStanding::SomeNew { count },
    };
    BridgeArtistField { standing, credits }
}

/// The library picture of the person `name`, which the board has under that name.
pub fn picture_of(name: &str) -> BridgeImageRef {
    BridgeImageRef {
        id: name.into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::PersonPicture,
    }
}

fn found(
    name: &str,
    matched: Option<&str>,
    says: Option<BridgeCatalogSays>,
) -> BridgeArtistSearchResult {
    BridgeArtistSearchResult {
        artist: person(name, name),
        image: Some(picture_of(name)),
        matched_other_name: matched.map(Into::into),
        says,
    }
}

fn musicbrainz(
    disambiguation: &str,
    country: &str,
    begin: &str,
    end: Option<&str>,
) -> BridgeCatalogSays {
    BridgeCatalogSays::MusicBrainz {
        disambiguation: Some(disambiguation.into()),
        kind: None,
        country: Some(country.into()),
        begin: Some(begin.into()),
        end: end.map(Into::into),
    }
}

fn cataloged(name: &str, says: BridgeCatalogSays) -> BridgeCatalogPerson {
    BridgeCatalogPerson {
        found: BridgeCatalogArtistMatch { record_id: name.into(), name: name.into(), says },
        credit: credit_of(name),
    }
}

/// What the fake library and catalogs of `fixtures` answer a search for [`TYPED`] with.
pub fn answer_search(fixtures: &mut FakePeopleFixtures, catalogs: Catalogs) {
    let key = format!("{:?}", BridgePeopleList::ArtistSearch { text: TYPED.into() });
    let rows = vec![
        found("Mara Quill", Some("Mara Quil"), None),
        found(
            "Mara Quill Quartet",
            None,
            Some(musicbrainz("jazz quartet", "NO", "2004", Some("2015"))),
        ),
    ];
    let total = rows.len() as u64;
    fixtures.lists.set(key.clone(), vec![Ok(BridgePeopleListRows::ArtistSearch { rows })]);
    fixtures.counts.set(key, vec![Ok(BridgePeopleListCount { rows: total, items: total })]);

    let thumbnail = "https://example.invalid/mara-quinn".to_owned();
    fixtures
        .editor
        .picture_bytes
        .set(thumbnail.clone(), vec![Ok(stand_in_picture_bytes("Mara Quinn"))]);
    let answer = match catalogs {
        Catalogs::Answering => Ok(BridgeCatalogPeopleState::Searching { musicbrainz_busy: false }),
        Catalogs::Busy => Ok(BridgeCatalogPeopleState::Searching { musicbrainz_busy: true }),
        Catalogs::Answered => Ok(BridgeCatalogPeopleState::Answered {
            people: vec![
                cataloged("Mara Quell", musicbrainz("singer-songwriter", "CA", "1990", None)),
                cataloged("Mara Quinn", BridgeCatalogSays::Discogs { thumbnail: Some(thumbnail) }),
            ],
            unreachable: None,
            discogs_page: Some(
                "https://www.discogs.com/search/?q=Mara&type=artist"
                    .parse()
                    .expect("a valid address"),
            ),
        }),
        Catalogs::OutOfReach => Ok(BridgeCatalogPeopleState::Answered {
            people: Vec::new(),
            unreachable: Some(vec![BridgeLookupCatalog::MusicBrainz, BridgeLookupCatalog::Discogs]),
            discogs_page: None,
        }),
        Catalogs::Failed => {
            Err(BridgeError::diagnostic(BridgeErrorCategory::Database, "disk I/O error"))
        }
    };
    fixtures.editor.catalog_people.set(TYPED.into(), vec![answer]);
}
