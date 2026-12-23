use std::borrow::Cow;

use bae_gpui_bae_kit::{
    bridge_words::person_picture_from_computer,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::Control,
    shot_elements::{shot_button, shot_text, Role as ShotRole, Semantics},
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, Div, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, Window,
};

use crate::{Artwork, ArtworkMask};

#[derive(Clone, Copy)]
pub enum PictureTileChip {
    Main,
    Kept,
    /// The picture the person added from a file.
    FromComputer,
}

impl PictureTileChip {
    fn label(self, strings: &Strings) -> Cow<'static, str> {
        match self {
            Self::Main => text!(strings, Localizable, "Main"),
            Self::Kept => text!(strings, Localizable, "Kept"),
            Self::FromComputer => person_picture_from_computer(strings),
        }
    }
}

pub struct PictureTile {
    pub artwork: Artwork,
    pub chip: Option<PictureTileChip>,
}

impl PictureTile {
    pub fn element(
        self,
        draw: impl FnOnce(Artwork) -> AnyElement,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        self.frame(draw, strings, cx).into_any_element()
    }

    pub fn button(
        self,
        control: Control,
        draw: impl FnOnce(Artwork) -> AnyElement,
        action: impl Fn(&mut Window, &mut App) + 'static,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let theme = self.artwork.theme;
        let selected = self.artwork.selected;
        let mut semantics = Semantics::new(ShotRole::Button, "Button");
        semantics.label = Some(control.label.to_string());
        semantics.selected = Some(selected);
        semantics.enabled = control.enabled;
        let value = self.chip.map(|chip| chip.label(strings).into_owned());
        semantics.value = value.clone();
        let view = control
            .element(self.frame(draw, strings, cx), Role::Button, theme)
            .aria_selected(selected)
            .when_some(value, |view, value| view.aria_value(value));
        shot_button(control.action(view, false, action), semantics, &control.focus, cx)
    }

    fn frame(self, draw: impl FnOnce(Artwork) -> AnyElement, strings: &Strings, cx: &App) -> Div {
        let theme = self.artwork.theme;
        let selected = self.artwork.selected;
        let mask = match self.artwork.mask {
            ArtworkMask::Round => ArtworkMask::Round,
            ArtworkMask::Rounded(_) | ArtworkMask::Corners(_) => {
                ArtworkMask::Rounded(ThemeRadius::ARTWORK)
            }
        };
        let artwork = Artwork { selected: false, mask, ..self.artwork };
        let corners = artwork.mask.corners(artwork.side);
        let ring = px(3.);
        div()
            .relative()
            .size(artwork.side)
            .map(|tile| crate::artwork::rounded(tile, corners))
            .child(draw(artwork))
            .when(selected, |tile| {
                tile.child(
                    div()
                        .absolute()
                        .inset(-ring)
                        .map(|border| {
                            crate::artwork::rounded(border, corners.map(|radius| *radius + ring))
                        })
                        .border(ring)
                        .border_color(theme.accent()),
                )
            })
            .when_some(self.chip, |tile, chip| {
                let label = chip.label(strings);
                let (background, color) = match chip {
                    PictureTileChip::Main => {
                        (theme.accent_colors().fill, theme.accent_colors().on_fill)
                    }
                    PictureTileChip::Kept | PictureTileChip::FromComputer => {
                        (theme.color(GpuiThemeColor::SCRIM), theme.color(GpuiThemeColor::ON_FILL))
                    }
                };
                let rtl = TextDirection::translated(strings).is_rtl();
                let style = GpuiThemeTextStyle::CHIP;
                tile.child(
                    style
                        .styled_div(true)
                        .font(style.font_for(strings.locales().translation()))
                        .absolute()
                        .bottom(ThemeSpace::COMPACT)
                        .when(rtl, |chip| chip.right(ThemeSpace::COMPACT))
                        .when(!rtl, |chip| chip.left(ThemeSpace::COMPACT))
                        .rounded(ThemeRadius::CHIP)
                        .px(ThemeSpace::COMPACT)
                        .py(ThemeSpace::LINE)
                        .text_center()
                        .bg(background)
                        .text_color(color)
                        .child(shot_text(label, cx)),
                )
            })
    }
}
