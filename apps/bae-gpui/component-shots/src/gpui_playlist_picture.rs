use crate::scenes::{board_picture, component, preview, ComponentDraw};
use bae_gpui_bae_kit::{
    theme::ThemeRadius, BridgeImageRef, BridgeLibraryImageType, BridgePlaylistCover,
};
use bae_gpui_components::PlaylistPicture;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{px, AnyElement, App, Window};

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.playlist-picture.four-releases", |window, cx| {
        draw(
            BridgePlaylistCover::Grid { covers: TITLES.map(|title| Some(cover(title))).into() },
            window,
            cx,
        )
    }),
    component("gpui.component.playlist-picture.fewer-than-four", |window, cx| {
        draw(BridgePlaylistCover::Single { cover: Some(cover(TITLES[0])) }, window, cx)
    }),
    component("gpui.component.playlist-picture.empty", |window, cx| {
        draw(BridgePlaylistCover::Single { cover: None }, window, cx)
    }),
];

const TITLES: [&str; 4] = ["Low Tide Hours", "Copper Sky", "Small Hours", "Paper Lanterns"];

fn cover(title: &str) -> BridgeImageRef {
    BridgeImageRef {
        id: title.into(),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    }
}

fn draw(cover: BridgePlaylistCover, window: &mut Window, cx: &mut App) -> AnyElement {
    preview(
        PlaylistPicture {
            side: px(120.),
            radius: ThemeRadius::ARTWORK,
            theme: BaeShotLook::COMPONENT.theme(),
        }
        .element(&cover, |index, picture, style| {
            let image = picture.map(|_| board_picture(TITLES[index], style.side, window, cx));
            style.face(image, None, cx)
        }),
    )
}
