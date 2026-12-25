//! A write the person started in Import goes on after they leave it.

use bae_gpui_bae_kit::{BridgeError, BridgeErrorCategory};
use gpui::TestAppContext;

use super::{
    gpui_import_window_tests::imported_release,
    import_pane_lookup_tests::key,
    section_stage::{SectionStage, ALBUM},
};
use bae_gpui_app_host::folder_fixtures::FIRST;

#[gpui::test]
async fn importing_goes_on_after_switching(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::showing_a_draft("Northern Sound").await;
    stage.app.host.line.hold("start_import");
    stage.click("Import", "release-editor-identify-import", 0);
    assert_eq!(stage.calls("start_import"), [key()]);

    stage.close_section();
    stage.app.host.line.release("start_import");
    assert!(stage.app.host.line.hand_on("start_import"), "leaving Import ended the import");
    stage.settle();

    assert_eq!(stage.error(), None);
    stage.finish();
}

#[gpui::test]
async fn leaving_while_the_field_is_stored_imports_nothing(_cx: &mut TestAppContext) {
    let field = "set_candidate_edit_field";
    let mut stage = SectionStage::showing_a_draft("Northern Sound").await;
    stage.app.host.line.hold(field);
    stage.window.click("album-title");
    stage.window.visual.simulate_input("2");
    stage.click("Import", "release-editor-identify-import", 0);
    assert_eq!(stage.calls(field).len(), 1);

    stage.close_section();
    stage.app.host.line.release(field);
    assert!(stage.app.host.line.hand_on(field), "leaving Import ended the title's write");
    stage.settle();

    assert_eq!(stage.calls("start_import"), Vec::<String>::new());
    stage.finish();
}

#[gpui::test]
async fn a_pane_save_refused_after_switching_shows(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST]);
    stage.answer(imported_release(ALBUM));
    stage.draw_alerts();
    stage.editing.answer_saves(|_, _| {
        Err(BridgeError::Diagnostic {
            category: BridgeErrorCategory::TrackDataWouldBeLost,
            detail: "The save deletes track data.".into(),
        })
    });
    stage.app.host.line.hold("save_release_edit");
    stage.click("Save", "release-editor-identify-save", 0);
    assert_eq!(stage.calls("save_release_edit").len(), 1);

    stage.close_section();
    stage.app.host.line.release("save_release_edit");
    stage.settle();

    let why = "Save failed: Saving changes the release’s track layout, which deletes the current \
               tracks’ ratings, play history and playlist entries.";
    assert_eq!(stage.error().as_deref(), Some(why));
    assert!(stage.paints("Save failed:"));
    assert!(!stage.shows("alert-answer-1"), "the alert asks nothing");
    stage.click("OK", "alert-answer-0", 1);
    assert_eq!(stage.error(), None);
    assert!(!stage.shows("alert-answer-0"));
    stage.finish();
}
