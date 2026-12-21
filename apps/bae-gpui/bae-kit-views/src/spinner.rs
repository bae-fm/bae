use std::{f32::consts::TAU, time::Duration};

use bae_gpui_bae_kit::theme::{Theme, ThemeSpace, ThemeText};
use gpui::{
    canvas, div, point, px, Animation, AnimationExt, App, IntoElement, LineCap, ParentElement,
    PathBuilder, PathStyle, RenderOnce, SharedString, StrokeOptions, Styled, Window,
};

const SPOKES: usize = 8;
const SPINNER_PERIOD: Duration = Duration::from_millis(800);

/// The indeterminate spinner and the label that says what the app is doing.
#[derive(IntoElement)]
pub struct GpuiSpinner {
    label: SharedString,
}

impl GpuiSpinner {
    pub fn new(label: impl Into<SharedString>) -> Self {
        Self { label: label.into() }
    }
}

impl RenderOnce for GpuiSpinner {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let appearance = window.appearance();
        let detail = ThemeText::DETAIL;
        let label = div()
            .min_w_0()
            .text_color(Theme::TEXT_SECONDARY.resolve(appearance))
            .font_family(detail.family)
            .text_size(detail.size)
            .font_weight(detail.weight)
            .child(self.label);
        let label = match detail.line_height {
            Some(height) => label.line_height(height),
            None => label,
        };

        div()
            .flex()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .child(Spokes { step: 0 }.with_animation(
                "spinner",
                Animation::new(SPINNER_PERIOD).repeat_synced().with_steps(SPOKES),
                |_, phase| Spokes { step: (phase * SPOKES as f32) as usize },
            ))
            .child(label)
    }
}

#[derive(IntoElement)]
struct Spokes {
    step: usize,
}

impl RenderOnce for Spokes {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let color = Theme::TEXT_PRIMARY.resolve(window.appearance());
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
                        color.opacity(0.58 - fade as f32 * 0.073),
                    );
                }
            },
        )
        .size(px(16.))
        .flex_shrink_0()
    }
}
