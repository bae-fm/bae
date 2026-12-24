//! Running the calls a person asks for from a list or the queue, and showing
//! what they answer.

use std::{future::Future, num::NonZeroU32, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::PlayOutcomeLine, strings::Strings, BridgeError, BridgePlayOutcome,
};
use bae_gpui_bae_kit_services::PlaybackStore;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_services::ui_store::{self, UiStore};
use gpui::{App, Entity, Task, Window, WindowId};

/// Says in `window` what a play left out, or that it did not start.
pub fn show_play_outcome(
    outcome: BridgePlayOutcome,
    ui: &Entity<UiStore>,
    strings: &Entity<Strings>,
    window: WindowId,
    cx: &mut App,
) {
    if let Some(shown) = outcome.shown(strings.read(cx)) {
        ui.update(cx, |ui, cx| ui.show_error(window, shown, None, cx));
    }
}

/// Shows a failed call's error.
pub type Report = Rc<dyn Fn(&BridgeError, &mut App)>;

/// Where the calls report: each runs to its end after the list that asked for it
/// closes.
pub struct Commands {
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
    playback_store: Entity<PlaybackStore>,
    unanswered: UnansweredCount,
}

impl Commands {
    pub fn new(
        ui: Entity<UiStore>,
        strings: Entity<Strings>,
        playback_store: Entity<PlaybackStore>,
        unanswered: UnansweredCount,
    ) -> Self {
        Self { ui, strings, playback_store, unanswered }
    }

    /// Shows a failed call's error in `window`.
    pub fn report(&self, window: &Window) -> Report {
        let ui = self.ui.clone();
        let strings = self.strings.clone();
        let window = window.window_handle().window_id();
        Rc::new(move |error, cx| {
            ui_store::show_error(&ui, &strings, window, error, None, cx);
        })
    }

    /// Run a call; `done` takes what it answers, and a failure shows.
    pub fn run<T: 'static>(
        &self,
        call: impl Future<Output = Result<T, BridgeError>> + 'static,
        window: &Window,
        cx: &mut App,
        done: impl FnOnce(T, &mut App) + 'static,
    ) {
        let window = window.window_handle().window_id();
        ui_store::run_command(&self.unanswered, &self.ui, &self.strings, window, call, cx, done)
            .detach();
    }

    /// Run a write the caller already shows as made: a failure shows, and
    /// `returned` hears the write's end with its answer, none when it failed,
    /// so the caller goes back to what is stored.
    pub fn write<T: 'static>(
        &self,
        call: impl Future<Output = Result<T, BridgeError>> + 'static,
        window: &Window,
        cx: &mut App,
        returned: impl FnOnce(Option<T>, &mut App) + 'static,
    ) {
        let report = self.report(window);
        self.run(async move { Ok(call.await) }, window, cx, move |result, cx| {
            let answer = match result {
                Ok(answer) => Some(answer),
                Err(error) => {
                    report(&error, cx);
                    None
                }
            };
            returned(answer, cx);
        });
    }

    /// A play that left something out, or did not start, says so.
    pub fn play(
        &self,
        play: impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + 'static,
        window: &Window,
        cx: &mut App,
    ) {
        let ui = self.ui.clone();
        let strings = self.strings.clone();
        let window_id = window.window_handle().window_id();
        self.run(play, window, cx, move |outcome, cx| {
            show_play_outcome(outcome, &ui, &strings, window_id, cx);
        });
    }

    /// Read what a play plays with `read`, then play it with `play`. Dropping the task before
    /// `read` answers plays nothing.
    pub fn play_read<R: 'static, F>(
        &self,
        read: impl Future<Output = Result<R, BridgeError>> + 'static,
        play: impl FnOnce(R) -> F + 'static,
        window: &Window,
        cx: &mut App,
    ) -> Task<()>
    where
        F: Future<Output = Result<BridgePlayOutcome, BridgeError>> + 'static,
    {
        let ui = self.ui.clone();
        let strings = self.strings.clone();
        let unanswered = self.unanswered.clone();
        let window = window.window_handle().window_id();
        ui_store::run_command(
            &self.unanswered,
            &self.ui,
            &self.strings,
            window,
            read,
            cx,
            move |read, cx| {
                let done_ui = ui.clone();
                let done_strings = strings.clone();
                ui_store::run_command(
                    &unanswered,
                    &ui,
                    &strings,
                    window,
                    play(read),
                    cx,
                    move |outcome, cx| {
                        show_play_outcome(outcome, &done_ui, &done_strings, window, cx);
                    },
                )
                .detach();
            },
        )
    }

    /// Tracks that went into the queue show on the queue button.
    pub fn add(
        &self,
        add: impl Future<Output = Result<Option<NonZeroU32>, BridgeError>> + 'static,
        window: &Window,
        cx: &mut App,
    ) {
        let playback = self.playback_store.clone();
        self.run(add, window, cx, move |added, cx| {
            if let Some(count) = added {
                playback.update(cx, |store, cx| store.publish_queue_items_added(count, cx));
            }
        });
    }
}
