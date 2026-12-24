//! One picture of the cover gallery.

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::{help_tip, Control},
    shot_elements::{shot_button, shot_text, Role as ShotRole, Semantics},
    StatusChip, WindowAction,
};
use bae_gpui_components::{Artwork, ArtworkMask};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, ElementId, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Pixels, Role, SharedString, StatefulInteractiveElement, Styled,
    Window,
};

/// A tile's picture height; its width follows the picture's shape.
const PICTURE: Pixels = px(112.);
const RING: Pixels = px(2.);

/// The picture in its own shape at a fixed height over its name, ringed while the preview shows
/// it. The saved cover's tile has a Cover chip after its name, and an embedded picture's has the
/// number of audio files that hold it under the name.
pub struct GpuiCoverTile {
    pub name: SharedString,
    pub count_line: Option<SharedString>,
    pub cover: bool,
    pub selected: bool,
    /// The picture's width, which its lines take.
    pub width: Pixels,
    /// What a second press in a row does, after it chose the picture.
    pub open: WindowAction,
    pub theme: GpuiTheme,
}

impl GpuiCoverTile {
    /// How a tile draws its picture, in its own shape and at most `max_width` wide.
    pub fn artwork(theme: GpuiTheme, max_width: Pixels) -> Artwork {
        Artwork {
            own_shape: Some(max_width),
            mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
            ..Artwork::square(PICTURE, theme)
        }
    }

    /// The tile's button around `picture`, drawn as [`GpuiCoverTile::artwork`] says.
    pub fn element(
        self,
        id: impl Into<ElementId>,
        focus: &FocusHandle,
        enabled: bool,
        picture: AnyElement,
        choose: impl Fn(&mut Window, &mut App) + 'static,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let Self { name, count_line, cover, selected, width, open, theme } = self;
        let cover_word = text!(strings, Localizable, "Cover").into_owned();
        let direction = TextDirection::translated(strings);
        let label: SharedString = if cover {
            let separator = text!(strings, Core, "core.label.list_separator");
            format!("{name}{separator}{cover_word}").into()
        } else {
            name.clone()
        };
        let control = Control::new(id, label, focus).enabled(enabled);
        let ring = ThemeSpace::LINE + RING;
        let ring = div()
            .absolute()
            .inset(-ring)
            .rounded(ThemeRadius::ARTWORK + ring)
            .border(RING)
            .border_color(theme.accent())
            .when(!selected, |ring| ring.invisible());
        let framed = div().relative().w(width).h(PICTURE).child(picture).child(ring);
        let title = direction
            .row(div())
            .items_center()
            .gap(ThemeSpace::COMPACT)
            .min_w_0()
            .when(cover, |title| title.pr(ThemeSpace::LINE + ThemeSpace::HAIRLINE / 2.))
            .child(
                GpuiThemeTextStyle::ROW_TITLE
                    .styled_div(true)
                    .min_w_0()
                    .truncate()
                    .child(shot_text(name.clone(), cx)),
            )
            .when(cover, |title| {
                let chip = StatusChip {
                    label: cover_word.into(),
                    tone: StatusTone::Neutral,
                    icon: None,
                    solid: false,
                };
                title.child(div().flex_none().child(chip.element(theme, strings, cx)))
            });
        let column = div()
            .flex()
            .flex_col()
            .flex_none()
            .w(width)
            .gap(ThemeSpace::INLINE)
            .child(framed)
            .child(title)
            .children(count_line.map(|line| {
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .truncate()
                    .when(direction.is_rtl(), |line| line.text_right())
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .child(shot_text(line, cx))
            }));
        // The press that chooses the picture stops at the button, so the second in a row is
        // read inside it.
        let pressed =
            div().id("cover-tile-face").child(column).on_click(move |event, window, cx| {
                if enabled && event.click_count() == 2 {
                    open(window, cx);
                }
            });
        let view = control
            .element(div().flex_none().child(pressed), Role::Button, theme)
            // A disabled tile goes on tracking its focus, so that the one with the keyboard
            // keeps it through a save, and the list goes on drawing its row.
            .when(!enabled, |view| view.track_focus(focus))
            .aria_selected(selected)
            .tooltip(help_tip(name, theme));
        let mut semantics = Semantics::new(ShotRole::Button, "Button");
        semantics.label = Some(control.label.to_string());
        semantics.selected = Some(selected);
        semantics.enabled = enabled;
        shot_button(control.action(view, false, choose), semantics, &control.focus, cx)
            .into_any_element()
    }
}
