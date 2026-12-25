//! Whether the pointer rests on a track's row.

use std::time::Duration;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use gpui::{Context, Task};

/// How long the pointer rests on a row before the row fills.
const HOVER_DELAY: Duration = Duration::from_millis(50);

/// Whether the pointer has rested on a row. GPUI keeps the row's hover only
/// while frames draw the row, so a row that a scroll takes out of the drawn rows
/// hears no leave: this is kept as element state, for as long as GPUI's.
#[derive(Default)]
pub struct PointerRest {
    fills: bool,
    /// Fills the row once the pointer has rested on it.
    waiting: Option<Task<()>>,
}

impl PointerRest {
    /// Whether the row fills.
    pub fn fills(&self) -> bool {
        self.fills
    }

    /// The pointer came over the row, or left it.
    pub fn follow(&mut self, over: bool, cx: &mut Context<Self>) {
        if over {
            self.waiting = Some(cx.spawn(async move |rest, cx| {
                cx.background_executor().timer(HOVER_DELAY).await;
                // A row that no frame draws any longer fills nothing.
                rest.update_unless_released(cx, |rest, cx| {
                    rest.fills = true;
                    cx.notify();
                });
            }));
        } else {
            self.waiting = None;
            if self.fills {
                self.fills = false;
                cx.notify();
            }
        }
    }
}
