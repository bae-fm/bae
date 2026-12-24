//! The document viewer gives the keys back to the control that had them as it closes.

use bae_gpui_app_host::{editor_fixtures::opening, release_gallery::RELEASE};
use bae_gpui_bae_kit::{
    BridgeMappingFile, BridgeMappingFileRow, BridgeMappingRole, BridgeReleaseEditHead,
};
use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_work_budgets::close_document_in_main_window;
use gpui::TestAppContext;

use super::app_stage::{called, open, open_release_editor};

/// A release of one document, which its editor opens on.
fn one_document(library: &mut FakeLibrary) {
    let mut form = opening();
    form.head = Some(BridgeReleaseEditHead { cover: None, source_audio: None, records: None });
    form.tracks = Some(Vec::new());
    let log = BridgeMappingFile {
        file_id: "rip.log".into(),
        name: "rip.log".into(),
        size: 4_000,
        audition: None,
        role: BridgeMappingRole::Document,
    };
    form.files = Some(vec![BridgeMappingFileRow::File { file: log }]);
    *library.release_edit.lock().unwrap() = Some((RELEASE.into(), form));
}

#[gpui::test]
async fn a_closed_document_gives_the_keys_back(_cx: &mut TestAppContext) {
    let mut app = open(one_document).await;
    open_release_editor(&mut app, RELEASE);
    app.window.click("release-file-rip.log");
    app.settle().unwrap();
    assert!(app.window.visual.debug_bounds("document-done").is_some());

    app.interaction(close_document_in_main_window(), |window| window.click("document-done"));
    assert!(app.window.visual.debug_bounds("document-done").is_none());
    // The file's row has the keys again, so Space opens its document once more.
    app.window.press_space();
    app.settle().unwrap();
    assert!(app.window.visual.debug_bounds("document-done").is_some());
    assert_eq!(called(&app, "read_document").len(), 2);
    app.finish();
}
