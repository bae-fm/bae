use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_discogs_data_notice,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle},
};
use gpui::{
    div, App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
};
use url::Url;

use crate::{GpuiLinkText, OpenWebPage};

/// The notice Discogs' terms require next to data taken from Discogs: the words
/// the terms give, as one link to the Discogs page that has the data.
#[derive(IntoElement)]
pub struct GpuiDiscogsDataNotice {
    /// Tells the notice from the page's other links.
    pub id: ElementId,
    /// The page with the data. Without one the notice keeps its line and shows
    /// nothing, so that what is around it stays where it is.
    pub page: Option<Url>,
    /// Whether the notice is on the lightbox's dark ground.
    pub on_stage: bool,
    pub theme: GpuiTheme,
    pub open: OpenWebPage,
}

impl RenderOnce for GpuiDiscogsDataNotice {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let Self { id, page, on_stage, theme, open } = self;
        let words = SharedString::from(bridge_discogs_data_notice());
        let color = theme.color(if on_stage {
            GpuiThemeColor::ON_FILL_SECONDARY
        } else {
            GpuiThemeColor::TEXT_SECONDARY
        });
        // The link is as wide as its words, not as what is around it.
        let line = GpuiThemeTextStyle::DETAIL.styled_div(true).flex().flex_col().items_start();
        match page {
            None => line.child(div().invisible().child(words)),
            Some(page) => line.child(GpuiLinkText {
                id,
                text: words,
                tint: Some(color),
                theme,
                open: Rc::new(move |window, cx| open(page.clone(), window, cx)),
            }),
        }
    }
}
