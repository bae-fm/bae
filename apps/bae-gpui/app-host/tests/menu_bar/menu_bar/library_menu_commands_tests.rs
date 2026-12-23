//! The commands of the open library: off without it, and enabled and checked from its stores.

use bae_gpui::{EditCommand, MenuCommand};
use bae_gpui_bae_kit::{
    BridgeAlbumAppearance, BridgeAlbumsList, BridgeAlbumsListRows, BridgeMemberRef,
    BridgeMemberRole, BridgeRepeatMode,
};
use bae_gpui_fake_core::{
    fake_album_page, fake_alone, FakeAlbumBrowse, FakeBridgeHost, FakeLibrary,
};
use bae_gpui_services::ui_store::LibraryBrowserMode;
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::{handlers, open_menu_bar, Handled};
use crate::FakeApp;

/// A library with one album, which the queue repeats one track of, shown full width and paused
/// between sides.
fn library() -> FakeLibrary {
    let mut library = FakeLibrary::new("library-1");
    library.repeat_mode = BridgeRepeatMode::Track;
    let config = library.config.as_mut().expect("the fixture has a config");
    config.library_full_width = true;
    config.pause_between_sides = true;
    library.browse = FakeAlbumBrowse::new(
        Default::default(),
        |list| match list {
            BridgeAlbumsList::AlbumGrid { .. } => BridgeAlbumsListRows::Albums {
                rows: vec![BridgeAlbumAppearance {
                    album: fake_album_page("album-1", "release-1").head.album,
                    primary_release_unplayable: false,
                    display_artist_line: None,
                }],
            },
            BridgeAlbumsList::Artists { .. } => BridgeAlbumsListRows::Artists { rows: Vec::new() },
            BridgeAlbumsList::Composers { .. } => {
                BridgeAlbumsListRows::Composers { rows: Vec::new() }
            }
        },
        Vec::new(),
    );
    library
}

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

#[gpui::test]
async fn library_commands_follow_the_library(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::with_library(library());
    let library = host.libraries[0].clone();
    let mut app = FakeApp::open(host).await;
    app.settle().unwrap();
    let mut menu = open_menu_bar(&mut app, handlers(&Handled::default())).await;
    use MenuCommand::*;

    for command in
        [PlayPause, CloseLibrary, Mute, CycleRepeat, ShuffleLibrary, RenameLibrary, Search]
    {
        assert!(menu.state(&mut app, command.clone()).enabled, "{command:?}");
    }
    assert!(!menu.state(&mut app, GoToNowPlaying).enabled, "nothing is playing");
    assert!(menu.state(&mut app, FullWidth(true)).checked);
    assert!(menu.state(&mut app, PauseBetweenSides(true)).checked);
    let repeats = [BridgeRepeatMode::Off, BridgeRepeatMode::Context, BridgeRepeatMode::Track]
        .map(|mode| menu.state(&mut app, Repeat(mode)).checked);
    assert_eq!(repeats, [false, false, true]);

    // Choose *Artists* in the *View* menu.
    app.counted(WorkBudget::discrete("Open a menu of the bar"), |_| {
        menu.input.click("menu-title-3")
    });
    menu.input.type_text("art");
    app.settle().unwrap();
    app.counted(WorkBudget::discrete("Choose a command in a menu"), |_| {
        menu.input.shortcut("enter")
    });
    let modes =
        [LibraryBrowserMode::Albums, LibraryBrowserMode::Artists, LibraryBrowserMode::Composers]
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
async fn library_commands_mark_repeat_off(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().unwrap();
    let menu = open_menu_bar(&mut app, handlers(&Handled::default())).await;
    let repeats = [BridgeRepeatMode::Off, BridgeRepeatMode::Context, BridgeRepeatMode::Track]
        .map(|mode| menu.state(&mut app, MenuCommand::Repeat(mode)).checked);
    assert_eq!(repeats, [true, false, false]);
    app.finish();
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
    menu.input.shortcut("ctrl-shift-right");
    app.settle().unwrap();
    assert_eq!(menu.field_text(&mut app), "/ ");
    assert!(handled.borrow().is_empty());
    assert_eq!(line.calls().len(), calls);
    app.finish();
}

#[gpui::test]
async fn library_menu_commands_leave_a_sheets_keys_to_it(_cx: &mut TestAppContext) {
    let handled = Handled::default();
    let host = FakeBridgeHost::device_with_a_library();
    let line = host.line.clone();
    let mut app = FakeApp::open(host).await;
    app.settle().unwrap();
    let mut menu = open_menu_bar(&mut app, handlers(&handled)).await;
    menu.open_sheet(&mut app);
    app.settle().unwrap();
    let calls = line.calls().len();
    for keys in ["space", "/", "ctrl-shift-n", "ctrl-shift-right", "f10"] {
        menu.input.shortcut(keys);
        app.settle().unwrap();
    }
    assert!(handled.borrow().is_empty());
    assert_eq!(line.calls().len(), calls);
    app.finish();
}

#[gpui::test]
async fn library_menu_commands_leave_space_to_a_focused_button(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::device_with_a_library()).await;
    app.settle().unwrap();
    let mut menu = open_menu_bar(&mut app, handlers(&Handled::default())).await;
    menu.focus_button(&mut app);
    app.settle().unwrap();
    menu.input.press_space();
    app.settle().unwrap();
    assert_eq!(menu.presses(&mut app), 1);
    app.finish();
}
