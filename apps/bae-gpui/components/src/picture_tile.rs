use bae_gpui_bae_kit::{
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
        let view = control
            .element(self.frame(draw, strings, cx), Role::Button, theme)
            .aria_selected(selected);
        shot_button(control.action(view, false, action), semantics, &control.focus, cx)
    }

    fn frame(self, draw: impl FnOnce(Artwork) -> AnyElement, strings: &Strings, cx: &App) -> Div {
        let theme = self.artwork.theme;
        let selected = self.artwork.selected;
        let mask = match self.artwork.mask {
            ArtworkMask::Round => ArtworkMask::Round,
            ArtworkMask::Rounded(_) => ArtworkMask::Rounded(ThemeRadius::ARTWORK),
        };
        let artwork = Artwork { selected: false, mask, ..self.artwork };
        let radius = artwork.mask.radius(artwork.side);
        let ring = px(3.);
        div()
            .relative()
            .size(artwork.side)
            .rounded(radius)
            .child(draw(artwork))
            .when(selected, |tile| {
                tile.child(
                    div()
                        .absolute()
                        .inset(-ring)
                        .rounded(radius + ring)
                        .border(ring)
                        .border_color(theme.accent()),
                )
            })
            .when_some(self.chip, |tile, chip| {
                let (label, background, color) = match chip {
                    PictureTileChip::Main => (
                        text!(strings, Localizable, "Main"),
                        theme.accent_colors().fill,
                        theme.accent_colors().on_fill,
                    ),
                    PictureTileChip::Kept => (
                        text!(strings, Localizable, "Kept"),
                        theme.color(GpuiThemeColor::SCRIM),
                        theme.color(GpuiThemeColor::ON_FILL),
                    ),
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
                        .bg(background)
                        .text_color(color)
                        .child(style.on_baseline(shot_text(label, cx))),
                )
            })
    }
}
