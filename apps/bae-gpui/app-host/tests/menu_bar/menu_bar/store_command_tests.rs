//! The commands that the menus carry out over the library's stores and the window.

use bae_gpui::MenuCommand;
use bae_gpui_bae_kit::{
    capture_warn_logs, restore_preference::GpuiRestorePreference, BridgeError, BridgeErrorCategory,
    BridgeLoadingTrack, BridgePlayOutcome, BridgePlaybackPauseReason, BridgePlaybackValueState,
    BridgeRepeatMode,
};
use bae_gpui_fake_core::{fake_current_track, FakeBridgeHost, FakeLibrary, RecordedCall};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{AnyWindowHandle, TestAppContext};

use super::{handlers, library, open_menu_bar, Handled, MenuWindow};
use crate::FakeApp;

/// The app over `library`, with a menu window, and the calls that core took before the test's
/// command.
struct Chosen {
    app: FakeApp,
    menu: MenuWindow,
    before: usize,
}

impl Chosen {
    async fn over(library: FakeLibrary) -> Self {
        let mut app = FakeApp::open(FakeBridgeHost::with_library(library)).await;
        app.settle().unwrap();
        let menu = open_menu_bar(&mut app, handlers(&Handled::default())).await;
        let before = app.host.line.calls().len();
        Self { app, menu, before }
    }

    fn choose(&mut self, title: &'static str, words: &str) {
        self.menu.choose(&mut self.app, title, words);
    }

    /// The calls that core took since the menu window opened.
    fn calls(&self) -> Vec<RecordedCall> {
        self.app.host.line.calls().split_off(self.before)
    }
}

/// Choosing the line that starts with `words` under `title`, over `library`, makes `call`, and the
/// menu closes and leaves the window as it was.
async fn choosing_calls(
    library: FakeLibrary,
    title: &'static str,
    words: &str,
    call: RecordedCall,
) {
    let mut chosen = Chosen::over(library).await;
    let before = chosen.menu.input.painted_words();
    chosen.choose(title, words);
    assert_eq!(chosen.calls(), [call]);
    assert_eq!(chosen.menu.input.painted_words(), before);
    chosen.app.finish();
}

/// [`library`], whose playback settings take each write and whose plays answer `outcome`.
fn answering(outcome: BridgePlayOutcome) -> FakeLibrary {
    let mut library = library();
    library.playback_write = Some(Ok(()));
    library.play = Some(Ok(outcome));
    library
}

#[gpui::test]
async fn play_pause_in_the_menu_resumes_a_paused_track(_cx: &mut TestAppContext) {
    let mut library = library();
    library.playback = BridgePlaybackValueState::Paused {
        track: fake_current_track("track-1"),
        reason: BridgePlaybackPauseReason::Manual,
    };
    choosing_calls(library, "menu-title-4", "play", RecordedCall::new("resume", "")).await;
}

#[gpui::test]
async fn play_pause_in_the_menu_pauses_a_playing_track(_cx: &mut TestAppContext) {
    let mut library = library();
    library.playback = BridgePlaybackValueState::Playing { track: fake_current_track("track-1") };
    choosing_calls(library, "menu-title-4", "play", RecordedCall::new("pause", "")).await;
}

#[gpui::test]
async fn play_pause_in_the_menu_pauses_a_loading_track(_cx: &mut TestAppContext) {
    let mut library = library();
    let track = BridgeLoadingTrack::Prepared { track: fake_current_track("track-1") };
    library.playback = BridgePlaybackValueState::Loading { track, waits_on_storage: false };
    choosing_calls(library, "menu-title-4", "play", RecordedCall::new("pause", "")).await;
}

#[gpui::test]
async fn play_pause_in_the_menu_does_nothing_when_stopped(_cx: &mut TestAppContext) {
    let mut library = library();
    library.playback = BridgePlaybackValueState::Stopped;
    let mut chosen = Chosen::over(library).await;
    chosen.choose("menu-title-4", "play");
    assert!(chosen.calls().is_empty());
    chosen.app.finish();
}

#[gpui::test]
async fn next_track_in_the_menu_skips_ahead(_cx: &mut TestAppContext) {
    let call = RecordedCall::new("next_track", "");
    choosing_calls(library(), "menu-title-4", "next", call).await;
}

#[gpui::test]
async fn previous_track_in_the_menu_skips_back(_cx: &mut TestAppContext) {
    let call = RecordedCall::new("previous_track", "");
    choosing_calls(library(), "menu-title-4", "previous", call).await;
}

#[gpui::test]
async fn mute_in_the_menu_mutes(_cx: &mut TestAppContext) {
    let call = RecordedCall::new("set_muted", "true");
    choosing_calls(library(), "menu-title-4", "mute", call).await;
}

#[gpui::test]
async fn cycle_repeat_mode_in_the_menu_sets_the_next_mode(_cx: &mut TestAppContext) {
    let call = RecordedCall::new("set_repeat_mode", "Off");
    choosing_calls(answering(BridgePlayOutcome::Playing), "menu-title-4", "cycle", call).await;
}

#[gpui::test]
async fn a_repeat_mode_in_the_submenu_sets_it(_cx: &mut TestAppContext) {
    let mut chosen = Chosen::over(answering(BridgePlayOutcome::Playing)).await;
    let (app, menu) = (&mut chosen.app, &mut chosen.menu);
    app.counted(WorkBudget::discrete("Open a menu of the bar"), |_| {
        menu.input.click("menu-title-4")
    });
    menu.input.type_text("repeat");
    app.settle().unwrap();
    app.counted(WorkBudget::discrete("Open a submenu"), |_| menu.input.shortcut("right"));
    app.counted(WorkBudget::discrete("Move to the next line"), |_| menu.input.shortcut("down"));
    app.counted(WorkBudget::discrete("Choose a command in a menu"), |_| {
        menu.input.shortcut("enter")
    });
    let mode = format!("{:?}", BridgeRepeatMode::Context);
    assert_eq!(chosen.calls(), [RecordedCall::new("set_repeat_mode", &mode)]);
    chosen.app.finish();
}

#[gpui::test]
async fn a_repeat_mode_that_cannot_be_saved_says_so(_cx: &mut TestAppContext) {
    let mut library = library();
    let failure = BridgeError::diagnostic(BridgeErrorCategory::DatabaseDamaged, "x");
    library.playback_write = Some(Err(failure));
    let mut chosen = Chosen::over(library).await;
    chosen.menu.input.activate_accessibility();
    let log = capture_warn_logs(|| chosen.choose("menu-title-4", "cycle"));
    assert_eq!(chosen.calls(), [RecordedCall::new("set_repeat_mode", "Off")]);
    let shown = chosen.menu.input.alert_message();
    assert_eq!(shown.as_deref(), Some("Something went wrong reading your library."));
    assert!(log.contains(r#"operation="Set the repeat mode""#), "{log}");
    chosen.app.finish();
}

#[gpui::test]
async fn pause_between_sides_in_the_menu_clears_its_mark(_cx: &mut TestAppContext) {
    let mut chosen = Chosen::over(library()).await;
    chosen.choose("menu-title-4", "pause");
    // The config read pulls its next answer once the write's has arrived.
    let write = RecordedCall::new("set_pause_between_sides", "false");
    assert_eq!(chosen.calls(), [write, RecordedCall::new("subscribe_config.next", "")]);
    assert!(!chosen.menu.state(&mut chosen.app, MenuCommand::PauseBetweenSides(true)).checked);
    chosen.app.finish();
}

#[gpui::test]
async fn restore_on_launch_in_the_menu_marks_and_saves_the_choice(_cx: &mut TestAppContext) {
    let mut chosen = Chosen::over(library()).await;
    let line = MenuCommand::RestoreOnLaunch(true);
    assert!(!chosen.menu.state(&mut chosen.app, line.clone()).checked);
    chosen.choose("menu-title-4", "restore");
    assert!(chosen.calls().is_empty());
    assert!(chosen.menu.state(&mut chosen.app, line).checked);
    assert!(GpuiRestorePreference::open(chosen.app.preferences_folder()).on());
    chosen.app.finish();
}

#[gpui::test]
async fn shuffle_library_in_the_menu_plays_the_library(_cx: &mut TestAppContext) {
    let call = RecordedCall::new("play_library_shuffled", "");
    choosing_calls(answering(BridgePlayOutcome::Playing), "menu-title-4", "shuffle", call).await;
}

#[gpui::test]
async fn a_shuffle_with_nothing_to_play_says_so(_cx: &mut TestAppContext) {
    let mut chosen = Chosen::over(answering(BridgePlayOutcome::NothingToPlay)).await;
    chosen.menu.input.activate_accessibility();
    chosen.choose("menu-title-4", "shuffle");
    assert_eq!(chosen.calls(), [RecordedCall::new("play_library_shuffled", "")]);
    let shown = chosen.menu.input.alert_message();
    assert_eq!(shown.as_deref(), Some("There are no tracks to play."));
    chosen.app.finish();
}

#[gpui::test]
async fn full_width_library_in_the_menu_clears_its_mark(_cx: &mut TestAppContext) {
    let mut chosen = Chosen::over(library()).await;
    chosen.choose("menu-title-3", "full");
    // The config read pulls its next answer once the write's has arrived.
    let write = RecordedCall::new("set_library_full_width", "false");
    assert_eq!(chosen.calls(), [write, RecordedCall::new("subscribe_config.next", "")]);
    assert!(!chosen.menu.state(&mut chosen.app, MenuCommand::FullWidth(true)).checked);
    chosen.app.finish();
}

#[gpui::test]
async fn sync_now_in_the_menu_syncs(_cx: &mut TestAppContext) {
    let call = RecordedCall::new("trigger_sync", "");
    choosing_calls(library(), "menu-title-1", "sync", call).await;
}

#[gpui::test]
async fn copy_library_id_in_the_menu_copies_it(_cx: &mut TestAppContext) {
    let mut chosen = Chosen::over(library()).await;
    chosen.choose("menu-title-1", "copy");
    let copied = chosen.app.cx.update(|cx| cx.read_from_clipboard()).and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some("library-1"));
    assert!(chosen.calls().is_empty());
    chosen.app.finish();
}

#[gpui::test]
async fn f11_enters_full_screen_and_leaves_it(_cx: &mut TestAppContext) {
    let mut chosen = Chosen::over(library()).await;
    let (app, menu) = (&mut chosen.app, &mut chosen.menu);
    for full_screen in [true, false] {
        app.counted(WorkBudget::discrete("Toggle full screen"), |_| menu.input.shortcut("f11"));
        let is_full_screen = menu.input.visual.update(|window, _| window.is_fullscreen());
        assert_eq!(is_full_screen, full_screen);
    }
    chosen.app.finish();
}

#[gpui::test]
async fn the_window_menu_brings_another_window_forward(_cx: &mut TestAppContext) {
    let mut chosen = Chosen::over(library()).await;
    let app_window: AnyWindowHandle = chosen.app.root.into();
    let (app, menu) = (&mut chosen.app, &mut chosen.menu);
    app.counted(WorkBudget::discrete("Open a menu of the bar"), |_| {
        menu.input.click("menu-title-5")
    });
    menu.input.type_text("bae");
    app.settle().unwrap();
    let budget = WorkBudget::discrete("Bring another window forward")
        .allow_draws(3, "the menu closes, and both windows show which one is active");
    app.counted(budget, |_| menu.input.shortcut("enter"));
    assert_eq!(chosen.app.cx.update(|cx| cx.active_window()), Some(app_window));
    chosen.app.finish();
}
