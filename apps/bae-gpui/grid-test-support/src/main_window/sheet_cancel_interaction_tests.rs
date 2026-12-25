//! A sheet the person cancels stays closed in the main window.

use std::{collections::HashMap, sync::Arc};

use bae_gpui_bae_kit::{BridgeMemberRef, BridgePlaylistHead, BridgePlaylistSummary, BridgeSharing};
use bae_gpui_fake_core::{FakeLibrary, FakePlaylistPage};
use bae_gpui_work_budgets::cancel_sheet_in_main_window;
use gpui::TestAppContext;

use super::app_stage::{at, click, open, paints, playlist, PLAYLIST, PLAYLIST_ID};

/// The page of the person's own playlist, which has no track.
fn own_playlist_page(library: &mut FakeLibrary) {
    let owner = BridgeMemberRef {
        member: "member-1".into(),
        name: "First Name".into(),
        initials: "F".into(),
        avatar_version: None,
    };
    let summary = BridgePlaylistSummary {
        owner,
        yours: true,
        header_sharing: Some(BridgeSharing::Private),
        total_duration: None,
        card: playlist(PLAYLIST_ID, PLAYLIST),
    };
    let head = BridgePlaylistHead { summary, empty: true };
    let page = FakePlaylistPage { head, entries: Vec::new() };
    library.playlists.pages = Arc::new(HashMap::from([(PLAYLIST_ID.to_owned(), page)]));
}

#[gpui::test]
async fn edit_playlist_stays_closed(_cx: &mut TestAppContext) {
    let mut app = open(own_playlist_page).await;
    app.window.click("avatar-button");
    app.settle().unwrap();
    for label in ["Playlists", PLAYLIST] {
        let line = at(&mut app, label);
        click(&mut app.window, line);
        app.settle().unwrap();
    }
    app.window.click("playlist-options");
    app.settle().unwrap();
    let edit = at(&mut app, "Edit playlist…");
    click(&mut app.window, edit);
    app.settle().unwrap();
    assert!(paints(&mut app, "Edit playlist"));

    app.window.type_text("x");
    app.settle().unwrap();
    app.interaction(cancel_sheet_in_main_window(), |window| window.shortcut("escape"));
    assert!(!paints(&mut app, "Edit playlist"));

    // Another field takes the keyboard, which ends the editing of the sheet's name field.
    app.window.shortcut("ctrl-f");
    app.settle().unwrap();
    assert!(!paints(&mut app, "Edit playlist"));
    app.finish();
}
