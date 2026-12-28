//! The page of *Lantern Year*, an album by Odile Fen that the library lacks, as the lacked album
//! boards draw it.

use bae_gpui_bae_kit::{
    BridgeCatalog, BridgeCreditLine, BridgeCreditedName, BridgeCreditsSection, BridgeDurationClock,
    BridgeKeptLackedAlbum, BridgeLackedAlbum, BridgeLackedAlbumContent, BridgeLackedTrack,
    BridgeLackedTrackGroup, BridgePersonLink, BridgeReleaseRecord, BridgeWorksHeading,
};
use bae_gpui_fake_core::FakeLibrary;

use crate::{
    album::details::{credit, work, PICTURED},
    board_picture_bytes,
    main_window::{answer_library_picture, cover},
    people_picker::picture_of,
};

/// Answer the reads of the pictures of the people that [`kept`] credits.
pub fn answer_pictures(library: &FakeLibrary) {
    for name in PICTURED {
        answer_library_picture(library, &picture_of(name), board_picture_bytes(name));
    }
}

/// The page of *Lantern Year* with `content`.
pub fn lantern_year(content: BridgeLackedAlbumContent) -> BridgeLackedAlbum {
    let record = |catalog, address: &str| BridgeReleaseRecord {
        catalog,
        url: address.parse().expect("a fixed address parses"),
    };
    let musicbrainz = record(BridgeCatalog::MusicBrainz, "https://example.com/musicbrainz");
    // bae reads the release's records with it, and until then has the listing's alone.
    let catalogs = match content {
        BridgeLackedAlbumContent::Kept { .. } => {
            vec![musicbrainz, record(BridgeCatalog::Discogs, "https://example.com/discogs/284731")]
        }
        BridgeLackedAlbumContent::Fetching { .. } | BridgeLackedAlbumContent::Unread { .. } => {
            vec![musicbrainz]
        }
    };
    BridgeLackedAlbum {
        catalogs,
        title: "Lantern Year".into(),
        year: Some(1968),
        cover_url: Some("Lantern Year".into()),
        held_album_id: None,
        content,
    }
}

/// The release as the page shows it once bae keeps it.
pub fn kept() -> BridgeLackedAlbumContent {
    let tracks = [
        ("Paper Weather", 3, 58),
        ("Second Harbor", 4, 41),
        ("Lantern Year", 5, 12),
        ("Salt Road", 3, 27),
        ("Low Fires", 4, 5),
        ("The Borrowed Van", 2, 52),
        ("Ferry Lights", 4, 33),
        ("Winter Radio", 3, 49),
        ("Slow Orchard", 6, 10),
    ];
    let tracks = tracks
        .into_iter()
        .zip(1..)
        .map(|((title, minutes, seconds), position): (_, u32)| BridgeLackedTrack {
            position: position.to_string(),
            title: title.into(),
            artist_line: None,
            duration: Some(BridgeDurationClock { negative: false, hours: None, minutes, seconds }),
        })
        .collect();
    let mut odile = credit("Odile Fen", "Vocals and pedal steel", None);
    // Her picture is the one her page shows.
    odile.people[0].picture = Some(cover("Odile Fen"));
    let album = BridgeKeptLackedAlbum {
        artist_line: BridgeCreditLine {
            names: vec![BridgeCreditedName {
                name: "Odile Fen".into(),
                join: None,
                link: Some(BridgePersonLink::Artist { id: "Odile Fen".into() }),
            }],
        },
        discogs_page: None,
        track_groups: vec![BridgeLackedTrackGroup {
            heading: None,
            tracks,
            second_column_start: Some(5),
        }],
        sections: vec![
            BridgeCreditsSection::Musicians {
                credits: vec![
                    odile,
                    credit("Juno Vale", "Piano", Some(&[2, 7])),
                    credit("Tomas Reye", "Double bass", None),
                ],
            },
            BridgeCreditsSection::Works {
                heading: BridgeWorksHeading::Works,
                works: vec![
                    work("Paper Weather", 0, &["Odile Fen"], Some(1)),
                    work("Second Harbor", 0, &["Odile Fen"], Some(2)),
                ],
            },
            BridgeCreditsSection::Production {
                credits: vec![
                    credit("Ines Varga", "Producer", None),
                    credit("Pell Marsh", "Engineer", None),
                ],
            },
        ],
    };
    BridgeLackedAlbumContent::Kept { album }
}
