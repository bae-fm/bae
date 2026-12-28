use std::rc::Rc;

use bae_gpui_album_page::GpuiReleaseDetails;
use bae_gpui_bae_kit::{strings::Strings, BridgeImageRef};
use bae_gpui_bae_kit_views::focus;
use bae_gpui_components::{Artwork, GpuiSheet, SheetLayout};
use bae_gpui_fixtures::album::details::{release_details, Credits, PICTURED};
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use gpui::{
    div, point, px, AnyElement, AnyWindowHandle, App, AppContext, ElementId, HeadlessAppContext,
    IntoElement, ParentElement, Styled, Window,
};

use crate::scenes::{board_picture, component, ComponentDraw};

pub(super) const LINK_HOVERED: Scene<ComponentDraw> =
    component("gpui.component.release-details.a-link-under-the-pointer", |w, cx| {
        sheet(Credits::All, w, cx)
    });

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.release-details.resting", |w, cx| sheet(Credits::All, w, cx)),
    LINK_HOVERED,
    component("gpui.component.release-details.sections-left-out", |w, cx| {
        sheet(Credits::SectionsLeftOut, w, cx)
    }),
    component("gpui.component.release-details.no-credits", |w, cx| sheet(Credits::None, w, cx)),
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

/// The preview's last two works, after the suite.
const LAST_WORKS: [&str; 2] = ["Brazen Estuary Waltz", "Tin Kestrel Transit"];

fn sheet(credits: Credits, window: &mut Window, cx: &mut App) -> AnyElement {
    let theme = BaeShotLook::theme();
    let strings = cx.new(|_| BaeShotLook::strings());
    let details = release_details(credits, LAST_WORKS);
    let done_focus = focus::kept_focus("done", window, cx);
    let mut picture = |_: ElementId,
                       image: Option<&BridgeImageRef>,
                       artwork: Artwork,
                       _: &Strings,
                       window: &mut Window,
                       cx: &mut App| {
        let picture = image.map(|image| {
            let name: &'static str = PICTURED
                .into_iter()
                .chain(["Low Tide Hours"])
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
