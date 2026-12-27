use bae_gpui_bae_kit::{
    bridge_discogs_data_notice,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use bae_gpui_bae_kit_views::shot_elements::shown_text;
use gpui::{div, AnyElement, App, IntoElement, ParentElement, SharedString, Styled};

use crate::GpuiDiscogsDataNotice;

/// The line under the name for Discogs' data notice, which a lightbox has while its pictures
/// include one from Discogs.
pub enum CaptionDiscogsDataNotice {
    /// The notice of the shown picture, which is from Discogs.
    Shown(GpuiDiscogsDataNotice),
    /// The shown picture is not from Discogs: the line stays, empty.
    Empty,
}

/// The shown picture's name on one line at the lightbox's foot, over the line for Discogs' data
/// notice where the lightbox has one.
pub struct GpuiLightboxCaption;

impl GpuiLightboxCaption {
    pub fn element(
        label: SharedString,
        discogs: Option<CaptionDiscogsDataNotice>,
        theme: GpuiTheme,
        cx: &App,
    ) -> AnyElement {
        let name = GpuiThemeTextStyle::BODY
            .styled_div(true)
            .max_w_full()
            .truncate()
            .text_color(theme.color(GpuiThemeColor::ON_FILL))
            .child(shown_text(label, cx));
        let caption = div()
            .w_full()
            .flex()
            .flex_col()
            .items_center()
            .gap(ThemeSpace::LINE)
            .px(ThemeSpace::SECTION)
            .py(ThemeSpace::RELATED)
            .child(name);
        match discogs {
            None => caption,
            Some(CaptionDiscogsDataNotice::Shown(notice)) => caption.child(notice),
            // The words, unseen, are as tall as the notice, so the picture stays where it is.
            Some(CaptionDiscogsDataNotice::Empty) => caption.child(
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .invisible()
                    .child(bridge_discogs_data_notice()),
            ),
        }
        .into_any_element()
    }
}
