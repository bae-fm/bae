use bae_gpui_bae_kit::theme::{
    GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSize, ThemeSpace,
};
use gpui::{div, prelude::FluentBuilder, AnyElement, Div, ParentElement, Styled};

/// An icon column, content and an optional trailing view.
pub struct GpuiItem {
    pub lead: Option<AnyElement>,
    pub content: AnyElement,
    pub trail: Option<AnyElement>,
    pub center_lead: bool,
    pub center_trail: bool,
    pub start_lead: bool,
    pub wide: bool,
}

impl GpuiItem {
    pub fn new(content: AnyElement) -> Self {
        Self {
            lead: None,
            content,
            trail: None,
            center_lead: false,
            center_trail: false,
            start_lead: false,
            wide: false,
        }
    }

    pub fn element(self, theme: GpuiTheme) -> Div {
        let gap =
            if self.wide { ThemeSpace::GROUP - ThemeSpace::LINE } else { ThemeSpace::RELATED };
        let lead = div()
            .w(ThemeSize::LEAD)
            .flex_none()
            .items_center()
            .flex()
            .when(!self.start_lead, |lead| lead.justify_center())
            .when(self.center_lead, |lead| lead.self_center())
            .when(!self.center_lead, |lead| {
                lead.h(GpuiThemeTextStyle::BODY.line_height.expect("body line height"))
            })
            .children(self.lead);
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .flex()
            .gap(gap)
            .items_start()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(lead)
            .child(div().flex_1().min_w_0().child(self.content))
            .when_some(self.trail, |row, trail| {
                row.child(
                    div()
                        .flex_none()
                        .items_center()
                        .gap(ThemeSpace::RELATED)
                        .flex()
                        .when(self.center_trail, |trail| trail.self_center())
                        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                        .child(trail),
                )
            })
    }
}
