use std::time::{Duration, SystemTime};

use bae_bridge_playback::bridge_next_clock_change;
pub use bae_bridge_playback::BridgeClockFaces;
use gpui::{Context, Task};

use crate::playback_line::PlaybackLine;
use crate::unless_released::UpdateUnlessReleased;

/// The clock a view reads a playback line against, in milliseconds since the Unix epoch.
pub type LineNow = std::rc::Rc<dyn Fn() -> i64>;

pub fn line_now_ms() -> i64 {
    line_millis(SystemTime::now())
}

/// `time` in milliseconds since the Unix epoch, as a playback line counts.
pub fn line_millis(time: SystemTime) -> i64 {
    let time = jiff::Timestamp::try_from(time).expect("the computer's clock is in jiff's years");
    time.as_millisecond()
}

/// A view's pending wake for a time on a line's clock. The next one replaces it, and closing the
/// view cancels it.
#[derive(Default)]
pub struct LineWake(Option<Task<()>>);

impl LineWake {
    pub fn cancel(&mut self) {
        self.0 = None;
    }

    /// Call `wake` on the view once its line's clock, which reads `now_ms`, reaches `at_ms`.
    pub fn schedule<T: 'static>(
        &mut self,
        at_ms: i64,
        now_ms: i64,
        cx: &Context<T>,
        wake: impl FnOnce(&mut T, &mut Context<T>) + 'static,
    ) {
        let delay = Duration::from_millis(at_ms.max(now_ms).abs_diff(now_ms));
        let timer = cx.background_executor().timer(delay);
        self.0 = Some(cx.spawn(async move |owner, cx| {
            timer.await;
            owner.update_unless_released(cx, wake);
        }));
    }
}

/// A label's pending wake at the next change of its clock. A new line or a closed label cancels
/// the old wake.
#[derive(Default)]
pub struct LineTicker(LineWake);

impl LineTicker {
    pub fn schedule<T: 'static>(
        &mut self,
        line: Option<&PlaybackLine>,
        faces: BridgeClockFaces,
        now_ms: i64,
        cx: &Context<T>,
        tick: impl FnOnce(&mut T, &mut Context<T>) + 'static,
    ) {
        self.0.cancel();
        let Some(line) = line.filter(|line| line.moving) else { return };
        let position = line.position_at(now_ms);
        let Some(next) = bridge_next_clock_change(position, line.duration_ms, faces) else {
            return;
        };
        self.0.schedule(line.time_at(next), now_ms, cx, tick);
    }
}

#[cfg(test)]
mod tests {
    use std::time::UNIX_EPOCH;

    use super::*;

    #[test]
    fn a_clock_set_before_1970_counts_below_zero() {
        assert_eq!(line_millis(UNIX_EPOCH - Duration::from_millis(1500)), -1500);
    }
}
