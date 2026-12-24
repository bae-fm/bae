//! A track's menu on an album's page.

use std::path::PathBuf;

use bae_gpui_bae_kit::{BridgeCanCreatePlaylist, BridgeError, BridgeTrackList};
use bae_gpui_services::ui_store::SheetRequest;
use bae_gpui_work_budgets::{album_page_press, album_page_sheet};
use gpui::TestAppContext;

use super::stage::{page, PageStage};
use crate::grid_fixture::Albums;

#[gpui::test]
async fn closing_the_page_leaves_the_track_saving(_cx: &mut TestAppContext) {
    let mut stage = PageStage::open(Albums::flat(6), |library| {
        library.album_writes.suggested_name = Some(Ok("Album 4 Track 1-02".into()));
        library.album_writes.write = Some(Err(BridgeError::config("Test save refusal")));
    })
    .await;
    stage.open_page(4, &page(4, &["release-4"], "release-4"));
    stage.grid.right_click("album-track-track-4-1-2");
    // Play, Play next, Add to queue, a divider, Credits, Save as….
    stage.within(album_page_sheet("Choose Save as", 2), |stage| stage.grid.click("menu-line-5"));
    stage.grid.click("save-continue");
    let (name, answer) = stage.saves.borrow_mut().pop().expect("a panel waits for the file");
    assert_eq!(name, "Album 4 Track 1-02.flac");
    stage.grid.line.hold("save_track");
    stage.grid.window.visual.update(|window, cx| {
        answer(Ok(Some(PathBuf::from("/exports").join(name))), window, cx);
    });
    stage.grid.settle();
    assert_eq!(stage.calls("save_track").len(), 1);

    stage.within(album_page_press("Close the page", 0), |stage| stage.close_elsewhere());
    stage.within(album_page_press("Show why the save failed", 1), |stage| {
        stage.grid.line.release("save_track");
        stage.grid.settle();
    });

    assert_eq!(stage.alert_title().as_deref(), Some("Export failed"));
    stage.finish();
}

#[gpui::test]
async fn new_playlist_from_a_track_asks_for_its_sheet(_cx: &mut TestAppContext) {
    let mut stage = PageStage::open(Albums::flat(6), |library| {
        library.playlists.can_create = BridgeCanCreatePlaylist { can_create: true };
    })
    .await;
    stage.open_page(4, &page(4, &["release-4"], "release-4"));
    stage.grid.right_click("album-track-track-4-1-2");
    // Down to Add to playlist, then into its only line, New playlist….
    for key in ["down", "down", "down", "down", "right"] {
        stage.grid.window.shortcut(key);
    }

    stage.within(album_page_press("Choose New playlist…", 0), |stage| {
        stage.grid.window.shortcut("enter");
        stage.grid.settle();
    });

    let ui = stage.grid.ui.clone();
    let requests: Vec<_> = stage
        .grid
        .read(|cx| ui.read(cx).sheets().iter().map(|sheet| sheet.request.clone()).collect());
    let tracks = vec!["track-4-1-2".to_owned()];
    assert_eq!(requests, [SheetRequest::NewPlaylist { list: BridgeTrackList::Release, tracks }]);
    stage.finish();
}
