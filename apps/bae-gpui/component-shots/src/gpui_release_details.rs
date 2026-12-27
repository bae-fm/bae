use std::rc::Rc;

use bae_gpui_album_page::GpuiReleaseDetails;
use bae_gpui_bae_kit::{
    strings::Strings, BridgeCatalog, BridgeCoveredTracks, BridgeCreditRole, BridgeCreditsSection,
    BridgeDetailsCredit, BridgeDetailsWork, BridgeImageRef, BridgeNameLink, BridgePeopleLine,
    BridgePersonLink, BridgeReleaseDetails, BridgeReleaseRecord, BridgeTermLabel, BridgeTrackRun,
    BridgeWorksHeading,
};
use bae_gpui_bae_kit_views::focus;
use bae_gpui_components::{Artwork, GpuiSheet, SheetLayout};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use gpui::{
    div, point, px, AnyElement, AnyWindowHandle, App, AppContext, ElementId, HeadlessAppContext,
    IntoElement, ParentElement, Styled, Window,
};

use crate::{
    gpui_album_header::release_head,
    scenes::{board_picture, component, ComponentDraw},
};

pub(super) const LINK_HOVERED: Scene<ComponentDraw> =
    component("gpui.component.release-details.a-link-under-the-pointer", |w, cx| {
        sheet(Row::Full, w, cx)
    });

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.release-details.resting", |w, cx| sheet(Row::Full, w, cx)),
    LINK_HOVERED,
    component("gpui.component.release-details.sections-left-out", |w, cx| {
        sheet(Row::SectionsLeftOut, w, cx)
    }),
    component("gpui.component.release-details.no-credits", |w, cx| sheet(Row::NoCredits, w, cx)),
];

/// The pointer rests on the last work's title.
pub(super) fn settle_hovered(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
) -> gpui::Result<()> {
    component_settle(cx, window)?;
    cx.update_window(window, |_, window, cx| {
        window.simulate_mouse_move(point(px(400.), px(530.)), cx);
    })
}

#[derive(Clone, Copy)]
enum Row {
    Full,
    SectionsLeftOut,
    NoCredits,
}

fn sheet(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let strings = cx.new(|_| BaeShotLook::COMPONENT.strings());
    let details = details(row);
    let done_focus = focus::kept_focus("done", window, cx);
    let mut picture = |_: ElementId,
                       image: Option<&BridgeImageRef>,
                       artwork: Artwork,
                       _: &Strings,
                       window: &mut Window,
                       cx: &mut App| {
        let picture = image.map(|image| {
            let name: &'static str = BOARD_PICTURES
                .into_iter()
                .find(|&name| name == image.id)
                .expect("the board has a picture of each image");
            board_picture(name, artwork.side, window, cx)
        });
        artwork.face(picture, None, cx)
    };
    let face = GpuiReleaseDetails {
        answer: Some(Ok(&details)),
        open_link: Rc::new(|_, _, _| {}),
        open_work: Rc::new(|_, _, _| {}),
        open_web_page: Rc::new(|_, _, _| {}),
        done: Rc::new(|_, _| {}),
        done_focus: &done_focus,
        theme,
    }
    .element(&mut picture, &strings, window, cx);
    let sheet = GpuiSheet {
        width: px(1100.),
        layout: SheetLayout::Fixed { height: px(780.), name: None },
        content: face,
        footer: None,
        theme,
        dimmed: false,
    };
    // The board's sheet stands 36pt under the top of its row.
    div()
        .size_full()
        .flex()
        .items_start()
        .pt(px(36.))
        .bg(theme.surfaces().elevated)
        .child(sheet)
        .into_any_element()
}

const BOARD_PICTURES: [&str; 6] = [
    "Low Tide Hours",
    "Juno Vale",
    "Tomas Reye",
    "Oren Lusk",
    "Northlight String Quartet",
    "Mara Quill",
];

fn picture(name: &str) -> BridgeImageRef {
    BridgeImageRef {
        id: name.into(),
        version: "1".into(),
        image_type: bae_gpui_bae_kit::BridgeLibraryImageType::Cover,
    }
}

fn person(name: &str) -> BridgeNameLink {
    BridgeNameLink {
        name: name.into(),
        link: BridgePersonLink::Artist { id: name.into() },
        picture: BOARD_PICTURES.contains(&name).then(|| picture(name)),
    }
}

fn credit(name: &str, role: &str, tracks: Option<&[u32]>) -> BridgeDetailsCredit {
    BridgeDetailsCredit {
        role: BridgeCreditRole {
            role: BridgeTermLabel::Verbatim { text: role.into() },
            qualifiers: Vec::new(),
        },
        people: vec![person(name)],
        picture: None,
        tracks: tracks.map(covered),
    }
}

/// The tracks `tracks`, each run of consecutive tracks as its two ends.
fn covered(tracks: &[u32]) -> BridgeCoveredTracks {
    if let [position] = tracks {
        return BridgeCoveredTracks::One { position: position.to_string() };
    }
    BridgeCoveredTracks::Runs {
        runs: tracks
            .chunk_by(|first, next| first + 1 == *next)
            .map(|run| BridgeTrackRun {
                first: run[0].to_string(),
                last: run[run.len() - 1].to_string(),
                count: run.len() as u32,
            })
            .collect(),
    }
}

fn work(title: &str, depth: u32, composers: &[&str], tracks: Option<u32>) -> BridgeDetailsWork {
    BridgeDetailsWork {
        work_id: title.into(),
        title: title.into(),
        depth,
        page_work_id: title.into(),
        composers: (!composers.is_empty()).then(|| BridgePeopleLine {
            people: composers.iter().map(|name| person(name)).collect(),
        }),
        tracks: tracks.map(|track| covered(&[track])),
    }
}

fn sections(row: Row) -> Vec<BridgeCreditsSection> {
    let musicians = |credits| BridgeCreditsSection::Musicians { credits };
    match row {
        Row::NoCredits => Vec::new(),
        Row::SectionsLeftOut => vec![
            musicians(vec![credit("Juno Vale", "Piano", None)]),
            BridgeCreditsSection::Production {
                credits: vec![credit("Ines Varga", "Producer", None)],
            },
        ],
        Row::Full => vec![
            musicians(vec![
                credit("Juno Vale", "Piano", None),
                credit("Tomas Reye", "Double bass", Some(&[1, 3, 4, 7, 9])),
                credit("Oren Lusk", "Drums", Some(&[1, 3, 7])),
                credit("Northlight String Quartet", "Strings", Some(&[4, 9, 10])),
            ]),
            BridgeCreditsSection::Works {
                heading: BridgeWorksHeading::Works,
                works: vec![
                    work("Low Tide Suite", 0, &["Ada Lindqvist"], None),
                    work("I. Ebb", 1, &[], Some(4)),
                    work("II. Slack Water", 1, &[], Some(5)),
                    work("III. Flood", 1, &[], Some(6)),
                    work("Brazen Estuary Waltz", 0, &["Ada Lindqvist"], Some(9)),
                    work("Tin Kestrel Transit", 0, &["Juno Vale", "Leo Brandt"], Some(10)),
                ],
            },
            BridgeCreditsSection::Production {
                credits: vec![
                    credit("Ines Varga", "Producer", None),
                    credit("Pell Marsh", "Engineer", None),
                    credit("Pell Marsh", "Mixer", Some(&[1, 2, 3, 4, 5, 6])),
                    credit("Ada Lindqvist", "Arranger", Some(&[2, 5])),
                    credit("Leo Brandt", "Mastering", None),
                ],
            },
            BridgeCreditsSection::Other {
                credits: vec![
                    credit("Ines Hart", "Liner notes", None),
                    credit("Mara Quill", "Photography", None),
                    credit("Ada Morrow", "Design", None),
                ],
            },
        ],
    }
}

fn details(row: Row) -> BridgeReleaseDetails {
    let mut head = release_head();
    if let Row::SectionsLeftOut = row {
        head.edition = None;
    } else {
        head.catalogs = Some(
            [
                BridgeCatalog::MusicBrainz,
                BridgeCatalog::Discogs,
                BridgeCatalog::AllMusic,
                BridgeCatalog::AppleMusic,
                BridgeCatalog::Bandcamp,
                BridgeCatalog::Deezer,
                BridgeCatalog::Genius,
                BridgeCatalog::MusikSammler,
                BridgeCatalog::RateYourMusic,
                BridgeCatalog::Spotify,
                BridgeCatalog::Wikidata,
            ]
            .into_iter()
            .map(|catalog| BridgeReleaseRecord {
                catalog,
                url: url::Url::parse("https://example.com").expect("a fixed address parses"),
            })
            .collect(),
        );
        head.discogs_page = Some(
            url::Url::parse("https://www.discogs.com/release/1").expect("a fixed address parses"),
        );
    }
    BridgeReleaseDetails {
        album_id: "album".into(),
        title: "Low Tide Hours".into(),
        artist_line: bae_gpui_bae_kit::BridgeCreditLine {
            names: vec![bae_gpui_bae_kit::BridgeCreditedName {
                name: "Mara Quill".into(),
                join: None,
                link: Some(BridgePersonLink::Artist { id: "mara".into() }),
            }],
        },
        cover: Some(picture("Low Tide Hours")),
        head,
        credit_sections: sections(row),
    }
}
