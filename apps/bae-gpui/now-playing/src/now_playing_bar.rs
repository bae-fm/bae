//! The docked playback strip's layout: the Mac's `MacNowPlayingBar`.

use bae_gpui_bae_kit::theme::{GpuiTheme, ThemeRadius, ThemeSpace};
use bae_gpui_bae_kit_views::GpuiDivider;
use bae_gpui_components::WindowFrame;
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, InteractiveElement, IntoElement,
    ParentElement, Pixels, RenderOnce, Styled, Window,
};

/// The width of the transport and the seek bar in the middle.
const CENTRE: Pixels = px(460.);

/// The track at the left, the transport over the seek bar in the middle, then casting, the queue
/// button and the volume. `GpuiNowPlayingBarContainer` makes each part.
#[derive(IntoElement)]
pub(crate) struct GpuiNowPlayingBar {
    pub track: AnyElement,
    pub transport: AnyElement,
    pub progress: AnyElement,
    /// `None` while casting is off in Settings.
    pub cast: Option<AnyElement>,
    pub queue: AnyElement,
    pub volume: AnyElement,
    pub theme: GpuiTheme,
}

impl RenderOnce for GpuiNowPlayingBar {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let row = div()
            .flex()
            .items_center()
            .gap(ThemeSpace::SECTION)
            .py(ThemeSpace::GROUP)
            .px(ThemeSpace::SECTION)
            // In a narrow window the track gives up its room: the right side never narrows past
            // its controls.
            .child(div().flex_1().min_w_0().child(self.track))
            .child(
                div()
                    .flex_none()
                    .w(CENTRE)
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::RELATED)
                    .child(self.transport)
                    .child(self.progress),
            )
            .child(
                div()
                    .flex_1()
                    .flex()
                    .justify_end()
                    .items_center()
                    .gap(ThemeSpace::GROUP)
                    .children(self.cast)
                    .child(self.queue)
                    .child(self.volume),
            );
        // Docked in the window's bottom row, so a flat surface with a hairline along its top.
        // The hairline is drawn over the row's padding and takes no room from it.
        let hairline = GpuiDivider::horizontal().element(self.theme, window);
        div()
            .debug_selector(|| "now-playing-bar".into())
            .when(WindowFrame::for_window(window).rounds_corners(), |bar| {
                bar.rounded_b(ThemeRadius::WINDOW)
            })
            .relative()
            .w_full()
            .flex_none()
            .bg(self.theme.surfaces().surface)
            .child(row)
            .child(div().absolute().top_0().left_0().right_0().child(hairline))
    }
}
