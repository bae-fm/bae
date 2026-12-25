//! What the person does with a row, a group's header and a broken folder's row.

use bae_gpui_bae_kit::{
    BridgeCandidateAction, BridgeCandidateActionGroup, BridgeFolderReleaseDecisionKey,
    BridgeInvalidCandidate, BridgeInvalidReason, BridgeSelectionOffer, BridgeTriageGroup,
};
use bae_gpui_services::import_candidate_action_offer::ImportCandidateActionOffer;
use bae_gpui_work_budgets::import_list_press;
use gpui::{point, px, Modifiers, MouseButton, Pixels, Point, TestAppContext};

use super::import_rows::{done_imported_row, ImportRows};

fn right_click(rows: &mut ImportRows, at: Point<Pixels>) {
    let input = &mut rows.input;
    rows.app.counted(import_list_press("Open a row's menu"), |_| {
        input.visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
        input.visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    });
}

fn press(rows: &mut ImportRows, keys: &str) {
    for key in keys.split(' ') {
        let input = &mut rows.input;
        rows.app.counted(import_list_press("Choose a menu line"), |_| input.shortcut(key));
    }
}

#[gpui::test]
async fn a_rows_menu_opens_the_release_and_runs_cores_offers(_cx: &mut TestAppContext) {
    let mut rows = ImportRows::open().await;
    rows.input.activate_accessibility();
    let skip = BridgeSelectionOffer {
        action: BridgeCandidateAction::Skip,
        count: 1,
        enabled: true,
        group: BridgeCandidateActionGroup::Placement,
    };
    rows.offers.borrow_mut().push(ImportCandidateActionOffer::new(&skip, Some(b"key".to_vec())));
    rows.row(done_imported_row());
    rows.input.accessible_node("ListItem", "Album Title Sixteen, Artist Name");
    // The row's name lists its words, so no text of the row is read again.
    assert!(rows.input.read_aria().iter().all(|aria| aria["role"] != "Label"));
    let at = point(px(100.), px(20.));

    right_click(&mut rows, at);
    assert_eq!(rows.names("MenuItemRadio"), ["Show in library", "Skip"]);
    press(&mut rows, "down enter");
    assert_eq!(rows.asked(), ["library preview-release"]);

    right_click(&mut rows, at);
    press(&mut rows, "down down enter");
    assert_eq!(rows.asked(), ["perform Skip"]);
    rows.finish();
}

#[gpui::test]
async fn a_header_folds_its_group_and_combines_it(_cx: &mut TestAppContext) {
    let mut rows = ImportRows::open().await;
    rows.input.activate_accessibility();
    let group = BridgeTriageGroup {
        key: BridgeFolderReleaseDecisionKey {
            watched_folder_path: b"/library".to_vec(),
            relative_folder: b"Field Recordings".to_vec(),
        },
        name: "Field Recordings".into(),
        combinable: true,
    };
    rows.header(group, true);
    // The header starts the column, at the window's corner.
    let at = point(px(100.), px(12.));

    let input = &mut rows.input;
    rows.app.counted(import_list_press("Fold a group"), |_| {
        input.visual.simulate_click(at, Modifiers::none());
    });
    assert_eq!(rows.asked(), ["expand Field Recordings false"]);

    right_click(&mut rows, at);
    assert_eq!(rows.names("MenuItemRadio"), ["Combine as one release"]);
    press(&mut rows, "down enter");
    assert_eq!(rows.asked(), ["combine Field Recordings"]);
    rows.finish();
}

#[gpui::test]
async fn a_broken_folder_shows_and_separates(_cx: &mut TestAppContext) {
    let mut rows = ImportRows::open().await;
    rows.input.activate_accessibility();
    rows.invalid(BridgeInvalidCandidate {
        candidate_key: b"broken".to_vec(),
        folder_path: b"/library/broken".to_vec(),
        source_folder_name: "Broken".into(),
        watched_folder_path: b"/library".to_vec(),
        separable: true,
        reason: BridgeInvalidReason::DamagedAudio { count: 2 },
        tags: None,
        cover: None,
    });
    assert_eq!(rows.names("ListItem"), ["Broken, 2 audio files are damaged"]);
    // The row's name lists its words, so no text of the row is read again.
    assert!(rows.input.read_aria().iter().all(|aria| aria["role"] != "Label"));
    let at = point(px(100.), px(20.));

    right_click(&mut rows, at);
    assert_eq!(rows.names("MenuItemRadio"), ["Show in file manager", "Keep as separate releases"]);
    press(&mut rows, "down enter");
    assert_eq!(rows.asked(), ["folder /library/broken"]);

    right_click(&mut rows, at);
    press(&mut rows, "down down enter");
    assert_eq!(rows.asked(), ["separate broken"]);
    rows.finish();
}
