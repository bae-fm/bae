//! What a library's commands can do now, and what the stores of the open library do for them.

use std::{future::Future, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_next_repeat_mode, bridge_words::PlayOutcomeLine, strings::Strings, BridgeConfig,
    BridgeError, BridgePlayOutcome, BridgePlaybackValueState, BridgeRepeatMode,
};
use bae_gpui_bae_kit_services::{
    answer_command, CommandAnswer, Library, LibraryCalls, LibrarySessionHandle, Playback,
    PlaybackReadings, PlaybackSettings, SyncNudges,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::Pasteboard;
use bae_gpui_library_kit::LibraryBrowseSession;
use bae_gpui_services::ui_store::UiStore;
use gpui::{App, Entity, WindowId};

use crate::{app_service::failure_report, menu_command::MenuCommand};

/// The state of the open library's commands, read from its stores, which the menus, their keys and
/// the buttons of the same commands share.
pub(crate) struct LibraryCommands<H: LibrarySessionHandle + LibraryCalls> {
    library: Rc<Library<H>>,
    playback: PlaybackReadings,
    config: Entity<BridgeConfig>,
    browse: Entity<LibraryBrowseSession>,
    ui: Entity<UiStore>,
    self_is_admin: Entity<bool>,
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
        unanswered: UnansweredCount,
    ) -> Self {
        Self { library, playback, config, browse, ui, self_is_admin, unanswered }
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
    /// in the window `window`.
    pub(crate) fn run(
        &self,
        command: &MenuCommand,
        window: WindowId,
        strings: &Entity<Strings>,
        cx: &mut App,
    ) {
        match command {
            MenuCommand::PlayPause => {
                self.library.playback().play_pause(self.playback.now_playing(cx));
            }
            MenuCommand::NextTrack => self.library.playback().next_track(),
            MenuCommand::PreviousTrack => self.library.playback().previous_track(),
            MenuCommand::Mute => {
                let muted = self.required_settings(cx).is_muted;
                self.library.playback().set_muted(!muted);
            }
            MenuCommand::CycleRepeat => {
                let next = bridge_next_repeat_mode(self.required_settings(cx).repeat_mode);
                self.set_repeat_mode(next, window, strings, cx);
            }
            MenuCommand::Repeat(mode) => self.set_repeat_mode(mode.clone(), window, strings, cx),
            MenuCommand::ShuffleLibrary => self.shuffle(window, strings, cx),
            MenuCommand::PauseBetweenSides(enabled) => {
                let write = self.library.playback().set_pause_between_sides(*enabled);
                self.write("set pause between sides", write, window, strings, cx);
            }
            MenuCommand::FullWidth(enabled) => {
                let write = self.library.set_library_full_width(*enabled);
                self.write("set the library's full width", write, window, strings, cx);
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

    fn set_repeat_mode(
        &self,
        mode: BridgeRepeatMode,
        window: WindowId,
        strings: &Entity<Strings>,
        cx: &mut App,
    ) {
        let write = self.library.playback().set_repeat_mode(mode);
        self.write("set the repeat mode", write, window, strings, cx);
    }

    fn write(
        &self,
        operation: &'static str,
        write: impl Future<Output = Result<(), BridgeError>> + 'static,
        window: WindowId,
        strings: &Entity<Strings>,
        cx: &mut App,
    ) {
        let report = failure_report(&self.ui, strings, window);
        // The UI store outlives each view of the menus, and a command goes on once sent.
        self.ui.update(cx, |_, cx| {
            answer_command(&self.unanswered, write, cx, move |_, answer, cx| {
                if let CommandAnswer::Failed(error) = answer {
                    report(operation, &error, cx);
                }
            })
            .detach();
        });
    }

    fn shuffle(&self, window: WindowId, strings: &Entity<Strings>, cx: &mut App) {
        let play = self.library.playback().play_library_shuffled();
        let report = failure_report(&self.ui, strings, window);
        let (ui, strings) = (self.ui.clone(), strings.clone());
        self.ui.update(cx, |_, cx| {
            answer_command(&self.unanswered, play, cx, move |_, answer, cx| match answer {
                CommandAnswer::Returned(outcome) => {
                    show_outcome(outcome, &ui, &strings, window, cx)
                }
                CommandAnswer::Failed(error) => report("shuffle the library", &error, cx),
            })
            .detach();
        });
    }
}

/// Say what a play left out, or that it had nothing to play.
fn show_outcome(
    outcome: BridgePlayOutcome,
    ui: &Entity<UiStore>,
    strings: &Entity<Strings>,
    window: WindowId,
    cx: &mut App,
) {
    if let Some(line) = outcome.shown(strings.read(cx)) {
        ui.update(cx, |ui, cx| ui.show_error(window, line, None, cx));
    }
}
