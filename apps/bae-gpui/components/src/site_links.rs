use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiThemeTextStyle, ThemeSpace},
    SiteMarkKind,
};
use bae_gpui_bae_kit_views::{GpuiItem, WindowAction};
use gpui::{div, Div, ElementId, IntoElement, ParentElement, SharedString, Styled};

use crate::{GpuiLinkText, SiteMark};

/// One link to a site: the site's mark, its name, a key that tells it from the
/// page's other links, and what a click does.
pub struct GpuiSiteLink {
    pub mark: SiteMarkKind,
    pub name: SharedString,
    pub id: ElementId,
    pub open: WindowAction,
}

/// A page's links to other sites, one row each: the site's mark, then its name
/// in the accent, each row as wide as its words. No links draw nothing.
pub struct GpuiSiteLinks(pub Vec<GpuiSiteLink>);

impl GpuiSiteLinks {
    pub fn element(self, theme: GpuiTheme, direction: TextDirection) -> Div {
        let links = GpuiThemeTextStyle::BODY.styled_div(true).flex().flex_col();
        // The rows start where the page's text does.
        let links = match direction {
            TextDirection::LeftToRight => links.items_start(),
            TextDirection::RightToLeft => links.items_end(),
        };
        links.gap(ThemeSpace::INLINE).children(self.0.into_iter().map(|link| {
            let name = GpuiLinkText {
                id: link.id,
                text: link.name,
                tint: Some(theme.accent()),
                theme,
                open: link.open,
            };
            GpuiItem {
                lead: Some(SiteMark::element(link.mark, theme).into_any_element()),
                ..GpuiItem::new(div().child(name).into_any_element())
            }
            .element(theme, direction)
        }))
    }
}
