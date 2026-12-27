//! The open album's panel: its cover beside its header and tracks, with Close.

use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiTheme, ThemeSpace},
};
use bae_gpui_bae_kit_views::WindowAction;
use bae_gpui_components::GpuiCloseButton;
use gpui::{
    div, px, AnyElement, App, FocusHandle, InteractiveElement, IntoElement, ParentElement, Pixels,
    StatefulInteractiveElement, Styled,
};

/// The album page's layout. The grid draws the panel's frame around it.
pub struct GpuiAlbumPanel<'a> {
    /// The shown release's cover, [`GpuiAlbumPanel::COVER`] square.
    pub cover: AnyElement,
    /// What a press on the cover does.
    pub open_pictures: WindowAction,
    pub header: AnyElement,
    pub tracks: AnyElement,
    /// The notice under the last track, when the release shows data from Discogs.
    pub discogs_notice: Option<AnyElement>,
    pub close: WindowAction,
    pub close_focus: &'a FocusHandle,
}

impl GpuiAlbumPanel<'_> {
    /// The side of the album's cover.
    pub const COVER: Pixels = px(340.);

    pub fn element(self, theme: GpuiTheme, strings: &Strings, cx: &App) -> AnyElement {
        let Self { cover, open_pictures, header, tracks, discogs_notice, close, close_focus } =
            self;
        let direction = TextDirection::translated(strings);
        // Close comes first, so that a screen reader and Tab reach it before the
        // album's title, which stands level with it.
        let close = GpuiCloseButton::element(
            "album-panel-close",
            close_focus,
            theme,
            strings,
            move |window, cx| close(window, cx),
            cx,
        );
        let close = direction
            .inset_trailing(div().absolute().top(ThemeSpace::EDGE), ThemeSpace::EDGE)
            .child(close);
        let cover = div()
            .id("album-panel-cover")
            .debug_selector(|| "album-panel-cover".into())
            .flex_none()
            .size(Self::COVER)
            .on_click(move |_, window, cx| open_pictures(window, cx))
            .child(cover);
        let body = div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_col()
            .gap(ThemeSpace::INLINE)
            .child(header)
            .child(div().pt(ThemeSpace::EDGE).child(tracks))
            .children(discogs_notice.map(|notice| div().pt(ThemeSpace::RELATED).child(notice)));
        div()
            .flex()
            .relative()
            .w_full()
            .items_start()
            .gap(ThemeSpace::PAGE)
            .p(ThemeSpace::PAGE)
            .child(close)
            .child(cover)
            .child(body)
            .into_any_element()
    }
}
