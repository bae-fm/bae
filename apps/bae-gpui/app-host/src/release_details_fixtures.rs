//! The Details of a release that the app's tests give the fake core.

use bae_gpui_bae_kit::{
    BridgeCreditLine, BridgeCreditRole, BridgeCreditsSection, BridgeDetailsCredit,
    BridgeDetailsWork, BridgeNameLink, BridgePersonLink, BridgeReleaseDetails, BridgeReleaseHead,
    BridgeTermLabel, BridgeWorkPage, BridgeWorksHeading,
};

/// The Details of a release titled `title`, with `person` on the piano and one work.
pub fn details(title: &str, person: &str) -> BridgeReleaseDetails {
    let name = BridgeNameLink {
        name: person.into(),
        link: BridgePersonLink::Artist { id: "artist".into() },
        picture: None,
    };
    BridgeReleaseDetails {
        album_id: "album".into(),
        title: title.into(),
        artist_line: BridgeCreditLine { names: Vec::new() },
        cover: None,
        head: BridgeReleaseHead {
            year: Some(1992),
            edition: None,
            phone_edition: None,
            copy: None,
            audio: None,
            catalogs: None,
            discogs_page: None,
        },
        credit_sections: vec![
            BridgeCreditsSection::Musicians {
                credits: vec![BridgeDetailsCredit {
                    role: BridgeCreditRole {
                        role: BridgeTermLabel::Verbatim { text: "Piano".into() },
                        qualifiers: Vec::new(),
                    },
                    people: vec![name],
                    picture: None,
                    tracks: None,
                }],
            },
            BridgeCreditsSection::Works {
                heading: BridgeWorksHeading::Work,
                works: vec![BridgeDetailsWork {
                    work_id: "work".into(),
                    title: "Low Tide Suite".into(),
                    depth: 0,
                    page: BridgeWorkPage::Held { work_id: "work".into() },
                    composers: None,
                    tracks: None,
                }],
            },
        ],
    }
}
