//! A track's menu on an album's page in the main window.

use bae_gpui_app_host::FakeApp;
use bae_gpui_work_budgets::{album_page_sheet, cancel_sheet_in_main_window};
use gpui::TestAppContext;

use super::app_stage::{at, click, open, open_first_album, paints, right_click};
use crate::album_page::stage::page;

/// The main window on the first album's page, with a track's menu on *New playlist…*.
async fn on_new_playlist() -> FakeApp {
    let mut app = open(|_| {}).await;
    open_first_album(&mut app, &page(1, &["release-1"], "release-1"));
    let track = at(&mut app, "Album 1 Track 1-02");
    right_click(&mut app.window, track);
    app.settle().unwrap();
    let add = at(&mut app, "Add to playlist");
    click(&mut app.window, add);
    app.settle().unwrap();
    app
}

fn choose_new_playlist(app: &mut FakeApp) {
    let line = at(app, "New playlist…");
    app.interaction(album_page_sheet("Choose New playlist…", 0), |window| click(window, line));
}

#[gpui::test]
async fn new_playlist_opens_the_sheet(_cx: &mut TestAppContext) {
    let mut app = on_new_playlist().await;
    choose_new_playlist(&mut app);
    assert!(paints(&mut app, "Who sees it"));
    app.finish();
}

#[gpui::test]
async fn cancelling_the_new_playlist(_cx: &mut TestAppContext) {
    let mut app = on_new_playlist().await;
    choose_new_playlist(&mut app);
    let cancel = at(&mut app, "Cancel");
    app.interaction(cancel_sheet_in_main_window(), |window| click(window, cancel));
    assert!(!paints(&mut app, "Who sees it"));

    // Another field takes the keyboard, which ends the editing of the sheet's name field.
    app.window.shortcut("ctrl-f");
    app.settle().unwrap();
    assert!(!paints(&mut app, "Who sees it"));
    assert!(app.host.line.arguments("create_of_picked").is_empty());
    app.finish();
}

#[gpui::test]
async fn a_failed_read_of_the_formats_takes_no_save_title(_cx: &mut TestAppContext) {
    let mut app = open(|library| {
        library.album_writes.suggested_name = Some(Ok("Album 1 Track 1-02".into()));
    })
    .await;
    open_first_album(&mut app, &page(1, &["release-1"], "release-1"));
    let track = at(&mut app, "Album 1 Track 1-02");
    right_click(&mut app.window, track);
    app.settle().unwrap();
    let save_as = at(&mut app, "Save as…");
    click(&mut app.window, save_as);
    app.settle().unwrap();

    app.host.opened_settings().stored.mark_no_format_chosen();
    app.settle().unwrap();

    assert!(paints(&mut app, "Something went wrong."));
    assert!(!paints(&mut app, "Export failed"));
    app.finish();
}
