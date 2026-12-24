use bae_gpui_bae_kit::{
    theme::{GpuiTheme, GpuiThemeTextStyle, ThemeOpacity},
    ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, ImageStore};
use bae_gpui_bae_kit_views::shot_elements::labelled_image;
use gpui::{
    div, AnyElement, App, ElementId, InteractiveElement, IntoElement, ParentElement, Pixels,
    SharedString, Styled, Window,
};

use crate::{artwork_picture::PictureSlot, Artwork, ArtworkMask};

pub struct Avatar;

impl Avatar {
    pub fn load<H: ImageCore>(
        id: ElementId,
        member: &str,
        initials: &str,
        avatar_version: Option<&str>,
        side: Pixels,
        theme: GpuiTheme,
        turn: ImageTurn,
        images: &ImageStore<H>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let style = Self::artwork(side, theme);
        let initials: SharedString = initials.to_owned().into();
        match avatar_version {
            Some(version) => style.load_slot(
                id,
                ImageContent::Avatar { member: member.to_owned(), version: version.to_owned() },
                turn,
                images,
                PictureSlot::Avatar { initials },
                window,
                cx,
            ),
            None => Self::initials(initials, style),
        }
    }

    /// How a picture `side` across is drawn: round, and cropped to fill.
    pub fn artwork(side: Pixels, theme: GpuiTheme) -> Artwork {
        Artwork { mask: ArtworkMask::Round, ..Artwork::square(side, theme) }
    }

    /// The initials are a drawing: a reader hears the person's name where
    /// [`Self::named`] states it, and nothing for the picture otherwise.
    pub fn initials(initials: SharedString, style: Artwork) -> AnyElement {
        let drawn = initials.clone();
        let initials_tile = div()
            .debug_selector(move || format!("avatar-initials-{drawn}"))
            .size(style.side)
            .rounded_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(style.theme.accent().opacity(ThemeOpacity::TINT_STRONG))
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
