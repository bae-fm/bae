//! The cover gallery's large preview.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    theme::{GpuiThemeColor, ThemeSpace},
    BridgePictureTurn,
};
use bae_gpui_bae_kit_views::WindowAction;
use bae_gpui_components::GpuiDiscogsDataNotice;
use bae_gpui_fixtures::release_gallery::{release_file, ALBUM};
use bae_gpui_import_confirmation::{
    CoverPreviewFocus, CoverPreviewSource, CoverSteps, GpuiCoverPreview,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, App, Entity, ParentElement, Styled, Window};
use url::Url;

use crate::{
    gpui_cover_tile::Pictures,
    scenes::{component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 6] = [
    component("gpui.component.cover-preview.first", |w, cx| draw(ALBUM, false, 6, None, w, cx)),
    component("gpui.component.cover-preview.booklet-spread", |w, cx| {
        draw("Low Tide Hours booklet", false, 6, None, w, cx)
    }),
    component("gpui.component.cover-preview.saved-cover", |w, cx| {
        draw(ALBUM, true, 6, None, w, cx)
    }),
    component("gpui.component.cover-preview.lone-picture", |w, cx| {
        draw(ALBUM, false, 1, None, w, cx)
    }),
    component("gpui.component.cover-preview.no-picture", |_, cx| {
        let look = BaeShotLook::COMPONENT;
        let focus = cx.focus_handle();
        framed(GpuiCoverPreview::empty(&focus, look.theme(), &look.strings(), cx))
    }),
    component("gpui.component.cover-preview.from-discogs", |w, cx| {
        let page = Url::parse("https://www.discogs.com/release/1").expect("an address");
        draw(ALBUM, false, 6, Some(page), w, cx)
    }),
];

/// The preview of the first of `total` pictures, which has steps to its neighbours unless it is
/// alone.
fn draw(
    picture: &'static str,
    saved: bool,
    total: u32,
    page: Option<Url>,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let strings = look.strings();
    // The preview's 400 points, less the padding of the well around it.
    let stage = px(400.) - ThemeSpace::SECTION * 2.;
    let staged: Entity<Pictures> = window.use_keyed_state("cover-preview", cx, |window, cx| {
        let pictures = Pictures::install(cx);
        let art = GpuiCoverPreview::artwork(theme, stage);
        pictures.answer(&release_file("front").into(), picture, art, window);
        pictures
    });
    let images = staged.read(cx).images();
    let face = GpuiCoverPreview::artwork(theme, stage).load(
        "cover-preview",
        Some(release_file("front").into()),
        BridgePictureTurn::Focused,
        &images,
        &strings,
        window,
        cx,
    );
    let focus = CoverPreviewFocus {
        view: cx.focus_handle(),
        previous: cx.focus_handle(),
        next: cx.focus_handle(),
        use_cover: cx.focus_handle(),
    };
    let press: WindowAction = Rc::new(|_, _| {});
    let source = match page {
        Some(page) => CoverPreviewSource::DiscogsDataNotice(GpuiDiscogsDataNotice {
            id: "cover-preview-discogs-data-notice".into(),
            page,
            on_stage: false,
            theme,
            open: Rc::new(|_, _, _| ()),
        }),
        None => CoverPreviewSource::Name("Your files".into()),
    };
    let shown = GpuiCoverPreview {
        name: "front.jpg".into(),
        source,
        position: 0,
        total,
        steps: (total > 1).then(|| CoverSteps { previous: press.clone(), next: press.clone() }),
        use_cover: (!saved).then(|| press.clone()),
        view: press,
        theme,
    };
    framed(shown.element(face, &focus, &strings, cx))
}

/// `shown` in the preview's 400 points of the gallery's well.
fn framed(shown: AnyElement) -> AnyElement {
    let theme = BaeShotLook::COMPONENT.theme();
    preview(
        div()
            .w(px(400.))
            .p(ThemeSpace::SECTION)
            .bg(theme.surfaces().well)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(shown),
    )
}
