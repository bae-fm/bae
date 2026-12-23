//! Running the calls a person asks for from a list or the queue, and showing
//! what they answer.

use std::{future::Future, num::NonZeroU32, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::PlayOutcomeLine, strings::Strings, BridgeError, BridgePlayOutcome,
};
use bae_gpui_bae_kit_services::PlaybackStore;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_services::ui_store::{self, UiStore};
use gpui::{App, Entity, Window};

/// Shows a failed call's error.
pub(crate) type Report = Rc<dyn Fn(&BridgeError, &mut App)>;

/// Where the calls report: each runs to its end after the list that asked for it
/// closes.
pub(crate) struct Commands {
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
    playback_store: Entity<PlaybackStore>,
    unanswered: UnansweredCount,
}

impl Commands {
    pub(crate) fn new(
        ui: Entity<UiStore>,
        strings: Entity<Strings>,
        playback_store: Entity<PlaybackStore>,
        unanswered: UnansweredCount,
    ) -> Self {
        Self { ui, strings, playback_store, unanswered }
    }

    /// Shows a failed call's error in `window`.
    pub(crate) fn report(&self, window: &Window) -> Report {
        let ui = self.ui.clone();
        let strings = self.strings.clone();
        let window = window.window_handle().window_id();
        Rc::new(move |error, cx| {
            ui_store::show_error(&ui, &strings, window, error, None, cx);
        })
    }

    /// Run a call; `done` takes what it answers, and a failure shows.
    pub(crate) fn run<T: 'static>(
        &self,
        call: impl Future<Output = Result<T, BridgeError>> + 'static,
        window: &Window,
        cx: &mut App,
        done: impl FnOnce(T, &mut App) + 'static,
    ) {
        let report = self.report(window);
        let mut command = self.unanswered.command();
        cx.spawn(async move |cx| {
            let answer = command.run(call).await;
            cx.update(|cx| match answer {
                Ok(value) => done(value, cx),
                Err(error) => report(&error, cx),
            });
            drop(command);
        })
        .detach();
    }

    /// A play that left something out, or did not start, says so.
    pub(crate) fn play(
        &self,
        play: impl Future<Output = Result<BridgePlayOutcome, BridgeError>> + 'static,
        window: &Window,
        cx: &mut App,
    ) {
        let ui = self.ui.clone();
        let strings = self.strings.clone();
        let window_id = window.window_handle().window_id();
        self.run(play, window, cx, move |outcome, cx| {
            if let Some(shown) = outcome.shown(strings.read(cx)) {
                ui.update(cx, |ui, cx| ui.show_error(window_id, shown, None, cx));
            }
        });
    }

    /// Tracks that went into the queue show on the queue button.
    pub(crate) fn add(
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
