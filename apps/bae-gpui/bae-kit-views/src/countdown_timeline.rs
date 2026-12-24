use std::time::{Duration, SystemTime};

use bae_gpui_bae_kit::BridgeCountdown;
use gpui::{Context, Task};

/// A countdown label starts this task when it shows and drops it when it leaves.
pub struct CountdownTimeline {
    countdown: BridgeCountdown,
    seconds: u64,
    _ticks: Option<Task<()>>,
}

impl CountdownTimeline {
    pub fn new(countdown: BridgeCountdown, now: SystemTime, cx: &Context<Self>) -> Self {
        let remaining = countdown.until.duration_since(now).unwrap_or(Duration::ZERO);
        let (seconds, first_tick) = seconds_and_tick(remaining);
        let clock = cx.background_executor().clone();
        let start = clock.now();
        let ticks = first_tick.map(|mut next| {
            cx.spawn(async move |owner, cx| loop {
                let timer = cx.update(|app| {
                    #[cfg(debug_assertions)]
                    let timer =
                        crate::test_work::TestWork::countdown(app, "Update countdown label", next);
                    #[cfg(not(debug_assertions))]
                    let timer = (app.background_executor().timer(next), ());
                    timer
                });
                let (wait, _pending) = timer;
                wait.await;
                let remaining =
                    remaining.saturating_sub(clock.now().saturating_duration_since(start));
                let (seconds, next_tick) = seconds_and_tick(remaining);
                let updated = owner.update(cx, |timeline, cx| {
                    if timeline.seconds != seconds {
                        timeline.seconds = seconds;
                        cx.notify();
                    }
                });
                #[cfg(debug_assertions)]
                drop(_pending);
                let Some(delay) = next_tick.filter(|_| updated.is_ok()) else { break };
                next = delay;
            })
        });
        Self { countdown, seconds, _ticks: ticks }
    }

    pub fn seconds(&self) -> u64 {
        self.seconds
    }

    pub fn line(&self, strings: &bae_gpui_bae_kit::strings::Strings) -> String {
        use bae_gpui_bae_kit::bridge_words::CountdownWords;
        self.countdown.line_with_seconds(self.seconds, strings)
    }
}

fn seconds_and_tick(remaining: Duration) -> (u64, Option<Duration>) {
    let fractional = remaining.subsec_nanos();
    let seconds = remaining.as_secs() + u64::from(fractional != 0);
    let next = if fractional != 0 {
        Duration::from_nanos(fractional.into())
    } else {
        Duration::from_secs(1)
    };
    (seconds, (seconds != 0).then_some(next))
}
