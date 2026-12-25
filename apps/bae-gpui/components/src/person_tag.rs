use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeMemberRef, ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use gpui::{
    div, px, AnyElement, App, ElementId, IntoElement, ParentElement, Pixels, SharedString, Styled,
    Window,
};

use crate::Avatar;

/// A person's small picture, or initials, beside their name, as a history row
/// ends in whose play it was. `strong` is a playlist header's owner line.
pub struct GpuiPersonTag {
    pub name: SharedString,
    pub strong: bool,
}

impl GpuiPersonTag {
    pub fn picture_side(strong: bool) -> Pixels {
        if strong {
            px(16.)
        } else {
            px(18.)
        }
    }

    /// The tag of a member, whose picture the library's image store loads. `id`
    /// keys the picture, one for each place the person is drawn.
    pub fn load<H: ImageCore>(
        id: ElementId,
        person: &BridgeMemberRef,
        strong: bool,
        theme: GpuiTheme,
        direction: TextDirection,
        images: &ImageStore<H>,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let picture = Avatar::load(
            id,
            &person.member,
            &person.initials,
            person.avatar_version.as_deref(),
            Self::picture_side(strong),
            theme,
            ImageTurn::Visible,
            images,
            window,
            cx,
        );
        Self { name: person.name.clone().into(), strong }.element(picture, theme, direction, cx)
    }

    pub fn element(
        self,
        picture: AnyElement,
        theme: GpuiTheme,
        direction: TextDirection,
        cx: &App,
    ) -> AnyElement {
        let style =
            if self.strong { GpuiThemeTextStyle::STRONG } else { GpuiThemeTextStyle::DETAIL };
        direction
            .row(div())
            .items_center()
            .min_w_0()
            .gap(ThemeSpace::COMPACT)
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(picture)
            .child(
                style
                    .styled_div(true)
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_ellipsis()
                    .child(shown_text(self.name, cx)),
            )
            .into_any_element()
    }
}
