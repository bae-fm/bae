use bae_gpui_bae_kit::theme::{
    GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeOpacity, ThemeSize, ThemeSpace,
};
use bae_gpui_bae_kit_views::{
    choice_group::{Choice, ChoiceGroup},
    control::{over, symbol},
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, IntoElement, ParentElement, SharedString,
    Styled, Window,
};

pub struct Segment {
    pub choice: Choice,
    pub icon: Option<&'static str>,
}

pub struct GpuiSegmentedControl {
    pub group: ChoiceGroup,
    pub segments: Vec<Segment>,
    pub fills_width: bool,
}

impl GpuiSegmentedControl {
    pub fn element(
        self,
        choose: impl Fn(&SharedString, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Self { group, segments, fills_width } = self;
        let direction = group.direction;
        let theme = group.theme;
        let opacity = if group.enabled { 1. } else { ThemeOpacity::OFF };
        let selection = over(
            theme.color(GpuiThemeColor::HOVER).opacity(opacity),
            theme.color(GpuiThemeColor::HAIRLINE_STRONG).opacity(opacity),
        );
        // The group applies opacity when it paints the combined selection fill.
        let selection = selection.alpha(selection.a / opacity);
        let track = direction
            .row(div())
            .h(ThemeSize::HIT_TARGET)
            .p(px(3.))
            .rounded_full()
            .bg(theme.surfaces().tile)
            .when(fills_width, |view| view.w_full());
        let control = group.element(
            track,
            segments.iter().map(|segment| segment.choice.clone()).collect(),
            |index, choice, selected| {
                direction
                    .row(GpuiThemeTextStyle::BODY.styled_div(true))
                    .gap(ThemeSpace::INLINE)
                    .items_center()
                    .px(px(13.))
                    .rounded_full()
                    .border_1()
                    .border_color(gpui::transparent_black())
                    .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                    .when(selected, |view| view.bg(selection))
                    .when_some(segments[index].icon, |view, icon| {
                        view.child(symbol(
                            icon,
                            GpuiThemeIcon::SMALL.symbol_size(),
                            theme.color(GpuiThemeColor::TEXT_PRIMARY),
                        ))
                    })
                    .child(direction.line(&choice.label))
            },
            choose,
            window,
            cx,
        );
        if fills_width {
            return control;
        }
        // A column stretches its children, so a control that keeps its own width sits in a
        // row.
        direction.row(div()).child(control).into_any_element()
    }
}
