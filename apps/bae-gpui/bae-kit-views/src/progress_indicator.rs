use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, ElementId, InteractiveElement, IntoElement,
    ParentElement, Role, SharedString, StatefulInteractiveElement,
};

use crate::shot_elements::{observed, Role as ShotRole, Semantics};

/// Give a bar or spinner the same name in accessibility and screenshot records.
pub fn progress_indicator(
    id: impl Into<ElementId>,
    label: SharedString,
    fraction: Option<f32>,
    graphic: impl IntoElement,
    cx: &App,
) -> AnyElement {
    let percent = fraction.map(|fraction| f64::from(fraction * 100.));
    let mut semantics = Semantics::new(ShotRole::Progress, "ProgressIndicator");
    semantics.label = Some(label.to_string());
    semantics.value = percent.map(|percent| percent.round().to_string());
    observed(
        div()
            .id(id)
            .role(Role::ProgressIndicator)
            .aria_label(label)
            .when_some(percent, |indicator, percent| {
                indicator
                    .aria_min_numeric_value(0.)
                    .aria_max_numeric_value(100.)
                    .aria_numeric_value(percent)
            })
            .child(graphic),
        semantics,
        cx,
    )
}
