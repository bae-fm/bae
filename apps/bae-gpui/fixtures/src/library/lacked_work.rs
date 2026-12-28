//! The page of *Second Harbor*, a work by Odile Fen that the library lacks, as the lacked work
//! boards draw it.

use bae_gpui_bae_kit::{
    BridgeCreditRole, BridgeKeptLackedWork, BridgeLackedWork, BridgeLackedWorkContent,
    BridgeLackedWorkPart, BridgeLackedWorkWriter, BridgePersonLink, BridgeTermLabel,
    BridgeWorkPage,
};
use bae_gpui_fake_core::FakeLibrary;

use crate::{
    board_picture_bytes,
    main_window::{answer_library_picture, cover},
    people_picker::picture_of,
};

/// The writer whose picture the library keeps.
const PICTURED: &str = "Odile Fen";

/// Answer the read of the picture of the writer that [`kept`] names with one.
pub fn answer_pictures(library: &FakeLibrary) {
    answer_library_picture(library, &picture_of(PICTURED), board_picture_bytes(PICTURED));
}

/// The page of *Second Harbor* with `content`.
pub fn second_harbor(content: BridgeLackedWorkContent) -> BridgeLackedWork {
    BridgeLackedWork {
        title: "Second Harbor".into(),
        musicbrainz_url: "https://example.com/musicbrainz".parse().expect("a fixed address parses"),
        held_work_id: None,
        content,
    }
}

/// The work as the page shows it once bae keeps it.
pub fn kept() -> BridgeLackedWorkContent {
    let writer = |name: &str, role: &str, picture| BridgeLackedWorkWriter {
        name: name.into(),
        link: BridgePersonLink::Artist { id: name.into() },
        picture,
        role: BridgeCreditRole {
            role: BridgeTermLabel::Verbatim { text: role.into() },
            qualifiers: Vec::new(),
        },
    };
    let part = |title: &str| BridgeLackedWorkPart {
        page: BridgeWorkPage::Lacked { work_key: title.into() },
        title: title.into(),
        writers: Some(PICTURED.into()),
    };
    let work = BridgeKeptLackedWork {
        work_type: Some("Suite".into()),
        writers: vec![
            writer(PICTURED, "Composer", Some(cover(PICTURED))),
            writer("Tomas Brell", "Lyricist", None),
        ],
        parts: vec![part("I. Outbound"), part("II. Breakwater")],
    };
    BridgeLackedWorkContent::Kept { work }
}
