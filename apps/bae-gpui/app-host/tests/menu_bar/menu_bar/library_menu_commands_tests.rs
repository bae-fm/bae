//! The commands of the open library: off without it, and enabled and checked from its stores.

use bae_gpui::{EditCommand, MenuCommand};
use bae_gpui_bae_kit::{BridgeMemberRef, BridgeMemberRole, BridgeRepeatMode};
use bae_gpui_fake_core::{fake_alone, FakeBridgeHost};
use bae_gpui_services::ui_store::LibraryBrowserMode;
use bae_gpui_work_budgets::{artists_from_view_menu, WorkBudget};
use gpui::TestAppContext;

use super::{handlers, library, open_menu_bar, open_menu_bar_unsettled, Handled};
use crate::FakeApp;

#[gpui::test]
async fn library_commands_need_the_library(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    app.settle().unwrap();
    let menu = open_menu_bar(&mut app, handlers(&Handled::default())).await;
    use MenuCommand::*;
    for command in [
        PlayPause,
        CloseLibrary,
        ImportFolder,
        RenameLibrary,
        Browse(LibraryBrowserMode::Albums),
        FullWidth(true),
        Search,
        GoToNowPlaying,
        Repeat(BridgeRepeatMode::Off),
        ShuffleLibrary,
    ] {
        assert!(!menu.state(&mut app, command.clone()).enabled, "{command:?}");
    }
    assert!(menu.state(&mut app, NewLibrary).enabled);
    app.finish();
}

mod library_commands_follow_the_library {
    use super::*;

    #[gpui::test]
    async fn with_a_library_open(_cx: &mut TestAppContext) {
        let host = FakeBridgeHost::with_library(library());
        let library = host.libraries[0].clone();
        let mut app = FakeApp::open(host).await;
        app.settle().unwrap();
        let mut menu = open_menu_bar(&mut app, handlers(&Handled::default())).await;
        use MenuCommand::*;

        for command in [
            PlayPause,
            CloseLibrary,
            Mute,
            CycleRepeat,
            ShuffleLibrary,
            RenameLibrary,
            Search,
            FullWidth(true),
            PauseBetweenSides(true),
            Repeat(BridgeRepeatMode::Off),
            Repeat(BridgeRepeatMode::Context),
            Repeat(BridgeRepeatMode::Track),
            Browse(LibraryBrowserMode::Albums),
            Browse(LibraryBrowserMode::Artists),
            Browse(LibraryBrowserMode::Composers),
        ] {
            assert!(menu.state(&mut app, command.clone()).enabled, "{command:?}");
        }
        assert!(!menu.state(&mut app, GoToNowPlaying).enabled, "nothing is playing");
        assert!(menu.state(&mut app, FullWidth(true)).checked);
        assert!(menu.state(&mut app, PauseBetweenSides(true)).checked);
        let repeats = [BridgeRepeatMode::Off, BridgeRepeatMode::Context, BridgeRepeatMode::Track]
            .map(|mode| menu.state(&mut app, Repeat(mode)).checked);
        assert_eq!(repeats, [false, false, true]);

        // Choose *Artists* in the *View* menu, which the app's main window behind the bar shows too.
        menu.choose_within(&mut app, "menu-title-3", "art", artists_from_view_menu());
        let modes = [
            LibraryBrowserMode::Albums,
            LibraryBrowserMode::Artists,
            LibraryBrowserMode::Composers,
        ]
        .map(|mode| menu.state(&mut app, Browse(mode)).checked);
        assert_eq!(modes, [false, true, false]);

        // The person can lose the admin role while the library is open.
        let mut members = fake_alone(BridgeMemberRef {
            member: "member-1".into(),
            name: "First".into(),
            initials: "F".into(),
            avatar_version: None,
        });
        members.own.as_mut().expect("the fixture has an owner").membership.role =
            BridgeMemberRole::Member;
        library.set_members(Ok(members));
        app.settle().unwrap();
        assert!(!menu.state(&mut app, RenameLibrary).enabled, "only an admin renames");
        app.finish();
    }

    #[gpui::test]
    async fn while_a_library_opens(_cx: &mut TestAppContext) {
        let host = FakeBridgeHost::device_with_a_library();
        host.line.hold("open_library");
        let mut app = FakeApp::open(host).await;
        app.cx.run_until_parked();
        let menu = open_menu_bar_unsettled(&mut app, handlers(&Handled::default())).await;
        assert!(!menu.state(&mut app, MenuCommand::Search).enabled);
        app.host.line.release("open_library");
        app.settle().unwrap();
        app.finish();
    }

    #[gpui::test]
    async fn with_repeat_off(_cx: &mut TestAppContext) {
        let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
        app.settle().unwrap();
        let menu = open_menu_bar(&mut app, handlers(&Handled::default())).await;
        let repeats = [BridgeRepeatMode::Off, BridgeRepeatMode::Context, BridgeRepeatMode::Track]
            .map(|mode| menu.state(&mut app, MenuCommand::Repeat(mode)).checked);
        assert_eq!(repeats, [true, false, false]);
        app.finish();
    }
}

#[gpui::test]
async fn library_menu_commands_edit_the_field_that_has_the_keys(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().unwrap();
    let mut menu = open_menu_bar(&mut app, handlers(&Handled::default())).await;
    assert!(!menu.state(&mut app, MenuCommand::Edit(EditCommand::SelectAll)).enabled);
    menu.focus_field(&mut app);
    app.settle().unwrap();
    menu.input.type_text("Low Tide");
    app.settle().unwrap();
    assert!(menu.state(&mut app, MenuCommand::Edit(EditCommand::SelectAll)).enabled);
    // Select all of it from the *Edit* menu, and type over it.
    app.counted(WorkBudget::discrete("Open a menu of the bar"), |_| {
        menu.input.click("menu-title-2")
    });
    menu.input.type_text("select");
    menu.input.shortcut("enter");
    app.settle().unwrap();
    menu.input.type_text("Paper");
    app.settle().unwrap();
    assert_eq!(menu.field_text(&mut app), "Paper");
    app.finish();
}

#[gpui::test]
async fn library_menu_commands_leave_a_fields_keys_to_it(_cx: &mut TestAppContext) {
    let handled = Handled::default();
    let host = FakeBridgeHost::device_with_a_library();
    let line = host.line.clone();
    let mut app = FakeApp::open(host).await;
    app.settle().unwrap();
    let mut menu = open_menu_bar(&mut app, handlers(&handled)).await;
    menu.focus_field(&mut app);
    app.settle().unwrap();
    let calls = line.calls().len();
    app.counted(WorkBudget::discrete("Type a slash in a field"), |_| menu.input.type_text("/"));
    app.counted(WorkBudget::discrete("Type a space in a field"), |_| menu.input.type_text(" "));
    app.counted(WorkBudget::discrete("Select a word in a field"), |_| {
        menu.input.shortcut("ctrl-shift-right")
    });
    assert_eq!(menu.field_text(&mut app), "/ ");
    assert!(handled.borrow().is_empty());
    assert_eq!(line.calls().len(), calls);
    app.finish();
}

/// `keys` does nothing while a sheet is over the window: no command runs and no window closes.
async fn a_sheet_keeps(keys: &str) {
    let handled = Handled::default();
    let host = FakeBridgeHost::device_with_a_library();
    let line = host.line.clone();
    let mut app = FakeApp::open(host).await;
    app.settle().unwrap();
    let mut menu = open_menu_bar(&mut app, handlers(&handled)).await;
    menu.open_sheet(&mut app);
    app.settle().unwrap();
    let calls = line.calls().len();
    let windows = app.cx.windows().len();
    app.counted(WorkBudget::discrete("Press a key that a sheet keeps"), |_| {
        menu.input.shortcut(keys)
    });
    assert!(handled.borrow().is_empty());
    assert_eq!(line.calls().len(), calls);
    assert_eq!(app.cx.windows().len(), windows);
    app.finish();
}

#[gpui::test]
async fn library_menu_commands_leave_space_to_a_sheet(_cx: &mut TestAppContext) {
    a_sheet_keeps("space").await;
}

#[gpui::test]
async fn library_menu_commands_leave_slash_to_a_sheet(_cx: &mut TestAppContext) {
    a_sheet_keeps("/").await;
}

#[gpui::test]
async fn library_menu_commands_leave_the_new_library_key_to_a_sheet(_cx: &mut TestAppContext) {
    a_sheet_keeps("ctrl-shift-n").await;
}

#[gpui::test]
async fn library_menu_commands_leave_the_next_track_key_to_a_sheet(_cx: &mut TestAppContext) {
    a_sheet_keeps("ctrl-shift-right").await;
}

#[gpui::test]
async fn library_menu_commands_leave_f10_to_a_sheet(_cx: &mut TestAppContext) {
    a_sheet_keeps("f10").await;
}

#[gpui::test]
async fn library_menu_commands_leave_the_close_key_to_a_sheet(_cx: &mut TestAppContext) {
    a_sheet_keeps("ctrl-w").await;
}

#[gpui::test]
async fn library_menu_commands_leave_space_to_a_focused_button(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().unwrap();
    let mut menu = open_menu_bar(&mut app, handlers(&Handled::default())).await;
    menu.focus_button(&mut app);
    app.settle().unwrap();
    app.counted(WorkBudget::discrete("Press the focused button"), |_| menu.input.press_space());
    assert_eq!(menu.presses(&mut app), 1);
    app.finish();
}
