//! What a library's commands can do now, and what the stores of the open library do for them.

use std::{future::Future, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_next_repeat_mode, strings::Strings, BridgeConfig, BridgeError, BridgePlaybackValueState,
    BridgeRepeatMode,
};
use bae_gpui_bae_kit_services::{
    Library, LibraryCalls, LibrarySessionHandle, NowPlaying, Playback, PlaybackReadings,
    PlaybackSettings, SyncNudges,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::Pasteboard;
use bae_gpui_library_kit::{show_play_outcome, LibraryBrowseSession};
use bae_gpui_services::ui_store::{self, UiStore};
use gpui::{App, Entity, Window};

use crate::{diagnostics::log_failure, menu_command::MenuCommand};

/// The state of the open library's commands, read from its stores, which the menus, their keys and
/// the buttons of the same commands share.
pub(crate) struct LibraryCommands<H: LibrarySessionHandle + LibraryCalls> {
    library: Rc<Library<H>>,
    playback: PlaybackReadings,
    config: Entity<BridgeConfig>,
    browse: Entity<LibraryBrowseSession>,
    ui: Entity<UiStore>,
    self_is_admin: Entity<bool>,
    strings: Entity<Strings>,
    unanswered: UnansweredCount,
}

impl<H: LibrarySessionHandle + LibraryCalls> LibraryCommands<H> {
    pub(crate) fn new(
        library: Rc<Library<H>>,
        playback: PlaybackReadings,
        config: Entity<BridgeConfig>,
        browse: Entity<LibraryBrowseSession>,
        ui: Entity<UiStore>,
        self_is_admin: Entity<bool>,
        strings: Entity<Strings>,
        unanswered: UnansweredCount,
    ) -> Self {
        Self { library, playback, config, browse, ui, self_is_admin, strings, unanswered }
    }

    /// Whether `command`, one that acts on the library, can be used now.
    pub(crate) fn enabled(&self, command: &MenuCommand, cx: &App) -> bool {
        match command {
            MenuCommand::RenameLibrary => *self.self_is_admin.read(cx),
            MenuCommand::GoToNowPlaying => {
                !matches!(self.playback.now_playing(cx), BridgePlaybackValueState::Stopped)
            }
            MenuCommand::Mute | MenuCommand::CycleRepeat | MenuCommand::Repeat(_) => {
                self.playback_settings(cx).is_some()
            }
            MenuCommand::ShuffleLibrary => self.browse.read(cx).can_shuffle(cx) == Some(true),
            _ => true,
        }
    }

    /// Whether `command`'s line has its check mark.
    pub(crate) fn checked(&self, command: &MenuCommand, cx: &App) -> bool {
        match command {
            MenuCommand::Browse(mode) => self.ui.read(cx).library_browser_mode() == *mode,
            MenuCommand::FullWidth(_) => self.config.read(cx).library_full_width,
            MenuCommand::PauseBetweenSides(_) => self.config.read(cx).pause_between_sides,
            MenuCommand::Repeat(mode) => {
                self.playback_settings(cx).is_some_and(|settings| settings.repeat_mode == *mode)
            }
            _ => false,
        }
    }

    /// Carry out `command`, which the stores can do with no window of its own, and show a failure
    /// in `window`.
    pub(crate) fn run(&self, command: &MenuCommand, window: &Window, cx: &mut App) {
        match command {
            MenuCommand::PlayPause => {
                let now_playing = self.playback.now_playing(cx);
                self.library.playback().set_playing(now_playing, !now_playing.is_playing());
            }
            MenuCommand::NextTrack => self.library.playback().next_track(),
            MenuCommand::PreviousTrack => self.library.playback().previous_track(),
            MenuCommand::Mute => {
                let muted = self.required_settings(cx).is_muted;
                let write = self.library.playback().set_muted(!muted);
                self.call("Mute or unmute", write, window, cx, |(), _| {});
            }
            MenuCommand::CycleRepeat => {
                let next = bridge_next_repeat_mode(self.required_settings(cx).repeat_mode);
                self.set_repeat_mode(next, window, cx);
            }
            MenuCommand::Repeat(mode) => self.set_repeat_mode(mode.clone(), window, cx),
            MenuCommand::ShuffleLibrary => self.shuffle(window, cx),
            MenuCommand::PauseBetweenSides(enabled) => {
                let write = self.library.playback().set_pause_between_sides(*enabled);
                self.call("Set pause between sides", write, window, cx, |(), _| {});
            }
            MenuCommand::FullWidth(enabled) => {
                let write = self.library.set_library_full_width(*enabled);
                self.call("Set the library's full width", write, window, cx, |(), _| {});
            }
            MenuCommand::Browse(mode) => self.ui.update(cx, |ui, cx| {
                ui.navigate_to_library_root(cx);
                ui.set_library_browser_mode(*mode, cx);
            }),
            MenuCommand::ToggleQueue => self.ui.update(cx, |ui, cx| ui.toggle_side_pane(cx)),
            MenuCommand::SyncNow => self.library.sync().trigger_sync(),
            MenuCommand::CopyLibraryId => {
                let id = self.config.read(cx).library_id.clone();
                Pasteboard::copy(&id, cx);
            }
            _ => unreachable!("{command:?} is not one that the library's stores carry out"),
        }
    }

    fn playback_settings(&self, cx: &App) -> Option<PlaybackSettings> {
        self.playback.settings(cx)
    }

    /// How playback is set, which the commands that go from it can be used only once core has said.
    fn required_settings(&self, cx: &App) -> PlaybackSettings {
        self.playback_settings(cx).expect("a playback setting command ran before core said them")
    }

    fn set_repeat_mode(&self, mode: BridgeRepeatMode, window: &Window, cx: &mut App) {
        let write = self.library.playback().set_repeat_mode(mode);
        self.call("Set the repeat mode", write, window, cx, |(), _| {});
    }

    fn shuffle(&self, window: &Window, cx: &mut App) {
        let play = self.library.playback().play_library_shuffled();
        let (ui, strings) = (self.ui.clone(), self.strings.clone());
        let window_id = window.window_handle().window_id();
        self.call("Shuffle the library", play, window, cx, move |outcome, cx| {
            show_play_outcome(outcome, &ui, &strings, window_id, cx);
        });
    }

    /// Make `call`, which goes on whether or not the menus stay. A failure of `operation` is
    /// logged and shown in `window`.
    fn call<T: 'static>(
        &self,
        operation: &'static str,
        call: impl Future<Output = Result<T, BridgeError>> + 'static,
        window: &Window,
        cx: &mut App,
        done: impl FnOnce(T, &mut App) + 'static,
    ) {
        let window = window.window_handle().window_id();
        let call = async move { call.await.inspect_err(|error| log_failure(operation, error)) };
        ui_store::run_command(&self.unanswered, &self.ui, &self.strings, window, call, cx, done)
            .detach();
    }
}
