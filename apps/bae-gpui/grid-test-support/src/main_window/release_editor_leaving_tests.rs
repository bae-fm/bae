//! What goes on after an album's page, with its release's editor, closes in the main window.

use std::sync::Arc;

use bae_gpui_app_host::{editor_fixtures::opening, pictures::png, release_gallery, FakeApp};
use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeCoverKey, BridgeError, BridgeGallerySource, BridgePictureFit,
    BridgeReleaseEditHead, BridgeReleaseImage,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore, LibrarySessionHandle};
use bae_gpui_fake_core::{FakeImages, FakeLibrary};
use bae_gpui_work_budgets::cover_change_fails_after_the_page_closed;
use gpui::TestAppContext;
use release_gallery::{file, gallery, request, RELEASE};

use super::app_stage::{called, open, open_release_editor, says};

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

/// Clicks the control `id` and waits for the app to settle.
fn press(app: &mut FakeApp, id: &'static str) {
    app.window.click(id);
    app.settle().unwrap();
}

/// Hands on the answers the fake owes one at a time, each once the app waits.
fn answer_each(app: &mut FakeApp) {
    app.window.visual.run_until_parked();
    while app.host.line.hand_on_next() {
        app.window.visual.run_until_parked();
    }
}

#[gpui::test]
async fn changing_the_cover_goes_on_after_close(_cx: &mut TestAppContext) {
    let mut app = open(two_pictures).await;
    open_release_editor(&mut app, RELEASE);
    press(&mut app, "release-editor-cover");
    let back: &'static str = format!("cover-tile:{:?}", key("back")).leak();
    press(&mut app, back);

    let line = app.host.line.clone();
    line.refuse_next_write("change_cover", BridgeError::config("Test refusal"));
    line.hold("change_cover");
    // The app does not settle while its save is unanswered, so the test runs it until it waits
    // and hands on each answer itself.
    app.window.click("cover-use");
    app.window.visual.run_until_parked();
    assert_eq!(called(&app, "change_cover").len(), 1);
    app.take_work();

    // The album leaves the library, which closes its page.
    app.host.opened_library().album_page_reads().answer_head("album-1".into(), None);
    answer_each(&mut app);
    assert!(app.window.visual.debug_bounds("cover-done").is_none());
    line.release("change_cover");
    answer_each(&mut app);
    app.settle().unwrap();
    let work = app.take_work();
    cover_change_fails_after_the_page_closed()
        .check(&work)
        .unwrap_or_else(|error| panic!("{error}"));
    assert!(says(&mut app, "Test refusal"));
    app.finish();
}
