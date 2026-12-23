use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{AccentChoice, GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
};
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, ElementId, Entity, IntoElement,
    ParentElement, SharedString, Styled, Window,
};

use crate::choice_group::{Choice, ChoiceGroup};

pub struct GpuiAccentPicker;

impl GpuiAccentPicker {
    pub fn element(
        id: impl Into<ElementId>,
        selected: AccentChoice,
        theme: GpuiTheme,
        strings: &Entity<Strings>,
        select: impl Fn(AccentChoice, &mut Window, &mut App) + 'static,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let strings = strings.read(cx);
        let direction = TextDirection::translated(strings);
        let choices = AccentChoice::CHOICES
            .iter()
            .map(|&accent| Choice::new(accent.key(), accent_name(accent, strings)))
            .collect::<Vec<_>>();
        // The chosen swatch already says its name, so a shot records it there alone.
        let name = accent_name(selected, strings);
        let name = GpuiThemeTextStyle::BODY
            .styled_div(true)
            .font(GpuiThemeTextStyle::BODY.font_for(strings.locales().translation()))
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .whitespace_nowrap()
            .child(SharedString::from(direction.line(&name)));
        let group = ChoiceGroup {
            id: id.into(),
            label: text!(strings, Appearance, "Accent").into(),
            selected: Some(selected.key().into()),
            enabled: true,
            direction,
            theme,
        };
        let swatches = group.element(
            direction.row(div()).items_center().gap(ThemeSpace::RELATED),
            choices,
            |index, _, selected| {
                div()
                    .relative()
                    .size(px(18.))
                    .flex_none()
                    .rounded_full()
                    .bg(AccentChoice::CHOICES[index].colors().fill)
                    .when(selected, |swatch| {
                        swatch.child(
                            div()
                                .absolute()
                                .inset(px(-3.5))
                                .rounded_full()
                                .border(px(1.5))
                                .border_color(theme.color(GpuiThemeColor::TEXT_PRIMARY)),
                        )
                    })
            },
            move |id, window, cx| {
                let accent = AccentChoice::from_key(id.as_ref())
                    .expect("selection names an accent in the picker");
                select(accent, window, cx);
            },
            window,
            cx,
        );
        direction
            .row(div())
            .items_center()
            .gap(ThemeSpace::RELATED + ThemeSpace::COMPACT)
            .child(name)
            .child(swatches)
            .into_any_element()
    }
}

fn accent_name(accent: AccentChoice, strings: &Strings) -> gpui::SharedString {
    match accent {
        AccentChoice::Blue => text!(strings, Appearance, "Blue"),
        AccentChoice::Orchid => text!(strings, Appearance, "Orchid"),
        AccentChoice::Pink => text!(strings, Appearance, "Pink"),
        AccentChoice::Lime => text!(strings, Appearance, "Lime"),
        AccentChoice::Mint => text!(strings, Appearance, "Mint"),
        AccentChoice::Sky => text!(strings, Appearance, "Sky"),
    }
    .into()
}
