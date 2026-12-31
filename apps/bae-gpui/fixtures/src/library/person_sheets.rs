//! The editor of a person of the people boards, with its source menus, its Link sheet and its
//! pictures sheet, as their boards draw them.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeCatalogSearchState, BridgeLinkedSourceMenus, BridgeLinksMenu, BridgeLinksMenuRow,
    BridgeLinksRowState, BridgeLookupCatalog, BridgePersonEditText, BridgePersonSource,
    BridgePersonSourceMenus, BridgeTextMenu, BridgeTextMenuRow, BridgeTextRowState,
};
use bae_gpui_fake_core::FakeLibrary;

use super::people::{self, Person, DISCOGS_PAGE};
use crate::{
    board_picture_bytes,
    main_window::answer_library_picture,
    person_reads::{
        catalog_artist, edit_text, found_artists, kept_list, EditorReads, PicturesSample, SAMPLE,
    },
};

const SWEDISH_BIO: &str = "Juno Vale är en sångerska och pianist som skriver långsamma, nära \
sånger för röst och piano.";

/// The record of the artist the Link sheet links: the first MusicBrainz lists.
const PICKED_RECORD: &str = "7d1c0e52";

/// What the sources have answered the menus of the editor's fields.
#[derive(Clone, Copy, PartialEq)]
pub enum MenuAnswers {
    Answered,
    Asking,
    MusicBrainzBusy,
    Offline,
}

/// What the Link sheet's search has heard from MusicBrainz.
#[derive(Clone, Copy, PartialEq)]
pub enum SearchAnswer {
    Found,
    MusicBrainzBusy,
}

/// One state of a person's editor and its sheets.
#[derive(Clone, Copy)]
pub struct EditorBoard {
    pub menus: MenuAnswers,
    pub search: SearchAnswer,
    pub pictures: PicturesSample,
    /// Whether the last of the kept pictures is one the person adds from a file in the scene,
    /// so the editor opens without it.
    pub adds_picture: bool,
}

/// The editor as its board draws it: two kept pictures, and each source answered.
pub const EDITOR: EditorBoard = EditorBoard {
    menus: MenuAnswers::Answered,
    search: SearchAnswer::Found,
    pictures: SAMPLE,
    adds_picture: false,
};

/// The library of the people boards, in which `person` has a page whose editor is in the state
/// `board`.
pub fn library(person: &Person, board: EditorBoard) -> FakeLibrary {
    let mut library = people::library(person);
    let fixtures = Arc::get_mut(&mut library.people).expect("nothing else has the fixtures");
    let head = people::head(person);
    let id = head.person_id.clone();
    let (mut kept, images) = board.pictures.set(&id, person.name, &mut fixtures.editor);
    if board.adds_picture {
        kept.pictures.pop();
        kept = kept_list(kept.pictures);
        let added = PicturesSample::kept_id(board.pictures.kept);
        let file = board_picture_bytes(person.name);
        fixtures.editor.keep_picture.set((id.clone(), file), vec![Ok(added)]);
    }
    let text = |language, bio| BridgePersonEditText {
        links_source: Some(BridgePersonSource::Discogs),
        links: person.web_links(),
        discogs_page: Some(DISCOGS_PAGE.parse().expect("a valid address")),
        ..edit_text(language, bio)
    };
    let reads = EditorReads {
        head: head.clone(),
        pictures: kept,
        english: text("en", person.bio()),
        swedish: text("sv", SWEDISH_BIO),
        search: search(board.search),
    };
    reads.set(fixtures);
    fixtures.editor.menus.set((id.clone(), None), vec![Ok(menus(board.menus))]);
    let link = (id, BridgeLookupCatalog::MusicBrainz, PICKED_RECORD.into());
    fixtures.editor.link_record.set(link, vec![Ok(head)]);
    for (image, bytes) in images {
        answer_library_picture(&library, &image, bytes);
    }
    library
}

/// The artists MusicBrainz lists under Juno's name.
fn search(answer: SearchAnswer) -> BridgeCatalogSearchState {
    match answer {
        SearchAnswer::MusicBrainzBusy => {
            BridgeCatalogSearchState::Searching { musicbrainz_busy: true }
        }
        SearchAnswer::Found => found_artists(vec![
            catalog_artist(PICKED_RECORD, "Juno Vale", "Norwegian singer and pianist, born 1974"),
            catalog_artist("3a9f21b0", "Juno Vale", "Drummer from Leeds"),
            catalog_artist("c48e7d11", "Juno Vale & the Low Hours", "Band, 2012 to 2016"),
        ]),
    }
}

/// The menus of the name, the bio and the links of Juno's editor.
fn menus(answers: MenuAnswers) -> BridgePersonSourceMenus {
    use BridgePersonSource::{Discogs, MusicBrainz, Wikipedia};
    const SOURCES: &[BridgePersonSource] = &[Wikipedia, Discogs, MusicBrainz];
    const BIO_SOURCES: &[BridgePersonSource] = &[Wikipedia, Discogs];
    let offline = answers == MenuAnswers::Offline;
    let unreachable = |sources: &[BridgePersonSource]| offline.then(|| sources.to_vec());
    let busy = answers == MenuAnswers::MusicBrainzBusy;
    // Offline no source has a row, and until each answers, each row asks.
    let asked = |sources: &'static [BridgePersonSource]| if offline { &[] } else { sources };
    let answered = answers == MenuAnswers::Answered;
    let text = |sources: &'static [BridgePersonSource], values: &[Option<&str>]| BridgeTextMenu {
        rows: asked(sources)
            .iter()
            .zip(values)
            .map(|(&source, value)| BridgeTextMenuRow {
                source,
                state: match value {
                    _ if !answered => BridgeTextRowState::Asking,
                    Some(value) => BridgeTextRowState::Gives { value: (*value).into() },
                    None => BridgeTextRowState::Nothing,
                },
            })
            .collect(),
        unreachable: unreachable(sources),
        musicbrainz_busy: busy,
        discogs_page: answered.then(|| DISCOGS_PAGE.parse().expect("a valid address")),
    };
    let links = BridgeLinksMenu {
        rows: asked(SOURCES)
            .iter()
            .map(|&source| BridgeLinksMenuRow {
                source,
                state: match source {
                    _ if !answered => BridgeLinksRowState::Asking,
                    Wikipedia => BridgeLinksRowState::Gives {
                        value: vec!["https://example.com/wiki".into()],
                    },
                    _ => BridgeLinksRowState::Nothing,
                },
            })
            .collect(),
        unreachable: unreachable(SOURCES),
        musicbrainz_busy: busy,
        discogs_page: None,
    };
    let menus = BridgeLinkedSourceMenus {
        name: text(SOURCES, &[None, Some("Juno Vale"), Some("Juno Vale")]),
        bio: text(
            BIO_SOURCES,
            &[
                Some(
                    "Juno Vale is a singer and pianist from Bergen who writes slow, close songs \
                     for voice and piano. Her fourth record came out in 2009.",
                ),
                Some("Singer and pianist from Bergen. Records for Northlight Recordings."),
            ],
        ),
        links,
    };
    BridgePersonSourceMenus::Linked { menus }
}
