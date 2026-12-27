use std::rc::Rc;

use bae_gpui_album_grid::{detail_back, detail_border};
use bae_gpui_album_page::GpuiAlbumPanel;
use bae_gpui_bae_kit::theme::{GpuiThemeTextStyle, ThemeSpace};
use bae_gpui_bae_kit_views::{focus, WindowAction};
use bae_gpui_components::{Artwork, ArtworkShadow, GpuiDiscogsDataNotice};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    div, point, px, AnyElement, AnyWindowHandle, App, HeadlessAppContext, IntoElement,
    ParentElement, Styled, Window,
};

use crate::{
    gpui_album_header::{page_header, settle_pointed_at, strings, Rating, Row},
    scenes::{board_picture, component, preview, stand_in, ComponentDraw},
};

pub(super) const UNPLAYABLE_HOVERED: Scene<ComponentDraw> =
    component("gpui.component.album-panel.unplayable-hovered", |w, cx| {
        // The board's row leaves room under the panel for the help tag.
        let panel = panel(Row { unplayable: true, ..Row::RESTING }, true, None, w, cx);
        preview(div().w_full().pb(px(28.)).child(panel))
    });

/// The pointer rests on the words that stand where Play would, past the cover and the panel's
/// padding, until their help tag shows.
pub(super) fn settle_hovered(
    cx: &mut HeadlessAppContext,
    window: AnyWindowHandle,
) -> gpui::Result<()> {
    let beside = GpuiAlbumPanel::COVER + ThemeSpace::PAGE * 2.;
    settle_pointed_at(cx, window, point(beside + px(9.), ThemeSpace::PAGE + px(99.)))
}

pub(super) const SCENES: [Scene<ComponentDraw>; 9] = [
    component("gpui.component.album-panel.resting", |w, cx| row(Row::RESTING, true, w, cx)),
    component("gpui.component.album-panel.two-releases", |w, cx| {
        let two = Row { releases: &["CD", "LP"], current_release: Some("CD"), ..Row::RESTING };
        row(two, true, w, cx)
    }),
    component("gpui.component.album-panel.rated", |w, cx| {
        row(Row { rating: Rating::MyStars, ..Row::RESTING }, true, w, cx)
    }),
    component("gpui.component.album-panel.heart-system", |w, cx| {
        row(Row { rating: Rating::MyHeart, ..Row::RESTING }, true, w, cx)
    }),
    component("gpui.component.album-panel.none-system", |w, cx| {
        row(Row { rating: Rating::Hidden, ..Row::RESTING }, true, w, cx)
    }),
    component("gpui.component.album-panel.unplayable", |w, cx| {
        row(Row { unplayable: true, ..Row::RESTING }, true, w, cx)
    }),
    UNPLAYABLE_HOVERED,
    component("gpui.component.album-panel.no-cover", |w, cx| row(Row::RESTING, false, w, cx)),
    component("gpui.component.album-panel.discogs-notice", |w, cx| {
        let notice = GpuiDiscogsDataNotice {
            id: "album-panel-discogs-data-notice".into(),
            page: Some(url::Url::parse("https://www.discogs.com/release/1").expect("an address")),
            on_stage: false,
            theme: BaeShotLook::COMPONENT.theme(),
            open: Rc::new(|_, _, _| {}),
        };
        let panel = panel(Row::RESTING, true, Some(notice.into_any_element()), w, cx);
        preview(div().w_full().child(panel))
    }),
];

/// The panel on the frame the grid draws around it.
fn panel(
    row: Row,
    covered: bool,
    discogs_notice: Option<AnyElement>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    let artwork = Artwork {
        shadow: Some(ArtworkShadow::Panel),
        ..Artwork::square(GpuiAlbumPanel::COVER, theme)
    };
    let image = covered.then(|| board_picture("Low Tide Hours", artwork.side, window, cx));
    let header = page_header(row, window, cx);
    let strings = strings(window, cx);
    let close: WindowAction = Rc::new(|_, _| {});
    // The board's stand-in for the tracks is as tall as one track row.
    let row_tall = GpuiThemeTextStyle::BODY.styled_div(true).h(px(40.)).flex().items_center();
    let panel = GpuiAlbumPanel {
        cover: artwork.face(image, None, cx),
        open_pictures: close.clone(),
        header,
        tracks: stand_in(row_tall, "Tracks", cx),
        discogs_notice,
        close,
        close_focus: &focus::kept_focus("album-panel-close", window, cx),
    }
    .element(theme, strings.read(cx), cx);
    div()
        .relative()
        .w_full()
        .child(detail_back(theme).absolute().top_0().left_0())
        .child(panel)
        .child(detail_border(theme).absolute().top_0().left_0())
        .into_any_element()
}

fn row(row: Row, covered: bool, window: &mut Window, cx: &mut App) -> AnyElement {
    let panel = panel(row, covered, None, window, cx);
    preview(div().w_full().child(panel))
}
