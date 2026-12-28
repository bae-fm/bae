//! The fill of a playing line, and the wake that moves it one pixel at a time.

use bae_gpui_bae_kit::{line_clock::LineWake, playback_line::PlaybackLine};
use gpui::{App, Context, Pixels, Window};

/// The share of its track that `line` fills at `now_ms`. With reduced motion it stands where the
/// line says it was.
pub fn playback_fill(line: &PlaybackLine, now_ms: i64, cx: &App) -> f64 {
    line.fill_at(if cx.reduce_motion() { line.at_ms } else { now_ms })
}

/// A view's pending wake for the next pixel that a playing line's fill reaches. The next paint
/// replaces it, and closing the view cancels it.
#[derive(Default)]
pub struct PixelWake(LineWake);

impl PixelWake {
    /// The share of its track that `timeline`, a line and what its clock reads, fills in a paint
    /// of a track `width` wide. Wakes the view once, when the fill's edge reaches its next
    /// physical pixel. No wake stays pending while the edge stands, or with no line.
    pub fn paint<T: 'static>(
        &mut self,
        timeline: Option<(&PlaybackLine, i64)>,
        width: Pixels,
        window: &Window,
        cx: &Context<T>,
    ) -> Option<f32> {
        self.0.cancel();
        let (line, now_ms) = timeline?;
        let fill = playback_fill(line, now_ms, cx) as f32;
        // A window that the desktop does not show rests, and draws again once it shows.
        if !cx.reduce_motion() && window.is_visible() {
            let width = f32::from(width) * window.scale_factor();
            if let Some(at) = line.next_pixel_at(now_ms, width) {
                self.0.schedule(at, now_ms, cx, |_, cx| cx.notify());
            }
        }
        Some(fill)
    }
}
