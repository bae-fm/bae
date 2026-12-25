//! The head of a playlist's page: the Mac's `MacPlaylistHeader`.

use bae_gpui_bae_kit::{
    bridge_words::Label,
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace},
    BridgeSharing,
};
use bae_gpui_bae_kit_views::{
    control::{symbol, Control},
    shot_elements::{labelled_image, shown_text},
    ButtonAction, ButtonKind, GpuiButton, WindowAction,
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, InteractiveElement, IntoElement,
    ParentElement, Pixels, Role, SharedString, StatefulInteractiveElement, Styled,
};

/// A playlist page's head: its picture beside the name, the owner, the track
/// count and length, then Play and the options menu.
pub struct GpuiPlaylistHeader {
    pub name: SharedString,
    /// The track count and the total length, as one line.
    pub facts: SharedString,
    /// Who sees the person's own playlist, shown as a glyph after the facts;
    /// none on a playlist someone else shared.
    pub sharing: Option<BridgeSharing>,
    pub play: Control,
    pub on_play: WindowAction,
    /// The options menu's button.
    pub options: AnyElement,
}

impl GpuiPlaylistHeader {
    /// The side of the playlist's picture.
    pub const PICTURE_SIDE: Pixels = px(103.);

    /// Draw the head, with `picture` the playlist's picture and `owner` the
    /// person who made it.
    pub fn element(
        self,
        picture: AnyElement,
        owner: AnyElement,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let Self { name, facts, sharing, play, on_play, options } = self;
        let direction = TextDirection::translated(strings);
        let tertiary = theme.color(GpuiThemeColor::TEXT_TERTIARY);
        let facts = direction
            .row(div())
            .items_center()
            .gap(ThemeSpace::COMPACT)
            .mt(ThemeSpace::INLINE)
            .text_color(tertiary)
            .child(
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .min_w_0()
                    .truncate()
                    .child(shown_text(facts, cx)),
            )
            .children(sharing.map(|sharing| {
                let glyph = match sharing {
                    BridgeSharing::Household => "group_fill.svg",
                    BridgeSharing::Private => "lock_fill.svg",
                };
                let image = labelled_image(
                    "playlist-sharing",
                    sharing.label(strings).into_owned().into(),
                    symbol(glyph, GpuiThemeIcon::SMALL.symbol_size(), tertiary),
                    cx,
                );
                // The glyph is as tall as the facts' line, so the row keeps
                // one height with it and without it.
                div()
                    .flex()
                    .items_center()
                    .when_some(GpuiThemeTextStyle::DETAIL.line_height, |line, height| {
                        line.h(height)
                    })
                    .child(image)
            }));
        let play = GpuiButton { kind: ButtonKind::Primary, ..Default::default() }.element(
            play,
            theme,
            ButtonAction::Press,
            move |window, cx| on_play(window, cx),
            cx,
        );
        let words = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(ThemeSpace::INLINE)
            .when(direction.is_rtl(), Styled::text_right)
            .child(
                GpuiThemeTextStyle::TITLE
                    .styled_div(true)
                    .id("playlist-name")
                    .role(Role::Heading)
                    .aria_label(name.clone())
                    .line_clamp(2)
                    .child(shown_text(name, cx)),
            )
            .child(owner)
            .child(facts)
            .child(
                direction
                    .row(div())
                    .items_center()
                    .gap(ThemeSpace::RELATED)
                    .mt(ThemeSpace::LINE)
                    .child(play)
                    .child(options),
            );
        direction
            .row(div())
            .items_start()
            .gap(ThemeSpace::EDGE)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(div().flex_none().child(picture))
            .child(words)
            .into_any_element()
    }
}
