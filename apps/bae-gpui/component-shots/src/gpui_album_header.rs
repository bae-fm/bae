use std::{rc::Rc, time::Duration};

use bae_gpui_album_page::{AlbumPageActions, GpuiAlbumHeader, GpuiAlbumMenu, HeaderUnder};
use bae_gpui_bae_kit::{
    strings::Strings, BridgeAlbumHeadDetail, BridgeAlbumRating, BridgeAudioFormat, BridgeCopyLine,
    BridgeCreditLine, BridgeCreditedName, BridgeDurationUnits, BridgeEditionLabel, BridgeFactLine,
    BridgeFactTerm, BridgeHearter, BridgeOtherDevice, BridgePersonLink, BridgeRater,
    BridgeReleaseChoice, BridgeReleaseHead, BridgeReleaseName, BridgeReleasePlayability,
    BridgeSourceAudioDescriptor, BridgeSourceAudioLayout, BridgeSourceAudioSummary, BridgeStars,
    BridgeTermLabel,
};
use bae_gpui_bae_kit_views::MenuKind;
use bae_gpui_fake_core::fake_album_page;
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use gpui::{
    div, point, px, AnyElement, AnyWindowHandle, App, AppContext, Entity, HeadlessAppContext,
    ParentElement, Pixels, Point, Styled, Window,
};

use crate::{
    gpui_menu::{face, item},
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};

pub(super) const UNPLAYABLE_HOVERED: Scene<ComponentDraw> =
    component("gpui.component.album-header.unplayable-hovered", |w, cx| {
        // The board's row leaves room under the header for the help tag.
        let header = page_header(Row { unplayable: true, ..Row::RESTING }, w, cx);
        preview(div().w_full().pb(px(28.)).child(header))
    });

pub(super) const SCENES: [Scene<ComponentDraw>; 10] = [
    component("gpui.component.album-header.resting", |w, cx| header(Row::RESTING, w, cx)),
    component("gpui.component.album-header.two-releases", |w, cx| {
        header(Row { releases: &["CD", "LP"], ..Row::RESTING }, w, cx)
    }),
    component("gpui.component.album-header.unplayable", |w, cx| {
        header(Row { unplayable: true, ..Row::RESTING }, w, cx)
    }),
    UNPLAYABLE_HOVERED,
    component("gpui.component.album-header.rated", |w, cx| {
        header(Row { rating: Rating::Stars, ..Row::RESTING }, w, cx)
    }),
    component("gpui.component.album-header.heart-system", |w, cx| {
        header(Row { rating: Rating::Heart, ..Row::RESTING }, w, cx)
    }),
    component("gpui.component.album-header.none-system", |w, cx| {
        header(Row { rating: Rating::Hidden, ..Row::RESTING }, w, cx)
    }),
    component("gpui.component.album-header.options-open", options_open),
    component("gpui.component.album-header.no-year", |w, cx| {
        header(Row { year: None, ..Row::RESTING }, w, cx)
    }),
    component("gpui.component.album-header.details-head", details_head),
];

/// The pointer rests on the words that stand where Play would until their help
/// tag shows.
pub(super) fn settle_hovered(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
) -> gpui::Result<()> {
    settle_pointed_at(cx, window, point(px(9.), px(99.)))
}

/// The pointer rests at `at` until the help tag there shows.
pub(super) fn settle_pointed_at(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
    at: Point<Pixels>,
) -> gpui::Result<()> {
    component_settle(cx, window)?;
    cx.update_window(window, |_, window, cx| {
        window.simulate_mouse_move(at, cx);
    })?;
    cx.advance_clock(Duration::from_secs(1));
    cx.run_until_parked();
    Ok(())
}

#[derive(Clone, Copy)]
pub(super) struct Row {
    pub(super) releases: &'static [&'static str],
    /// The release that holds the current track, which the release picker marks.
    pub(super) current_release: Option<&'static str>,
    pub(super) unplayable: bool,
    pub(super) rating: Rating,
    pub(super) year: Option<i32>,
}

impl Row {
    pub(super) const RESTING: Self = Self {
        releases: &["CD"],
        current_release: None,
        unplayable: false,
        rating: Rating::Unrated,
        year: Some(1992),
    };
}

#[derive(Clone, Copy)]
pub(super) enum Rating {
    Unrated,
    Stars,
    Heart,
    /// Four stars of the person's, with no one else's rating.
    MyStars,
    /// The person's heart, with no one else's.
    MyHeart,
    Hidden,
}

impl Rating {
    fn bridge(self) -> BridgeAlbumRating {
        let ana = "Ana".to_owned();
        match self {
            Self::Unrated => BridgeAlbumRating::Stars { mine: None, raters: None },
            Self::Stars => BridgeAlbumRating::Stars {
                mine: Some(BridgeStars::Four),
                raters: Some(vec![
                    BridgeRater::You,
                    BridgeRater::Member { name: ana, stars: BridgeStars::Five },
                ]),
            },
            Self::Heart => BridgeAlbumRating::Heart {
                hearted: true,
                hearters: Some(vec![BridgeHearter::You, BridgeHearter::Member { name: ana }]),
            },
            Self::MyStars => {
                BridgeAlbumRating::Stars { mine: Some(BridgeStars::Four), raters: None }
            }
            Self::MyHeart => BridgeAlbumRating::Heart { hearted: true, hearters: None },
            Self::Hidden => BridgeAlbumRating::Hidden,
        }
    }
}

pub(super) fn strings(window: &mut Window, cx: &mut App) -> Entity<Strings> {
    window
        .use_keyed_state("strings", cx, |_, cx| cx.new(|_| BaeShotLook::COMPONENT.strings()))
        .read(cx)
        .clone()
}

fn artists() -> BridgeCreditLine {
    BridgeCreditLine {
        names: vec![BridgeCreditedName {
            name: "Mara Quill".into(),
            join: None,
            link: Some(BridgePersonLink::Artist { id: "mara".into() }),
        }],
    }
}

pub(super) fn page_header(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let mut page = fake_album_page("album", "CD");
    page.choices.releases = row
        .releases
        .iter()
        .map(|&name| BridgeReleaseChoice {
            id: name.into(),
            name: BridgeReleaseName::Named { name: name.into() },
            holds_current_track: row.current_release == Some(name),
        })
        .collect();
    page.choices.shows_release_choices = row.releases.len() > 1;
    if row.unplayable {
        let device = BridgeOtherDevice::Active { name: "Ana’s Mac".into() };
        page.release.playability = BridgeReleasePlayability::OnOtherDevice { device };
    }
    let action = || -> bae_gpui_bae_kit_views::WindowAction { Rc::new(|_, _| {}) };
    let menu = GpuiAlbumMenu {
        offers_set_as_primary: false,
        rating: row.rating.bridge(),
        rate: Rc::new(|_, _, _| {}),
        set_hearted: Rc::new(|_, _, _| {}),
        shuffle: action(),
        play_next: action(),
        add_to_queue: action(),
        edit: action(),
        manage_storage: action(),
        export: action(),
        save_as: action(),
        set_as_primary: action(),
        delete_release: action(),
        delete_album: action(),
    };
    let actions = AlbumPageActions {
        release: &page.release,
        choices: &page.choices,
        head_detail: BridgeAlbumHeadDetail::Less,
        select_release: Rc::new(|_, _, _| {}),
        play: action(),
        show_details: action(),
        menu,
        stack: stack(window, cx),
    };
    let strings = strings(window, cx);
    GpuiAlbumHeader {
        title: "Low Tide Hours",
        artists: &artists(),
        year: row.year,
        open_artist: Rc::new(|_, _, _| {}),
        under: HeaderUnder::Page(Box::new(actions)),
    }
    .element(BaeShotLook::COMPONENT.theme(), &strings, window, cx)
}

fn header(row: Row, window: &mut Window, cx: &mut App) -> AnyElement {
    let header = page_header(row, window, cx);
    preview(div().w_full().child(header))
}

/// The header with the board's sample menu open under its ⋯.
fn options_open(window: &mut Window, cx: &mut App) -> AnyElement {
    let header = page_header(Row::RESTING, window, cx);
    let entries = vec![
        item("Edit…"),
        item("Change cover…"),
        item("Storage…"),
        bae_gpui_bae_kit_views::MenuEntry::Divider,
        item("Delete album…"),
    ];
    let menu = face(entries, Some(0), MenuKind::Menu, cx);
    preview(
        div()
            .relative()
            .w_full()
            .h(px(300.))
            .child(header)
            .child(div().absolute().left(px(19.)).top(px(106.)).child(menu)),
    )
}

/// The head the Details sheet draws: with the release's lines and no buttons.
fn details_head(window: &mut Window, cx: &mut App) -> AnyElement {
    let head = release_head();
    let strings = strings(window, cx);
    let header = GpuiAlbumHeader {
        title: "Low Tide Hours",
        artists: &artists(),
        year: Some(1992),
        open_artist: Rc::new(|_, _, _| {}),
        under: HeaderUnder::Details(&head),
    }
    .element(BaeShotLook::COMPONENT.theme(), &strings, window, cx);
    preview(div().w_full().child(header))
}

/// The release the board's Details head shows.
pub(super) fn release_head() -> BridgeReleaseHead {
    let separator = || BridgeTermLabel::Localized { key: "core.audio.list_separator".into() };
    let label = BridgeEditionLabel {
        name: Some("Harbor Records".into()),
        catalog_numbers: vec!["HR-1042".into()],
    };
    BridgeReleaseHead {
        year: Some(1992),
        edition: Some(BridgeFactLine {
            separator: separator(),
            terms: vec![
                BridgeFactTerm::Labels { labels: vec![label] },
                BridgeFactTerm::Worded {
                    label: BridgeTermLabel::Localized { key: "core.pressing.country.us".into() },
                },
            ],
        }),
        phone_edition: None,
        copy: Some(BridgeCopyLine {
            medium: Some(BridgeFactLine {
                separator: separator(),
                terms: vec![BridgeFactTerm::Worded {
                    label: BridgeTermLabel::Verbatim { text: "CD".into() },
                }],
            }),
            length: Some(BridgeDurationUnits::MinutesOnly { minutes: 52 }),
        }),
        audio: Some(BridgeSourceAudioSummary::Uniform {
            descriptor: BridgeSourceAudioDescriptor {
                layout: BridgeSourceAudioLayout::File,
                format: BridgeAudioFormat {
                    codec: "FLAC".into(),
                    sample_rate_hz: 44_100,
                    bits_per_sample: Some(16),
                    bitrate_kbps: None,
                    channels: 2,
                },
            },
        }),
        catalogs: None,
    }
}
