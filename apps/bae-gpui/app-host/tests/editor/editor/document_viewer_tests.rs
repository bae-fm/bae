//! The document viewer's size over the window, and documents and sheets over sheets.

use bae_gpui_bae_kit::{BridgeSharing, BridgeTrackList};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    ui_store::{OpenDocument, SheetRequest, UiStore},
};
use gpui::{px, size, AppContext, TestAppContext, WindowId};

use super::document_part::{document, open};
use crate::test_strings::english;

/// The sheet that changes a saved playlist.
fn edit_playlist() -> SheetRequest {
    SheetRequest::EditPlaylist {
        playlist_id: "playlist".into(),
        name: "Mix".into(),
        sharing: BridgeSharing::Private,
    }
}

#[gpui::test]
async fn file_row_document_panel(_cx: &mut TestAppContext) {
    let mut fixture = open(false).await;
    fixture.input.visual.simulate_resize(size(px(900.), px(700.)));
    fixture.app.settle().unwrap();
    fixture.input.click("release-file-rip.log");
    fixture.app.settle().unwrap();

    let panel = fixture.input.visual.debug_bounds("sheet").expect("the viewer shows");
    assert_eq!(panel.size, size(px(750.), px(600.)));

    // A smaller window cuts the viewer down.
    fixture.input.visual.simulate_resize(size(px(600.), px(500.)));
    fixture.app.settle().unwrap();
    let panel = fixture.input.visual.debug_bounds("sheet").expect("the viewer shows");
    assert_eq!(panel.size.width, px(600.));
    assert!(panel.size.height < px(500.), "{panel:?}");

    fixture.input.shortcut("escape");
    fixture.app.settle().unwrap();
    assert_eq!(document(&fixture), None);
    fixture.finish();
}

#[gpui::test]
fn document_over_sheet(cx: &mut TestAppContext) {
    let alert = cx.new(AppErrorAlert::new);
    let ui = cx.new(|cx| UiStore::new(alert, cx));
    let strings = cx.update(|cx| english().into_entity(cx));
    ui.update(cx, |ui, cx| {
        ui.present_sheet(edit_playlist(), cx);
        let read = async { Ok("Extraction log".to_owned()) };
        let unanswered = UnansweredCount::default();
        ui.open_document(WindowId::from(1), "rip.log".into(), read, &unanswered, strings, cx);
    });
    cx.run_until_parked();

    ui.update(cx, |ui, cx| {
        assert_eq!(ui.sheets().len(), 1);
        let shown = OpenDocument { name: "rip.log".into(), text: "Extraction log".into() };
        assert_eq!(ui.document(), Some(&shown));
        ui.dismiss_document(cx);
        assert_eq!(ui.document(), None);
        assert_eq!(ui.sheets().len(), 1);
    });
}

#[gpui::test]
fn sheets_stack(cx: &mut TestAppContext) {
    let alert = cx.new(AppErrorAlert::new);
    let ui = cx.new(|cx| UiStore::new(alert, cx));
    ui.update(cx, |ui, cx| {
        let below = SheetRequest::NewPlaylist {
            list: BridgeTrackList::Release,
            tracks: vec!["track".into()],
        };
        let above = edit_playlist();
        let below = ui.present_sheet(below, cx);
        let top = ui.present_sheet(above.clone(), cx);
        assert_eq!(ui.sheets().len(), 2);
        ui.dismiss_sheet(top, cx);
        assert_eq!(ui.sheets().len(), 1);
        ui.dismiss_sheet(top, cx);
        assert_eq!(ui.sheets().len(), 1);
        ui.present_sheet(above, cx);
        ui.dismiss_sheet(below, cx);
        assert!(ui.sheets().is_empty());
    });
}
