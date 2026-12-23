//! The arc that turns around Play while a track waits on storage.

use std::time::Duration;

use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit_views::{progress_indicator, MotionSettings};
use gpui::{
    px, svg, App, IntoElement, Pixels, RenderOnce, SharedString, Styled, TimedTransformation,
    Transformation, Window,
};

const SIDE: Pixels = px(48.);
const TURN: Duration = Duration::from_secs(1);
/// A quarter of a circle from the right to the top of the square, 2.5 points wide.
const ARC: &[u8] = br#"<svg xmlns="http://www.w3.org/2000/svg" width="48" height="48" viewBox="0 0 48 48"><path d="M24 1.25A22.75 22.75 0 0 1 46.75 24" fill="none" stroke="black" stroke-width="2.5" stroke-linecap="round"/></svg>"#;

/// A quarter circle in the accent that turns once a second, which the window moves without drawing
/// its view again. It stands still under a fixed clock, as in a shot.
#[derive(IntoElement)]
pub(crate) struct StorageWaitArc {
    /// What a screen reader reads for the arc.
    pub label: SharedString,
    pub theme: GpuiTheme,
}

impl RenderOnce for StorageWaitArc {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let arc = svg().data(ARC).size(SIDE).text_color(self.theme.accent());
        let arc = if MotionSettings::for_window(window, cx).is_fixed() {
            arc
        } else {
            arc.with_timed_transformation(TimedTransformation::rotation(
                TURN,
                Transformation::default(),
            ))
        };
        progress_indicator("storage-wait-arc", self.label, None, arc, cx)
    }
}
