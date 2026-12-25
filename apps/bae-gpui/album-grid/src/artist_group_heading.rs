use bae_gpui_bae_kit::theme::{
    GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSize, ThemeSpace,
};
use bae_gpui_bae_kit_views::{
    control::{Control, OnReturn},
    shot_elements::{shown_text, Role, Semantics},
};
use bae_gpui_components::{Artwork, ArtworkMask};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, Div, ParentElement, Pixels, SharedString,
    Styled, Window,
};

const PINNED_PICTURE: Pixels = px(24.);

/// The picture and name that head an artist's albums in the grouped grid, and
/// the slim strip of them that stays at the top of the view while those albums
/// scroll. Each is one button that opens the artist.
pub struct GpuiArtistGroupHeading {
    pub control: Control,
    pub name: SharedString,
    /// The artist's picture, drawn as [`GpuiArtistGroupHeading::artwork`].
    pub picture: AnyElement,
    pub pinned: bool,
    pub theme: GpuiTheme,
}

impl GpuiArtistGroupHeading {
    /// The height of a heading in the grid's rows.
    pub fn height() -> Pixels {
        ThemeSize::ROW_ARTWORK
    }

    /// The height of the pinned strip.
    pub fn pinned_height() -> Pixels {
        PINNED_PICTURE + ThemeSpace::RELATED * 2.
    }

    /// The style of the heading's picture.
    pub fn artwork(pinned: bool, theme: GpuiTheme) -> Artwork {
        let side = if pinned { PINNED_PICTURE } else { ThemeSize::ROW_ARTWORK };
        Artwork { mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK), ..Artwork::square(side, theme) }
    }

    pub fn element(self, open: impl Fn(&mut Window, &mut App) + 'static, cx: &App) -> AnyElement {
        let Self { control, name, picture, pinned, theme } = self;
        let typography =
            if pinned { GpuiThemeTextStyle::STRONG } else { GpuiThemeTextStyle::ROW_TITLE };
        let words: Div = typography
            .styled_div(true)
            .min_w_0()
            .truncate()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(shown_text(name.clone(), cx));
        let view = div()
            .w_full()
            .flex()
            .items_center()
            .map(|view| {
                if pinned {
                    view.h(Self::pinned_height())
                        .gap(ThemeSpace::RELATED)
                        .px(ThemeSpace::EDGE + ThemeSpace::COMPACT)
                        .bg(theme.surfaces().background)
                        .border_b_1()
                        .border_color(theme.color(GpuiThemeColor::HAIRLINE))
                } else {
                    view.h(Self::height()).gap(ThemeSpace::GROUP).px(ThemeSpace::COMPACT)
                }
            })
            .child(picture)
            .child(words);
        let view = control.element(view, gpui::Role::Button, theme);
        let mut semantics = Semantics::new(Role::Button, "Button");
        semantics.label = Some(name.to_string());
        control.action(view, OnReturn::PassOn, open).observed(semantics, cx)
    }
}
