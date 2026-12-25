//! The pictures a saved release's editor opens: the change of its cover and the lightbox over it.

use bae_gpui_app_host::release_gallery::{file, gallery, request, Sample};
use bae_gpui_bae_kit::{
    BridgeCoverImageSource, BridgeCoverKey, BridgeCoverSelection, BridgeGallerySource,
    BridgeImageRef, BridgeLibraryImageType, BridgePictureTiles, BridgeReleaseImage,
    BridgeTileLevel,
};
use bae_gpui_bae_kit_services::PictureTileKey;
use bae_gpui_fake_core::FakeReleaseEditSnapshot;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, PinchEvent, TestAppContext, TouchPhase,
};

use super::{
    release_table_fixtures::{one_side, track_row},
    saved_release_interaction_tests::{answer_search_reads, ROW, SEARCH},
    saved_release_stage::{changed, saved, Fixtures, SavedEditor, RELEASE},
};
use crate::{
    component_window::{apart, off_middle, takes_clicks},
    pictures::{blank_png, png},
};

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

/// A saved release's form with its two pictures under Images.
fn form_with_pictures() -> FakeReleaseEditSnapshot {
    let mut form = saved(one_side(vec![track_row(1)]));
    let image = |id: &str| BridgeReleaseImage {
        file_id: id.into(),
        name: format!("{id}.png"),
        source: BridgeGallerySource::ReleaseFile { file_id: id.into() },
        key: key(id),
    };
    form.images = Some(vec![image("front"), image("back")]);
    form
}

/// What the release's two pictures read.
fn fixtures() -> Fixtures {
    let pictures = ["front", "back"].map(source).into();
    Fixtures { pictures, ..Default::default() }
}

/// The saved editor with the release's two pictures under Images.
async fn open() -> SavedEditor {
    SavedEditor::open_with(form_with_pictures(), fixtures(), changed, |_| {}).await
}

/// The release's own cover at `version`, as its head names it.
fn head_cover(version: &str) -> BridgeImageRef {
    let (id, version) = (RELEASE.into(), version.into());
    BridgeImageRef { id, version, image_type: BridgeLibraryImageType::Cover }
}

const LEVEL_ZERO: PictureTileKey = PictureTileKey { level: 0, x: 0, y: 0 };

/// The back picture open in the lightbox, with the levels and tiles that a zoom reads.
async fn open_zoomable() -> SavedEditor {
    let mut editor = open().await;
    let level = |side| BridgeTileLevel { width: side, height: side, columns: 1, rows: 1 };
    let levels = [3000, 1500, 750, 375].map(level).to_vec();
    let back = source("back");
    editor.images.answer_levels(&back, Ok(BridgePictureTiles { tile_edge: 4096, levels }));
    for level in 0..4 {
        editor.images.answer_tile(&back, PictureTileKey { level, ..LEVEL_ZERO }, Ok(png()));
    }
    editor.open_back_picture();
    editor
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

    /// Whether the sheet's control `label` takes a click.
    fn takes(&mut self, label: &str) -> bool {
        self.window.input.activate_accessibility();
        let nodes = self.window.input.read_in_order();
        let control = nodes.iter().find(|node| node["aria"]["label"] == label);
        takes_clicks(control.unwrap_or_else(|| panic!("the sheet offers {label}")))
    }

    /// The width in pixels of each picture drawn in the cover's well.
    fn drawn_cover(&mut self) -> Vec<i32> {
        let well = self.window.input.visual.debug_bounds("release-editor-cover");
        let well = well.expect("the editor shows its cover");
        self.window.input.visual.update(|window, _| {
            let well = well.scale(window.scale_factor());
            let pictures = window.painted_pictures().into_iter();
            let inside = pictures.filter(|picture| well.contains(&picture.bounds.center()));
            inside.map(|picture| picture.tile.bounds.size.width.0).collect()
        })
    }

    /// The versions of the release's own cover that core was asked to read.
    fn read_covers(&self) -> Vec<&'static str> {
        let reads = self.calls("fetch_library_image_bytes");
        let read = |version: &&str| {
            let cover = format!("{:?}", head_cover(version));
            reads.iter().any(|arguments| arguments.starts_with(&cover))
        };
        ["1", "2"].into_iter().filter(read).collect()
    }

    /// The reads of the back picture's levels and tiles, in the order core got them.
    fn tile_reads(&self) -> Vec<String> {
        let calls = self.window.app.host.line.calls().into_iter();
        calls
            .filter(|call| call.name.starts_with("picture_tile"))
            .map(|call| format!("{} {}", call.name, call.arguments))
            .collect()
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
async fn opens_change_cover(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.press_answering("Change the cover", "release-editor-cover", 1);
    editor.answer_gallery(None);
    assert_eq!(editor.calls("subscribe_release_gallery").len(), 1);
    assert_eq!(editor.calls("refresh_release_covers"), [format!("\"{RELEASE}\"")]);
    assert!(editor.paints("Change cover") && editor.paints("front.png"));
    // The picker opens on the cover, so it offers no change.
    assert!(!editor.takes("Use as cover"));
    assert!(editor.calls("change_cover").is_empty());
    editor.finish();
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
    let mut form = form_with_pictures();
    form.head.as_mut().expect("a saved release has a head").cover = Some(head_cover("1"));
    let mut fixtures = fixtures();
    // The two versions of the cover differ in width, which tells which one is drawn.
    fixtures.covers = [("1", 2), ("2", 3)]
        .map(|(version, width)| {
            let cover = BridgeCoverImageSource::Library { image: head_cover(version) };
            (cover, blank_png(width, width))
        })
        .into();
    let mut editor = SavedEditor::open_with(form, fixtures, changed, |_| {}).await;
    assert_eq!(editor.read_covers(), ["1"]);
    assert_eq!(editor.drawn_cover(), [2]);
    editor.press_answering("Change the cover", "release-editor-cover", 1);
    editor.answer_gallery(None);
    let tile: &'static str = format!("cover-tile:{:?}", key("back")).leak();
    editor.press("Choose the back picture", tile);
    editor.answer_gallery(Some("back"));
    editor.press_answering("Use as cover", "cover-use", 1);
    let picked = BridgeCoverSelection::ReleaseImage { file_id: "back".into() };
    assert_eq!(editor.calls("change_cover"), [format!("{RELEASE}, {picked:?}")]);
    assert!(editor.calls("save_release_edit").is_empty());
    // The sheet of the cover closes over the editor.
    assert!(!editor.window.shows("cover-done") && editor.is_open());

    let mut head = form_with_pictures().head.expect("a saved release has a head");
    head.cover = Some(head_cover("2"));
    editor.editing.publish_head(head);
    editor.window.app.settle().unwrap();
    assert_eq!(editor.read_covers(), ["1", "2"]);
    assert_eq!(editor.drawn_cover(), [3]);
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
    let mut editor = open_zoomable().await;
    let drawn = editor.window.input.visual.debug_bounds("lightbox-drawn");
    let fitted = drawn.expect("the lightbox draws the picture");
    let budget = WorkBudget::discrete("Pinch the picture")
        .allow_draws(4, "the pinch, the zoom, the levels and the tile");
    editor.window.counted(budget, |input| {
        input.visual.simulate_event(PinchEvent {
            position: fitted.center(),
            delta: 1.,
            modifiers: Modifiers::none(),
            phase: TouchPhase::Moved,
        });
    });

    let zoomed = editor.window.input.visual.debug_bounds("lightbox-drawn");
    assert!(zoomed.expect("the lightbox draws the picture").size.width > fitted.size.width);
    let reads = editor.tile_reads();
    let levels = format!("picture_tiles {:?}", source("back"));
    assert_eq!(reads.iter().filter(|read| **read == levels).count(), 1, "{reads:?}");
    assert!(reads.iter().any(|read| read.starts_with("picture_tile ")), "{reads:?}");
    assert!(editor.lightbox_shows("back.png"));
    editor.finish();
}

#[gpui::test]
async fn double_click_zooms_editor_lightbox(_cx: &mut TestAppContext) {
    let mut editor = open_zoomable().await;

    let drawn = editor.window.input.visual.debug_bounds("lightbox-drawn");
    let fitted = drawn.expect("the lightbox draws the picture");
    let at = off_middle(fitted);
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

    let drawn = editor.window.input.visual.debug_bounds("lightbox-drawn");
    let zoomed = drawn.expect("the lightbox draws the picture");
    assert!(zoomed.size.width > fitted.size.width, "{zoomed:?}");
    assert!(apart(off_middle(zoomed), at) < 1., "{zoomed:?}");
    let back = source("back");
    assert_eq!(
        editor.tile_reads(),
        [format!("picture_tiles {back:?}"), format!("picture_tile {back:?}, {LEVEL_ZERO:?}")]
    );
    editor.finish();
}

#[gpui::test]
async fn a_running_apply_turns_find_release_off(_cx: &mut TestAppContext) {
    let mut editor = open().await;
    editor.pick_a_pressing_that_keeps_applying();
    editor.change_the_cover_of_an_unlinked_release();
    assert!(!editor.takes("Find release…"));
    editor.window.app.host.line.release("apply_release_edit_catalog");
    editor.window.app.settle().unwrap();
    assert!(editor.takes("Find release…"));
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
