use std::{f32::consts::TAU, time::Duration};

use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace};
use gpui::{
    canvas, div, point, prelude::FluentBuilder, px, Animation, AnimationExt, App, IntoElement,
    LineCap, ParentElement, PathBuilder, PathStyle, RenderOnce, Rgba, SharedString, StrokeOptions,
    Styled, Window,
};

use crate::{progress::progress_indicator, shot_elements::shot_text};

const SPOKES: usize = 8;
const SPINNER_PERIOD: Duration = Duration::from_millis(800);

/// The indeterminate spinner and the label that says what the app is doing.
#[derive(IntoElement)]
pub struct GpuiSpinner {
    label: SharedString,
    shows_label: bool,
    theme: GpuiTheme,
}

impl GpuiSpinner {
    pub fn new(label: impl Into<SharedString>, theme: GpuiTheme) -> Self {
        Self { label: label.into(), shows_label: true, theme }
    }

    pub fn named_only(label: impl Into<SharedString>, theme: GpuiTheme) -> Self {
        Self { label: label.into(), shows_label: false, theme }
    }
}

impl RenderOnce for GpuiSpinner {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let color = self.theme.color(GpuiThemeColor::TEXT_PRIMARY);
        let label = GpuiThemeTextStyle::DETAIL
            .styled_div(true)
            .min_w_0()
            .text_color(self.theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(shot_text(self.label.clone(), cx));

        div()
            .flex()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .child(progress_indicator(
                "spinner-indicator",
                self.label,
                None,
                Spokes { step: 0, color }.with_animation(
                    "spinner",
                    Animation::new(SPINNER_PERIOD).repeat_synced().with_steps(SPOKES),
                    move |_, phase| Spokes { step: (phase * SPOKES as f32) as usize, color },
                ),
                cx,
            ))
            .when(self.shows_label, |spinner| spinner.child(label))
    }
}

#[derive(IntoElement)]
struct Spokes {
    step: usize,
    color: Rgba,
}

impl RenderOnce for Spokes {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let center = bounds.center();
                for spoke in 0..SPOKES {
                    let angle = spoke as f32 * TAU / SPOKES as f32;
                    let direction = point(angle.sin(), -angle.cos());
                    let mut path =
                        PathBuilder::default().with_style(PathStyle::Stroke(StrokeOptions {
                            line_width: 2.,
                            line_cap: LineCap::Round,
                            ..Default::default()
                        }));
                    path.move_to(center + point(px(direction.x * 4.), px(direction.y * 4.)));
                    path.line_to(center + point(px(direction.x * 7.), px(direction.y * 7.)));
                    let fade = (self.step + SPOKES - spoke) % SPOKES;
                    window.paint_path(
                        path.build().expect("two distinct points form a spoke"),
                        self.color.opacity(0.58 - fade as f32 * 0.073),
                    );
                }
            },
        )
        .size(px(16.))
        .flex_shrink_0()
    }
}
