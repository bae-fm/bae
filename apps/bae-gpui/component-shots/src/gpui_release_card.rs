use bae_gpui_release_editing::GpuiReleaseCard;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{AnyElement, App, IntoElement, Window};

use crate::{
    gpui_pressing_table::table,
    scenes::{board_picture, component, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 2] = [
    component("gpui.component.release-card.default", |window, cx| {
        draw("Low Tide Hours", window, cx)
    }),
    component("gpui.component.release-card.long-title", |window, cx| {
        draw("Low Tide Hours / Low Tide Hours (Remastered)", window, cx)
    }),
];

fn draw(title: &'static str, window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    table(
        &[],
        &[],
        |columns, window, cx| {
            let art = GpuiReleaseCard::artwork(look.theme());
            let picture = board_picture("Low Tide Hours", art.side, window, cx);
            let card = GpuiReleaseCard {
                title: title.into(),
                artist: Some("Mara Quill".into()),
                cover: art.face(Some(picture), None, cx),
                unread_links: Vec::new(),
            };
            vec![card
                .element(columns, look.theme(), &look.strings(), window, cx)
                .into_any_element()]
        },
        window,
        cx,
    )
}
