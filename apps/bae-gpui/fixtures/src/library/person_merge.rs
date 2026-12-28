//! The merge sheet of Mara's page: the people its field finds, and the preview of the merge with
//! the other spelling of her name.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeArtistSearchResult, BridgeImageRef, BridgeMergeCandidate, BridgeMergePerson,
    BridgeMergePreview, BridgeMergeSection, BridgeMergedPage, BridgePeopleListRows,
    BridgePersonHead, BridgePersonSectionKind,
};
use bae_gpui_fake_core::{merge_finder_key, FakeLibrary};

use super::people::{self, role_kind};
use crate::{main_window::cover, people_picker};

/// The person whose page the merge starts from.
const MARA: &str = "Mara Quill";

/// The other spelling of her name, which bae has no picture of.
const MARA_QUIL: &str = "Mara Quil";

/// Her band, the other person the field finds.
const QUARTET: &str = "Mara Quill Quartet";

/// The person `name` as the field finds them.
fn candidate(
    name: &str,
    image: Option<BridgeImageRef>,
    sections: Vec<BridgePersonSectionKind>,
) -> BridgeMergeCandidate {
    let artist = people_picker::person(name, name);
    let found = BridgeArtistSearchResult { artist, image, matched_other_name: None, says: None };
    BridgeMergeCandidate { found, sections }
}

/// Mara Quill and the spelling Mara Quil, and the page they become.
pub fn preview() -> BridgeMergePreview {
    let person = |name: &str, picture: Option<BridgeImageRef>, sections| BridgeMergePerson {
        head: BridgePersonHead {
            person_id: name.into(),
            name: name.into(),
            picture,
            also_known_as: None,
            linked: Vec::new(),
            unlinked: Vec::new(),
        },
        sections,
    };
    let section = |kind, count| BridgeMergeSection { kind, count };
    let (albums, works) = (BridgePersonSectionKind::Albums, BridgePersonSectionKind::Works);
    BridgeMergePreview {
        first: person(
            MARA,
            Some(cover(MARA)),
            vec![
                section(albums.clone(), 24),
                section(works.clone(), 31),
                section(role_kind("Guitar"), 14),
            ],
        ),
        second: person(
            MARA_QUIL,
            None,
            vec![section(role_kind("Guitar"), 1), section(role_kind("Producer"), 1)],
        ),
        merged: BridgeMergedPage {
            picture: Some(cover(MARA)),
            sections: vec![
                section(albums, 24),
                section(works, 31),
                section(role_kind("Guitar"), 15),
                section(role_kind("Producer"), 1),
            ],
        },
    }
}

/// The library of the people boards with Mara's page as the merge boards draw it, whose merge
/// sheet finds two people for `Mara` and previews the merge with Mara Quil.
pub fn library() -> FakeLibrary {
    let mut library = people::library(&people::mara_behind_merge());
    let fixtures = Arc::get_mut(&mut library.people).expect("nothing else has the fixtures");
    let found = vec![
        candidate(MARA_QUIL, None, vec![role_kind("Guitar"), role_kind("Producer")]),
        candidate(QUARTET, Some(cover(QUARTET)), vec![BridgePersonSectionKind::Albums]),
    ];
    for (text, rows) in [("", Vec::new()), ("Mara", found)] {
        let rows = BridgePeopleListRows::PersonMerge { rows };
        fixtures.lists.set(merge_finder_key(MARA, text), vec![Ok(rows)]);
    }
    let pair = (MARA.into(), MARA_QUIL.into());
    fixtures.editor.preview.set(pair, vec![Ok(Some(preview()))]);
    library
}
