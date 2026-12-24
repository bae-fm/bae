//! What the section shows for each selection, the lightbox over a folder's images and the
//! folders a person drops on it.

use std::{
    fs,
    path::{Path, PathBuf},
};

use bae_gpui_app_host::folder_fixtures::{Reads, FIRST, SECOND};
use bae_gpui_bae_kit::{
    path_bytes, BridgeCandidateImages, BridgeCandidateImportStatus, BridgeImportStep,
    BridgeImportedRelease, BridgeInvalidCandidate, BridgeInvalidCandidateFiles,
    BridgeInvalidReason, BridgeMetadataPresentation, BridgePrepareStep,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{point, px, ExternalPaths, FileDropEvent, TestAppContext};

use super::section_stage::{SectionStage, ALBUM, BROKEN, RELEASE};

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
    let head = BridgeInvalidCandidate {
        candidate_key: BROKEN.to_vec(),
        folder_path: BROKEN.to_vec(),
        source_folder_name: "Broken Folder".into(),
        watched_folder_path: b"/watch".to_vec(),
        separable: false,
        reason: BridgeInvalidReason::SameName { name: "01.flac".into() },
        tags: None,
        cover: None,
    };
    let key = BROKEN.to_vec();
    stage.invalid.head.answer(key.clone(), Some(head));
    stage.invalid.files.answer(key.clone(), Some(BridgeInvalidCandidateFiles { files: vec![] }));
    stage.invalid.images.answer(key, Some(BridgeCandidateImages { images: vec![] }));
    stage.settle();
    assert!(stage.paints("Broken Folder"));
    stage.finish();
}

#[gpui::test]
async fn a_second_selection_whose_answers_arrive_in_parts_shows_no_row_of_both(
    _cx: &mut TestAppContext,
) {
    let mut stage = SectionStage::open().await;
    stage.select(&[FIRST]);
    stage.answer(draft(FIRST, "Northern Sound"));

    stage.select(&[SECOND]);
    draft(SECOND, "Harbor Songs").answer_all_but_left_out(&stage.candidates);
    stage.settle();
    assert!(stage.paints("Northern Sound"), "the folder before stays");
    assert!(!stage.paints("Harbor Songs"));

    stage.candidates.left_out.answer(SECOND.to_vec(), None);
    stage.settle();
    assert!(stage.paints("Harbor Songs"));
    assert!(!stage.paints("Northern Sound"));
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
    let release = BridgeImportedRelease { release_id: RELEASE.into(), album_id: ALBUM.into() };
    stage.answer(imported_to(BridgeCandidateImportStatus::Complete { release }));
    assert!(stage.shows("release-editor-identify-save"), "the release's editor");
    stage.click("View in library", "import-view-in-library", 0);
    assert_eq!(*stage.asked.borrow(), [format!("view {ALBUM}")]);
    stage.finish();
}

/// Drags `paths` from another program onto the pane, and lets them go there.
fn drop_on_section(stage: &mut SectionStage, paths: Vec<PathBuf>) {
    let position = point(px(800.), px(300.));
    let paths = ExternalPaths(paths.into());
    stage.window.visual.simulate_event(FileDropEvent::Entered { position, paths });
    stage.window.visual.simulate_event(FileDropEvent::Pending { position });
    stage.window.visual.simulate_event(FileDropEvent::Submit { position });
    stage.settle();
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
    let position = point(px(800.), px(300.));
    let paths = ExternalPaths(vec![first].into());
    stage.window.visual.simulate_event(FileDropEvent::Entered { position, paths });
    stage.window.visual.simulate_event(FileDropEvent::Pending { position });
    stage.window.visual.simulate_event(FileDropEvent::Exited);
    stage.settle();
    assert_eq!(stage.calls("add_watched_folder"), Vec::<String>::new());
    assert_eq!(stage.error(), None);
    stage.finish();
}

#[gpui::test]
async fn a_library_that_closes_during_a_drop_shows_nothing(_cx: &mut TestAppContext) {
    let mut stage = SectionStage::open().await;
    let (_directory, first, ..) = dragged();
    stage.app.host.line.hold("add_watched_folder");
    drop_on_section(&mut stage, vec![first.clone()]);
    stage.close_section();
    stage.app.host.line.release("add_watched_folder");
    stage.settle();
    assert_eq!(stage.calls("add_watched_folder"), [added(&first)]);
    assert_eq!(stage.error(), None);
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
        let tree = stage.window.tree();
        let focused = tree["gpui_focus"].as_str().expect("a control has the keyboard");
        tabbed.extend(role_and_name(&tree["nodes"][focused]["aria"]));
    }
    assert_in_order(&tabbed, &controls);
    stage.finish();
}
