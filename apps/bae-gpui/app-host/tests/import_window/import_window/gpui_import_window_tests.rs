//! What the section shows for each selection, the lightbox over a folder's images and the
//! folders a person drops on it.

use std::{
    fs,
    path::{Path, PathBuf},
};

use bae_gpui_app_host::component_window::{enabled, takes_clicks};
use bae_gpui_app_host::editor_fixtures::owe_search_reads;
use bae_gpui_app_host::folder_fixtures::{Reads, FIRST, SECOND};
use bae_gpui_app_host::release_gallery;
use bae_gpui_app_host::screen_reader::screen_reader_opens_and_closes;
use bae_gpui_bae_kit::{
    path_bytes, BridgeCandidateAction, BridgeCandidateActionGroup, BridgeCandidateImportStatus,
    BridgeCoverKey, BridgeError, BridgeErrorCategory, BridgeImportStep, BridgeImportedRelease,
    BridgeMetadataPresentation, BridgePrepareStep, BridgeReleaseGalleryRequest, BridgeReleasePart,
    BridgeSelectionOffer, BridgeTriageTab,
};
use bae_gpui_work_budgets::{
    import_pane_follow_skipped, import_pane_retry_imported, import_pane_separate_unpicked,
    import_section_drag_away, import_section_drop, WorkBudget,
};
use gpui::{point, px, ExternalPaths, FileDropEvent, Modifiers, Pixels, Point, TestAppContext};

use super::section_stage::{SectionStage, ALBUM, BROKEN, RELEASE};

/// The pressing that a search of the imported release lists.
const PRESSING: &str = "pressing:MusicBrainz:hr-1042-mb";

/// A draft of the folder `name`, which the pane's line states.
fn draft(key: &[u8], name: &str) -> Reads {
    let mut reads = Reads::draft(key, name, BridgeMetadataPresentation::Draft);
    reads.head.candidate.source_folder_name = name.into();
    reads
}

/// [`draft`] whose head says an import of the folder has got to `status`.
fn imported_to(status: BridgeCandidateImportStatus) -> Reads {
    let mut reads = draft(FIRST, "Northern Sound");
    reads.head.import_status = Some(status);
    reads
}

#[gpui::test]
async fn asks_for_a_folder_until_one_is_selected(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    assert!(stage.paints("Select a folder"));
    assert!(stage.paints("Choose a scanned folder to search for metadata."));

    // The selected folder's reads have not answered, so the pane says nothing about it.
    stage.select(&[FIRST]);
    assert!(!stage.paints("Select a folder"));
    assert!(!stage.paints("Northern Sound"));

    stage.answer(draft(FIRST, "Northern Sound"));
    assert!(stage.paints("Northern Sound"));

    stage.select(&[]);
    assert!(stage.paints("Select a folder"));
    stage.finish();
}

#[gpui::test]
async fn invites_a_library_that_watches_no_folder_to_add_one(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open_over(false).await;
    assert!(stage.paints("Add a folder to import music from"));
    assert!(!stage.paints("Select a folder"));
    stage.finish();
}

#[gpui::test]
async fn shows_the_pane_for_several_folders(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST, SECOND]);
    assert!(stage.shows("bulk-card"), "{:?}", stage.window.painted_words());
    assert!(!stage.paints("Select a folder"));
    stage.finish();
}

#[gpui::test]
async fn looks_into_a_folder_that_failed_the_scan(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    stage.select(&[BROKEN]);
    stage.answer_broken_folder();
    assert!(stage.paints("Broken Folder"));
    stage.finish();
}

#[gpui::test]
async fn follows_skipped_link(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::skipping_the_broken_folder().await;
    stage.select(&[BROKEN]);
    stage.answer_broken_folder();
    let asked = stage.shown_request().expect("the list shows the Found tab");
    stage.counted(import_pane_follow_skipped(), |stage| {
        stage.window.click("import-folder-line-tab");
    });
    let call = (asked, BROKEN.to_vec());
    assert_eq!(stage.calls("reveal_candidate"), [format!("{call:?}")]);
    let shown = stage.shown_request().expect("the list shows the Skipped tab");
    assert_eq!(shown.view.tab, BridgeTriageTab::Skipped);
    stage.selection.read_with(&stage.app.cx, |selection, _| {
        assert_eq!(selection.keys().iter().collect::<Vec<_>>(), [&BROKEN.to_vec()]);
    });
    assert!(stage.paints("Folder skipped"));
    stage.finish();
}

#[gpui::test]
async fn shows_the_step_of_an_import_that_runs(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST]);
    let step = BridgeImportStep::Preparing { step: BridgePrepareStep::ValidatingSourceFiles };
    stage.answer(imported_to(BridgeCandidateImportStatus::Importing { step }));
    assert!(stage.paints("Validating source files…"));
    assert!(!stage.shows("release-editor-identify-import"));
    stage.finish();
}

#[gpui::test]
async fn shows_the_release_an_import_made(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST]);
    stage.answer(imported_release(ALBUM));
    assert!(stage.shows("release-editor-identify-save"), "the release's editor");
    stage.click("View in library", "import-view-in-library", 0);
    assert_eq!(*stage.asked.borrow(), [format!("view {ALBUM}")]);
    stage.finish();
}

/// Where on the pane the person drags.
fn over_pane() -> Point<Pixels> {
    point(px(800.), px(300.))
}

/// Drags `paths` from another program onto the pane.
fn drag_onto_section(stage: &mut SectionStage, paths: Vec<PathBuf>) {
    let (position, paths) = (over_pane(), ExternalPaths(paths.into()));
    stage.window.visual.simulate_event(FileDropEvent::Entered { position, paths });
    stage.window.visual.simulate_event(FileDropEvent::Pending { position });
}

/// Drags `paths` onto the pane and lets them go there.
fn drop_on_section(stage: &mut SectionStage, paths: Vec<PathBuf>) {
    stage.counted(import_section_drop(), |stage| {
        drag_onto_section(stage, paths);
        stage.window.visual.simulate_event(FileDropEvent::Submit { position: over_pane() });
    });
}

/// A folder of two folders and a file.
#[expect(clippy::disallowed_methods, reason = "what a person drags lies outside the library")]
fn dragged() -> (tempfile::TempDir, PathBuf, PathBuf, PathBuf) {
    let directory = tempfile::tempdir().expect("a temporary folder");
    let (first, second) = (directory.path().join("first"), directory.path().join("second"));
    fs::create_dir(&first).expect("a folder");
    fs::create_dir(&second).expect("a folder");
    let file = directory.path().join("notes.txt");
    fs::write(&file, "notes").expect("a file");
    (directory, first, second, file)
}

fn added(folder: &Path) -> String {
    format!("{:?}", path_bytes(folder))
}

#[gpui::test]
async fn takes_in_each_folder_of_a_drop_and_refuses_a_file(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    let (_directory, first, second, file) = dragged();
    drop_on_section(&mut stage, vec![first.clone(), file, second.clone()]);
    assert_eq!(stage.calls("add_watched_folder"), [added(&first), added(&second)]);
    assert_eq!(stage.error().as_deref(), Some("Choose a folder to import, not a file"));
    stage.finish();
}

#[gpui::test]
async fn a_dropped_file_sends_no_call(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    let (_directory, _, _, file) = dragged();
    drop_on_section(&mut stage, vec![file]);
    assert_eq!(stage.calls("add_watched_folder"), Vec::<String>::new());
    assert_eq!(stage.error().as_deref(), Some("Choose a folder to import, not a file"));
    stage.finish();
}

#[gpui::test]
async fn a_cancelled_drag_takes_in_nothing(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    let (_directory, first, ..) = dragged();
    stage.counted(import_section_drag_away(), |stage| {
        drag_onto_section(stage, vec![first]);
        stage.window.visual.simulate_event(FileDropEvent::Exited);
    });
    assert_eq!(stage.calls("add_watched_folder"), Vec::<String>::new());
    assert_eq!(stage.error(), None);
    stage.finish();
}

#[gpui::test]
async fn a_refused_drop_is_told_after_the_section_closes(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    let (_directory, first, ..) = dragged();
    let refusal = BridgeError::config("Test refusal");
    stage.app.host.line.refuse_next("add_watched_folder", refusal);
    stage.app.host.line.hold("add_watched_folder");
    drop_on_section(&mut stage, vec![first.clone()]);
    stage.close_section();
    stage.app.host.line.release("add_watched_folder");
    stage.settle();
    assert_eq!(stage.calls("add_watched_folder"), [added(&first)]);
    let line = "Could not add folder: Something went wrong with your settings.";
    assert_eq!(stage.error().as_deref(), Some(line));
    stage.finish();
}

#[gpui::test]
async fn a_new_selection_closes_the_folders_lightbox(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST]);
    stage.answer(draft(FIRST, "Northern Sound"));
    stage.click("Open a picture", "import-image-button-cover.jpg", 1);
    assert!(stage.shows("folder-lightbox-waiting"));
    stage.show_folder_images(FIRST);
    assert!(stage.shows("lightbox-picture"), "{:?}", stage.window.painted_words());

    stage.select(&[SECOND]);
    assert!(!stage.shows("lightbox-picture"));
    stage.finish();
}

#[gpui::test]
async fn a_section_that_closes_takes_its_lightbox_along(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::showing_a_draft("Northern Sound").await;
    stage.click("Open a picture", "import-image-button-cover.jpg", 1);
    stage.show_folder_images(FIRST);
    assert!(stage.shows("lightbox-picture"), "{:?}", stage.window.painted_words());

    stage.close_section();
    assert!(!stage.shows("lightbox-picture"));
    stage.finish();
}

/// A draft of the folder at [`FIRST`] read from two folders, which core offers to separate.
pub(super) fn combined_draft() -> Reads {
    let mut reads = draft(FIRST, "Northern Sound");
    reads.head.part_count = 2;
    let parts = ["Disc One", "Disc Two"].map(|name| BridgeReleasePart {
        folder_path: format!("/watch/{name}").into_bytes(),
        name: name.into(),
    });
    reads.head.candidate.parts = parts.to_vec();
    reads.head.live.offers = vec![BridgeSelectionOffer {
        action: BridgeCandidateAction::Separate,
        count: 1,
        enabled: true,
        group: BridgeCandidateActionGroup::Folder,
    }];
    reads
}

#[gpui::test]
async fn shows_a_folder_of_a_combined_release(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST]);
    stage.answer(combined_draft());
    assert!(stage.paints("Combined folders"));

    stage.click("Source folders", "import-combined-folders", 1);
    assert!(stage.paints("Disc Two"), "{:?}", stage.window.painted_words());
    stage.click("Choose a source folder", "menu-line-1", 1);
    assert_eq!(*stage.asked.borrow(), ["reveal /watch/Disc Two"]);
    stage.finish();
}

#[gpui::test]
async fn keeps_the_folders_as_separate_releases(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST]);
    stage.answer(combined_draft());

    stage.click("Keep as separate releases", "import-combined-separate", 2);
    assert_eq!(stage.calls("separate_selection").len(), 1);
    assert!(stage.shows("bulk-card"), "the releases it made are selected");
    stage.finish();
}

mod separate_does_nothing_once_another_folder_is_picked {
    use super::*;

    #[gpui::test]
    async fn while_the_picked_folder_is_read(_cx: &mut TestAppContext) {
        let mut stage = SectionStage::open().await;
        stage.select(&[FIRST]);
        stage.answer(combined_draft());

        // The folder before stays shown until the next one's reads answer.
        stage.select(&[SECOND]);
        assert!(stage.paints("Combined folders"));
        stage.click("Keep as separate releases", "import-combined-separate", 0);
        assert_eq!(stage.calls("separate_selection"), Vec::<String>::new());
        stage.finish();
    }

    #[gpui::test]
    async fn before_core_answers_the_pick(_cx: &mut TestAppContext) {
        let mut stage = SectionStage::open().await;
        stage.select(&[FIRST]);
        stage.answer(combined_draft());

        // The press lands while core still owes its answer for the pick: the pane shows the
        // first folder, and its button is off already.
        stage.counted(import_pane_separate_unpicked(), |stage| {
            stage.pick(&[SECOND]);
            stage.window.click("import-combined-separate");
        });
        assert_eq!(stage.calls("separate_selection"), Vec::<String>::new());
        assert!(stage.paints("Combined folders"));
        assert!(!stage.shows("bulk-card"), "the press selects nothing");
        stage.finish();
    }
}

#[gpui::test]
async fn a_left_folder_takes_no_change_before_the_selections_answer(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::showing_a_draft("Northern Sound").await;
    let press = |stage: &mut SectionStage| {
        stage.window.click("release-editor-identify-import");
        stage.window.click("album-title");
        stage.window.type_text("T");
        stage.window.visual.simulate_keystrokes("enter");
    };

    // core owes its answer for the pick until the stage settles, after the presses.
    let picking = WorkBudget::discrete("Press the folder before the pick's answer")
        .allow_draws(7, "GPUI draws the pick, both presses and releases, the key and the answer");
    stage.counted(picking, |stage| {
        stage.pick(&[SECOND]);
        press(stage);
    });
    // Then the picked folder's reads are out.
    let again = WorkBudget::discrete("Press the previous folder")
        .allow_draws(5, "GPUI draws both presses and releases and the key");
    stage.counted(again, press);
    assert_eq!(stage.calls("start_import"), Vec::<String>::new());
    assert_eq!(stage.calls("set_candidate_edit_field"), Vec::<String>::new());
    assert!(stage.fills("Northern Sound"));

    stage.answer(draft(SECOND, "Southern Sound"));
    stage.click("Press Import", "release-editor-identify-import", 1);
    assert_eq!(stage.calls("start_import").len(), 1);
    stage.finish();
}

#[gpui::test]
async fn an_imported_folders_editor_is_off_until_the_next_ones_reads_answer(
    _cx: &mut TestAppContext,
) {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST]);
    stage.answer(imported_release(ALBUM));
    let controls = |stage: &mut SectionStage| {
        ["Save", "Change cover", "Unlink"].map(|label| enabled(&mut stage.window, label))
    };
    assert_eq!(controls(&mut stage), [true, true, true]);
    let press = |stage: &mut SectionStage| {
        stage.window.click("release-editor-identify-save");
        stage.window.click("release-editor-cover");
        stage.window.click("release-editor-unlink");
    };

    let picking = WorkBudget::discrete("Press the editor before the pick's answer").allow_draws(
        7,
        "GPUI draws the editor turning off, the presses and releases and the answer",
    );
    stage.counted(picking, |stage| {
        stage.pick(&[SECOND]);
        press(stage);
    });
    // Then the picked folder's reads are out.
    let again = WorkBudget::discrete("Press the previous folder's editor")
        .allow_draws(6, "GPUI draws the presses and releases");
    stage.counted(again, press);
    assert_eq!(controls(&mut stage), [false, false, false]);
    assert_eq!(stage.calls("save_release_edit"), Vec::<String>::new());
    assert_eq!(stage.calls("subscribe_release_gallery"), Vec::<String>::new());
    assert_eq!(stage.calls("release_edit.change"), Vec::<String>::new());

    // The folder selected again takes changes.
    stage.select(&[FIRST]);
    stage.answer(imported_release(ALBUM));
    assert_eq!(controls(&mut stage), [true, true, true]);
    stage.click("Unlink", "release-editor-unlink", 1);
    assert_eq!(stage.calls("release_edit.change").len(), 1);
    stage.finish();
}

#[gpui::test]
async fn a_previous_imported_folders_search_takes_no_pick(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST]);
    stage.answer(imported_release(ALBUM));
    stage.click("Search", "release-editor-identify-search", 1);
    owe_search_reads(&stage.release_search);
    stage.settle();
    // The window draws the search from its cache once it redraws, so the press aims where the
    // row is now.
    let row = stage.window.visual.debug_bounds(PRESSING).expect("the search's row").center();
    let press = |stage: &mut SectionStage| {
        stage.window.visual.simulate_click(row, Modifiers::none());
    };
    stage.window.activate_accessibility();
    assert!(row_takes_clicks(&mut stage));

    let picking = WorkBudget::discrete("Pick before the pick's answer")
        .allow_draws(3, "GPUI draws the search turning off, the press and the answer");
    stage.counted(picking, |stage| {
        stage.pick(&[SECOND]);
        press(stage);
    });
    // Then the picked folder's reads are out.
    let again = WorkBudget::discrete("Pick in the previous folder's search")
        .allow_draws(2, "GPUI draws the press and the release");
    stage.counted(again, press);
    assert!(!row_takes_clicks(&mut stage));
    assert_eq!(stage.calls("apply_release_edit_catalog"), Vec::<String>::new());
    stage.finish();
}

/// Whether the row that a search lists for [`PRESSING`] takes a click.
fn row_takes_clicks(stage: &mut SectionStage) -> bool {
    takes_clicks(&stage.window.node_of_element(&PRESSING.into()))
}

#[gpui::test]
async fn a_search_opened_from_a_previous_folders_cover_is_off(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST]);
    stage.answer(imported_release(ALBUM));
    stage.click("Open the cover", "release-editor-cover", 1);
    let front = BridgeCoverKey::File { file_id: "front".into() };
    let mut pictureless = release_gallery::gallery(&[], &front);
    pictureless.catalog_linked = false;
    let request = BridgeReleaseGalleryRequest { release_id: RELEASE.into(), focus: None };
    stage.galleries.answer(request, Some(pictureless));
    stage.settle();
    // Core selects another folder while the sheet is open, as it does once it has combined
    // folders.
    stage.select(&[SECOND]);
    stage.click("Find a release", "cover-find-release", 1);
    owe_search_reads(&stage.release_search);
    stage.settle();

    let row = stage.window.visual.debug_bounds(PRESSING).expect("the search's row").center();
    stage.window.activate_accessibility();
    assert!(!row_takes_clicks(&mut stage));
    let pick = WorkBudget::discrete("Pick in the search of a previous folder's cover")
        .allow_draws(2, "GPUI draws the press and the release");
    stage.counted(pick, |stage| stage.window.visual.simulate_click(row, Modifiers::none()));
    assert_eq!(stage.calls("apply_release_edit_catalog"), Vec::<String>::new());
    stage.finish();
}

/// The folder at [`FIRST`] imported as the release, which the library files under `album`.
pub(super) fn imported_release(album: &str) -> Reads {
    let release = BridgeImportedRelease { release_id: RELEASE.into(), album_id: album.into() };
    imported_to(BridgeCandidateImportStatus::Complete { release })
}

#[gpui::test]
async fn keeps_the_editor_of_a_release_that_moves_to_another_album(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST]);
    stage.answer(imported_release(ALBUM));

    stage.candidates.head.answer(FIRST.to_vec(), Some(imported_release("other").head));
    stage.settle();
    assert_eq!(stage.calls("open_release_edit").len(), 1);
    stage.click("View in library", "import-view-in-library", 0);
    assert_eq!(*stage.asked.borrow(), ["view other"]);
    stage.finish();
}

#[gpui::test]
async fn retries_the_read_of_an_imported_release(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    let failure = BridgeError::Diagnostic {
        category: BridgeErrorCategory::Import,
        detail: "the release would not read".into(),
    };
    stage.editing.open_failure.replace(Some(failure));
    stage.select(&[FIRST]);
    stage.answer(imported_release(ALBUM));
    assert!(!stage.shows("release-editor-identify-save"));

    stage.counted(import_pane_retry_imported(), |stage| {
        stage.window.click("import-imported-failure-retry");
    });
    assert_eq!(stage.calls("open_release_edit").len(), 2);
    assert!(stage.shows("release-editor-identify-save"), "the release's editor");
    stage.finish();
}

#[gpui::test]
async fn asks_before_an_action_replaces_metadata(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST, SECOND]);
    let budget = WorkBudget::discrete("Clear metadata")
        .allow_draws(3, "GPUI draws the press, the release and the alert");
    stage.counted(budget, |stage| stage.window.click("bulk-clear-metadata"));
    assert!(stage.paints("This replaces metadata and cover choices"));
    assert_eq!(stage.calls("run_selection_action"), Vec::<String>::new());

    stage.click("Confirm", "alert-answer-0", 1);
    assert_eq!(stage.calls("run_selection_action").len(), 1);
    stage.finish();
}

/// Asserts that `reached` has each of `expected`, in that order.
fn assert_in_order(reached: &[(String, String)], expected: &[(&str, &str)]) {
    let mut rest = reached.iter();
    for (role, name) in expected {
        let found = rest.any(|(found_role, found_name)| found_role == role && found_name == name);
        assert!(found, "no {role} {name} in its place: {reached:?}");
    }
}

fn role_and_name(aria: &serde_json::Value) -> Option<(String, String)> {
    Some((aria["role"].as_str()?.to_owned(), aria["label"].as_str()?.to_owned()))
}

#[gpui::test]
async fn reads_and_tabs_through_the_list_and_then_the_pane(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::showing_a_draft("Northern Sound").await;
    stage.window.activate_accessibility();
    stage.settle();
    let controls = [
        ("Button", "Sorting, filtering and watched folders"),
        ("Button", "Show in file manager"),
        ("Button", "Automatic"),
        ("Button", "Search"),
        ("Button", "Metadata"),
        ("Button", "Import"),
        ("Button", "Change cover"),
        ("TextInput", "Album title"),
    ];
    let nodes = stage.window.read_in_order();
    let read: Vec<_> = nodes.iter().filter_map(|node| role_and_name(&node["aria"])).collect();
    assert_in_order(&read, &controls);

    let mut tabbed = Vec::new();
    for _ in 0..read.len() {
        stage.window.visual.update(|window, cx| window.focus_next(cx));
        stage.settle();
        tabbed.extend(role_and_name(&stage.window.focused_aria()));
    }
    assert_in_order(&tabbed, &controls);
    stage.finish();
}

#[gpui::test]
async fn a_screen_reader_opens_and_closes_the_source_folders(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST]);
    stage.answer(combined_draft());

    screen_reader_opens_and_closes(&mut stage.app, &mut stage.window, "import-combined-folders");
    stage.finish();
}
