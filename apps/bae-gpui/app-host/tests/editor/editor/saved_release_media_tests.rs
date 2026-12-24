//! The pictures a saved release's editor opens: the change of its cover and the lightbox over it.

use bae_gpui_app_host::release_gallery::{file, gallery, request, Sample};
use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeCoverKey, BridgeGallerySource, BridgePictureTiles,
    BridgeReleaseImage, BridgeTileLevel,
};
use bae_gpui_bae_kit_services::PictureTileKey;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, TestAppContext};

use super::{
    release_table_fixtures::{one_side, track_row},
    saved_release_interaction_tests::{answer_search_reads, ROW, SEARCH},
    saved_release_stage::{changed, saved, Fixtures, SavedEditor, RELEASE},
};
use crate::{component_window::takes_clicks, pictures::png};

/// The front picture, which is the cover, and the back one.
fn pictures() -> Vec<Sample> {
    vec![file("front", true), file("back", false)]
}

fn key(id: &str) -> BridgeCoverKey {
    BridgeCoverKey::File { file_id: id.into() }
}

fn source(id: &str) -> BridgeCoverImageSource {
    BridgeCoverImageSource::ReleaseImage {
        release_id: RELEASE.into(),
        source: BridgeGallerySource::ReleaseFile { file_id: id.into() },
    }
}

/// The saved editor with the release's two pictures under Images.
async fn open() -> SavedEditor {
    let mut form = saved(one_side(vec![track_row(1)]));
    let image = |id: &str| BridgeReleaseImage {
        file_id: id.into(),
        name: format!("{id}.png"),
        source: BridgeGallerySource::ReleaseFile { file_id: id.into() },
        key: key(id),
    };
    form.images = Some(vec![image("front"), image("back")]);
    let pictures = ["front", "back"].map(source).into();
    let fixtures = Fixtures { pictures, ..Default::default() };
    SavedEditor::open_with(form, fixtures, changed, |_| {}).await
}

impl SavedEditor {
    /// Answer the read of the cover gallery asked for `focus`, which shows it.
    fn answer_gallery(&mut self, focus: Option<&str>) {
        let shown = key(focus.unwrap_or("front"));
        let answer = gallery(&pictures(), &shown);
        self.galleries.answer(request(focus.map(key)), Some(answer));
        self.window.app.settle().unwrap();
    }

    /// Open the back picture from Images: the change of the cover opens on it, with the
    /// lightbox up.
    fn open_back_picture(&mut self) {
        self.press_answering("Open a picture", "import-image-button-back", 2);
        self.answer_gallery(Some("back"));
        assert!(self.lightbox_shows("back.png"));
    }

    /// Open the back picture from Images while the release is linked to no catalog, so the
    /// change of the cover can offer to find its release, then close the lightbox over it.
    fn change_the_cover_of_an_unlinked_release(&mut self) {
        self.press_answering("Open a picture", "import-image-button-back", 2);
        let mut answer = gallery(&pictures(), &key("back"));
        answer.catalog_linked = false;
        self.galleries.answer(request(Some(key("back"))), Some(answer));
        self.window.app.settle().unwrap();
        self.window.input("Press Escape", |input| input.shortcut("escape"));
        assert!(self.window.shows("cover-done"));
    }

    /// Whether the sheet's *Find release…* takes a click.
    fn takes_find_release(&mut self) -> bool {
        self.window.input.activate_accessibility();
        let nodes = self.window.input.read_in_order();
        let find = nodes.iter().find(|node| node["aria"]["label"] == "Find release…");
        takes_clicks(find.expect("the sheet offers Find release…"))
    }

    /// Search the catalogs, then pick the pressing while core holds its apply.
    fn pick_a_pressing_that_keeps_applying(&mut self) {
        self.press_answering("Search", SEARCH, 1);
        answer_search_reads(self);
        self.window.app.host.line.hold("apply_release_edit_catalog");
        self.press_answering("Pick the pressing", ROW, 2);
        assert!(self.applies());
    }

    /// Whether a catalog apply waits for core's answer.
    fn applies(&self) -> bool {
        let pending = self.window.app.host.line.snapshot().pending_calls;
        pending.iter().any(|call| call.name == "apply_release_edit_catalog")
    }

    /// Whether the lightbox is up on the picture `name`.
    fn lightbox_shows(&mut self, name: &str) -> bool {
        self.window.shows("lightbox-picture") && self.paints(name)
    }
}

#[gpui::test]
async fn closes_change_cover(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.press_answering("Change the cover", "release-editor-cover", 1);
    assert!(editor.window.shows("cover-done"));
    editor.press("Done", "cover-done");
    assert!(!editor.window.shows("cover-done"));
    assert!(editor.is_open());
    assert!(editor.calls("change_cover").is_empty());
    editor.finish();
}

#[gpui::test]
async fn uses_image_as_cover(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.press_answering("Change the cover", "release-editor-cover", 1);
    editor.answer_gallery(None);
    let tile: &'static str = format!("cover-tile:{:?}", key("back")).leak();
    editor.press("Choose the back picture", tile);
    editor.answer_gallery(Some("back"));
    editor.press_answering("Use as cover", "cover-use", 1);
    assert_eq!(editor.calls("change_cover").len(), 1);
    assert!(editor.calls("change_cover")[0].starts_with(RELEASE));
    assert!(editor.calls("change_cover")[0].contains("back"));
    // The sheet of the cover closes over the editor.
    assert!(!editor.window.shows("cover-done") && editor.is_open());
    editor.finish();
}

#[gpui::test]
async fn closes_editor_lightbox(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.open_back_picture();
    editor.window.input("Press Escape", |input| input.shortcut("escape"));
    assert!(!editor.window.shows("lightbox-picture"));
    assert!(editor.window.shows("cover-done") && editor.is_open());
    assert!(editor.calls("change_cover").is_empty());
    editor.finish();
}

#[gpui::test]
async fn advances_editor_lightbox(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.open_back_picture();
    editor.window.input("Press Right", |input| input.shortcut("right"));
    editor.answer_gallery(Some("front"));
    assert!(editor.lightbox_shows("front.png"));
    assert!(editor.calls("change_cover").is_empty());
    editor.finish();
}

#[gpui::test]
async fn zooms_editor_lightbox(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    let level = |side| BridgeTileLevel { width: side, height: side, columns: 1, rows: 1 };
    let levels = [3000, 1500, 750, 375].map(level).to_vec();
    let back = source("back");
    editor.images.answer_levels(&back, Ok(BridgePictureTiles { tile_edge: 4096, levels }));
    for level in 0..4 {
        editor.images.answer_tile(&back, PictureTileKey { level, x: 0, y: 0 }, Ok(png()));
    }
    editor.open_back_picture();

    let drawn = editor.window.input.visual.debug_bounds("lightbox-drawn");
    let at = drawn.expect("the lightbox draws the picture").center();
    let budget = WorkBudget::discrete("Double-click the picture")
        .allow_draws(6, "two presses, two releases, the levels and the tile");
    editor.window.counted(budget, |input| {
        for click_count in [1, 2] {
            input.visual.simulate_event(MouseDownEvent {
                position: at,
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count,
                first_mouse: false,
            });
            input.visual.simulate_event(MouseUpEvent {
                position: at,
                button: MouseButton::Left,
                modifiers: Modifiers::none(),
                click_count,
            });
        }
    });

    let calls = editor.window.app.host.line.calls().into_iter();
    let reads: Vec<String> = calls
        .filter(|call| call.name.starts_with("picture_tile"))
        .map(|call| format!("{} {}", call.name, call.arguments))
        .collect();
    let tile = PictureTileKey { level: 0, x: 0, y: 0 };
    assert_eq!(
        reads,
        [format!("picture_tiles {back:?}"), format!("picture_tile {back:?}, {tile:?}")]
    );
    editor.finish();
}

#[gpui::test]
async fn a_running_apply_turns_find_release_off(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.pick_a_pressing_that_keeps_applying();
    editor.change_the_cover_of_an_unlinked_release();
    assert!(!editor.takes_find_release());
    editor.window.app.host.line.release("apply_release_edit_catalog");
    editor.window.app.settle().unwrap();
    assert!(editor.takes_find_release());
    editor.finish();
}

#[gpui::test]
async fn finding_a_release_from_the_cover_keeps_an_open_search(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.press_answering("Search", SEARCH, 1);
    answer_search_reads(&mut editor);
    editor.change_the_cover_of_an_unlinked_release();
    editor.press("Find release", "cover-find-release");
    assert!(!editor.window.shows("cover-done") && editor.window.shows("find-online-back"));
    assert!(editor.calls("end_release_identification").is_empty());
    editor.finish();
}

#[gpui::test]
async fn closing_the_editor_stops_an_apply(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.pick_a_pressing_that_keeps_applying();
    editor.press("Close", "release-edit-close");
    assert!(!editor.is_open() && !editor.applies());
    editor.finish();
}
