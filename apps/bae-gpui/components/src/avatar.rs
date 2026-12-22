use bae_gpui_bae_kit::{
    theme::{GpuiTheme, GpuiThemeTextStyle},
    BridgeProfile, ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, LibraryImages};
use bae_gpui_bae_kit_views::shot_elements::labelled_image;
use gpui::{
    div, AnyElement, App, ElementId, IntoElement, ParentElement, Pixels, SharedString, Styled,
    Window,
};

use crate::{artwork_picture::PictureSlot, Artwork, ArtworkMask};

pub struct Avatar;

impl Avatar {
    pub fn load<H: ImageCore>(
        id: ElementId,
        profile: &BridgeProfile,
        side: Pixels,
        theme: GpuiTheme,
        turn: ImageTurn,
        images: &LibraryImages<H>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let style = Artwork { mask: ArtworkMask::Round, ..Artwork::square(side, theme) };
        let initials: SharedString = profile.initials.clone().into();
        match &profile.avatar_version {
            Some(version) => style.load_slot(
                id,
                ImageContent::Avatar { member: profile.id.clone(), version: version.clone() },
                turn,
                images,
                PictureSlot::Avatar { initials },
                window,
                cx,
            ),
            None => Self::initials(initials, style),
        }
    }

    /// The initials are a drawing: a reader hears the person's name where
    /// [`Self::named`] states it, and nothing for the picture otherwise.
    pub fn initials(initials: SharedString, style: Artwork) -> AnyElement {
        let initials_tile = div()
            .size(style.side)
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(style.theme.accent().opacity(0.22))
            .text_color(style.theme.accent())
            .font(GpuiThemeTextStyle::STRONG.font())
            .text_size(style.side * 0.4)
            .line_height(style.side)
            .child(initials);
        initials_tile.into_any_element()
    }

    pub fn named(label: SharedString, avatar: impl IntoElement, cx: &App) -> AnyElement {
        labelled_image("avatar", label, avatar, cx)
    }
}
