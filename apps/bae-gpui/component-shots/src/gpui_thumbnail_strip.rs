use bae_gpui_bae_kit::theme::GpuiThemeColor;
use bae_gpui_components::GpuiThumbnailStrip;
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use gpui::{
    div, AnyElement, AnyWindowHandle, App, Global, HeadlessAppContext, ParentElement, Styled,
    Window,
};

use crate::{
    gallery_pictures::{gallery, Gallery, Shown},
    scenes::{component, preview, ComponentDraw},
};

const GROUPS: [(&str, &[&str]); 4] = [
    ("Your files", &["front.jpg", "back.jpg", "booklet.jpg", "disc.jpg"]),
    ("Embedded", &["Front", "Back"]),
    ("Cover Art Archive", &["Front", "Back"]),
    ("Discogs", &["Front", "Back", "Booklet"]),
];
const CATALOGS: &[&str] = &["Discogs", "Cover Art Archive"];

const FIRST: Shown = Shown {
    selected: "Your files:front.jpg",
    cover: "Your files:front.jpg",
    loading: &[],
    unknown: &[],
};

pub(super) const SCENES: [Scene<ComponentDraw>; 5] = [
    component("gpui.component.thumbnail-strip.first", |w, cx| draw(FIRST, w, cx)),
    component("gpui.component.thumbnail-strip.spread-shown", |w, cx| {
        draw(Shown { selected: "Your files:booklet.jpg", ..FIRST }, w, cx)
    }),
    component("gpui.component.thumbnail-strip.cover-from-a-catalog", |w, cx| {
        let cover = "Cover Art Archive:Front";
        draw(Shown { selected: cover, cover, ..FIRST }, w, cx)
    }),
    component("gpui.component.thumbnail-strip.pictures-loading", |w, cx| {
        draw(Shown { selected: "Cover Art Archive:Front", loading: CATALOGS, ..FIRST }, w, cx)
    }),
    component("gpui.component.thumbnail-strip.no-stored-list", |w, cx| {
        draw(Shown { unknown: CATALOGS, ..FIRST }, w, cx)
    }),
];

struct Pictures(Gallery);

impl Global for Pictures {}

/// Give the strip each picture the library has, then settle as any component.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.run_until_parked();
    let pictures = cx.update(|cx| cx.global::<Pictures>().0.clone());
    pictures.deliver_thumbnails(cx)?;
    component_settle(cx, window)
}

fn draw(shown: Shown, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let pictures = window.use_keyed_state("pictures", cx, |window, cx| {
        let executor = cx.background_executor().clone();
        let pictures = gallery(&GROUPS, shown, window.scale_factor(), executor);
        cx.set_global(Pictures(pictures.clone()));
        pictures
    });
    let pictures = pictures.read(cx);
    let strip = GpuiThumbnailStrip::new(
        pictures.groups.clone(),
        shown.selected.to_owned(),
        pictures.images.clone(),
        theme,
        |_, _, _| (),
        |_, _| (),
    )
    .element("strip", &look.strings(), window, cx);
    preview(div().w_full().bg(theme.color(GpuiThemeColor::BACKDROP)).child(strip))
}
