//! What goes on after an album's page, with its release's editor, closes in the main window.

use std::sync::Arc;

use bae_gpui_app_host::{editor_fixtures::opening, pictures::png, release_gallery, FakeApp};
use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeCoverKey, BridgeError, BridgeGallerySource, BridgePictureFit,
    BridgeReleaseEditHead, BridgeReleaseImage,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore, LibrarySessionHandle};
use bae_gpui_fake_core::{FakeImages, FakeLibrary};
use bae_gpui_work_budgets::{
    cover_change_fails_after_the_page_closed, pick_cover_while_an_earlier_pick_saves,
};
use gpui::TestAppContext;
use release_gallery::{file, gallery, request, RELEASE};

use super::app_stage::{
    called, open, open_release_editor, open_release_editor_waiting, run_while_held, says, settle,
    Wait,
};

fn key(id: &str) -> BridgeCoverKey {
    BridgeCoverKey::File { file_id: id.into() }
}

/// A release of two pictures, the front one its cover, which its editor opens on.
fn two_pictures(library: &mut FakeLibrary) {
    let mut form = opening();
    form.head = Some(BridgeReleaseEditHead { cover: None, source_audio: None, records: None });
    form.tracks = Some(Vec::new());
    let image = |id: &str| BridgeReleaseImage {
        file_id: id.into(),
        name: format!("{id}.png"),
        source: BridgeGallerySource::ReleaseFile { file_id: id.into() },
        key: key(id),
    };
    form.images = Some(vec![image("front"), image("back")]);
    *library.release_edit.lock().unwrap() = Some((RELEASE.into(), form));
    for id in ["front", "back"] {
        let content = ImageContent::from(BridgeCoverImageSource::ReleaseImage {
            release_id: RELEASE.into(),
            source: BridgeGallerySource::ReleaseFile { file_id: id.into() },
        });
        // The sides the editor's Images section and the cover sheet ask for in a window at
        // scale 1.
        let thumbnail = ImageStore::<FakeImages>::pixel_width(128., 1.);
        library.images.answer_image(&content, thumbnail, BridgePictureFit::Cover, Ok(Some(png())));
        for side in release_gallery::PIXELS {
            let fit = BridgePictureFit::Contain;
            library.images.answer_image(&content, side as u32, fit, Ok(Some(png())));
        }
    }
    let pictures = [file("front", true), file("back", false)];
    let galleries = Arc::get_mut(&mut library.galleries).expect("no session reads the galleries");
    for focus in [None, Some("back")] {
        let shown = key(focus.unwrap_or("front"));
        galleries.set(request(focus.map(key)), vec![Ok(Some(gallery(&pictures, &shown)))]);
    }
}

/// Clicks the control `id` and waits for the app.
fn press(app: &mut FakeApp, id: &'static str, wait: Wait) {
    app.window.click(id);
    wait(app);
}

/// Opens the sheet of the editor's cover and picks the back picture in it.
fn choose_back_picture(app: &mut FakeApp, wait: Wait) {
    press(app, "release-editor-cover", wait);
    let back: &'static str = format!("cover-tile:{:?}", key("back")).leak();
    press(app, back, wait);
}

/// The album leaves the library, which closes its page and the page's sheets.
fn remove_album(app: &mut FakeApp) {
    app.host.opened_library().album_page_reads().answer_head("album-1".into(), None);
    run_while_held(app);
    assert!(app.window.visual.debug_bounds("cover-done").is_none());
}

#[gpui::test]
async fn changing_the_cover_goes_on_after_close(_cx: &mut TestAppContext) {
    let mut app = open(two_pictures).await;
    open_release_editor(&mut app);
    choose_back_picture(&mut app, settle);

    let line = app.host.line.clone();
    line.refuse_next("change_cover", BridgeError::config("Test refusal"));
    line.hold("change_cover");
    // The app does not settle while its save is unanswered, so the test runs it until it waits
    // and hands on each answer itself.
    app.window.click("cover-use");
    app.window.visual.run_until_parked();
    assert_eq!(called(&app, "change_cover").len(), 1);
    app.take_work();

    remove_album(&mut app);
    line.release("change_cover");
    run_while_held(&mut app);
    app.settle().unwrap();
    let work = app.take_work();
    cover_change_fails_after_the_page_closed()
        .check(&work)
        .unwrap_or_else(|error| panic!("{error}"));
    let line = "Could not change the cover: Something went wrong with your settings.";
    assert!(says(&mut app, line));
    app.finish();
}

#[gpui::test]
async fn cover_picks_keep_their_order(_cx: &mut TestAppContext) {
    let mut app = open(two_pictures).await;
    open_release_editor(&mut app);
    choose_back_picture(&mut app, settle);

    let line = app.host.line.clone();
    line.hold("change_cover");
    press(&mut app, "cover-use", run_while_held);
    assert_eq!(called(&app, "change_cover").len(), 1);
    remove_album(&mut app);
    open_release_editor_waiting(&mut app, run_while_held);
    choose_back_picture(&mut app, run_while_held);

    app.take_work();
    press(&mut app, "cover-use", run_while_held);
    let work = app.take_work();
    pick_cover_while_an_earlier_pick_saves().check(&work).unwrap_or_else(|error| panic!("{error}"));
    // The second pick waits for the first, though the first's editor is gone, so its sheet
    // stays up.
    assert!(app.window.visual.debug_bounds("cover-done").is_some());
    assert_eq!(called(&app, "change_cover").len(), 1);

    line.release("change_cover");
    run_while_held(&mut app);
    app.settle().unwrap();
    assert!(app.window.visual.debug_bounds("cover-done").is_none());
    assert_eq!(called(&app, "change_cover").len(), 2);
    app.finish();
}
