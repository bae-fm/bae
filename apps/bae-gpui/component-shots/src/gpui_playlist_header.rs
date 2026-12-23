use std::rc::Rc;

use bae_gpui_bae_kit::{
    text_direction::TextDirection, theme::ThemeRadius, BridgeImageRef, BridgeLibraryImageType,
    BridgeSharing,
};
use bae_gpui_bae_kit_views::{control::Control, MenuEntry, MenuKind};
use bae_gpui_components::{
    Artwork, ArtworkMask, Avatar, GpuiMoreMenu, GpuiPersonTag, MoreMenuLook, PlaylistPicture,
};
use bae_gpui_playlists::GpuiPlaylistHeader;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    deferred, div, prelude::FluentBuilder, px, AnyElement, App, IntoElement, ParentElement, Styled,
    Window,
};

use crate::{
    gpui_menu::{face, item},
    gpui_presentations::stack,
    scenes::{board_picture, component, preview, ComponentDraw},
};

pub(super) const SCENES: [Scene<ComponentDraw>; 4] = [
    component("gpui.component.playlist-header.only-me", |window, cx| {
        draw(Some(BridgeSharing::Private), false, window, cx)
    }),
    component("gpui.component.playlist-header.everyone", |window, cx| {
        draw(Some(BridgeSharing::Household), false, window, cx)
    }),
    component("gpui.component.playlist-header.no-options", |window, cx| {
        draw(None, false, window, cx)
    }),
    component("gpui.component.playlist-header.options-open", |window, cx| {
        draw(Some(BridgeSharing::Private), true, window, cx)
    }),
];

const TITLES: [&str; 4] = ["Low Tide Hours", "Paper Lanterns", "Glass Harbor", "Copper Sky"];

fn draw(
    sharing: Option<BridgeSharing>,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let head = header(sharing, open, window, cx);
    // The open menu has room under the head.
    preview(div().w_full().when(open, |row| row.h(px(230.))).child(head))
}

/// The head of the preview's playlist: the person's own when `sharing` says who
/// sees it, with its options menu `open`.
pub(super) fn header(
    sharing: Option<BridgeSharing>,
    open: bool,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let (theme, strings) = (look.theme(), look.strings());
    let cover = bae_gpui_bae_kit::BridgePlaylistCover::Grid {
        covers: TITLES
            .map(|title| {
                Some(BridgeImageRef {
                    id: title.into(),
                    version: "1".into(),
                    image_type: BridgeLibraryImageType::Cover,
                })
            })
            .into(),
    };
    let picture = PlaylistPicture {
        side: GpuiPlaylistHeader::PICTURE_SIDE,
        radius: ThemeRadius::COVER,
        theme,
    }
    .element(&cover, |index, _, style| {
        let image = board_picture(TITLES[index], style.side, window, cx);
        style.face(Some(image), None, cx)
    });
    let avatar = Artwork {
        mask: ArtworkMask::Round,
        ..Artwork::square(GpuiPersonTag::picture_side(true), theme)
    };
    let owner = GpuiPersonTag { name: "Ana".into(), strong: true }.element(
        Avatar::initials("A".into(), avatar),
        theme,
        TextDirection::LeftToRight,
        cx,
    );
    let options = GpuiMoreMenu {
        control: Control::new("playlist-options", "Playlist options", &cx.focus_handle()),
        look: MoreMenuLook::Boxed,
        concealed: false,
        entries: Rc::new(|_| Vec::new()),
        stack: stack(window, cx),
        theme,
    }
    .into_any_element();
    let options = if open {
        let mut entries: Vec<MenuEntry> = vec![item("Shuffle")];
        if sharing.is_some() {
            entries.extend([item("Edit playlist…"), item("Delete playlist…")]);
        }
        let menu = face(entries, Some(0), MenuKind::Menu, cx);
        div()
            .relative()
            .child(options)
            .child(deferred(div().absolute().top_full().right_0().mt(px(4.)).child(menu)))
            .into_any_element()
    } else {
        options
    };
    GpuiPlaylistHeader {
        name: "Harbor evenings".into(),
        facts: "12 tracks · 54 min".into(),
        sharing,
        play: Control::new("playlist-play", "Play", &cx.focus_handle()),
        on_play: Rc::new(|_, _| {}),
        options,
    }
    .element(picture, owner, theme, &strings, cx)
}
