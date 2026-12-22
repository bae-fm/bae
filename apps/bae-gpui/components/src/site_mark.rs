use bae_gpui_bae_kit::{
    assets::site_mark_bytes,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeIcon},
    SiteMarkKind,
};
use bae_gpui_bae_kit_views::control::symbol;
use gpui::{px, svg, FontWeight, Styled, Svg};

pub struct SiteMark;

impl SiteMark {
    /// The adjacent link text supplies the name.
    pub fn element(kind: SiteMarkKind, theme: GpuiTheme) -> Svg {
        let color = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let side = px(14.);
        if let Some(bytes) = site_mark_bytes(kind) {
            svg().data(bytes).size(side).text_color(color).flex_none()
        } else {
            let icon = GpuiThemeIcon { size: side, weight: FontWeight::NORMAL };
            symbol("language.svg", icon.circle_symbol_size(), color)
        }
    }
}
