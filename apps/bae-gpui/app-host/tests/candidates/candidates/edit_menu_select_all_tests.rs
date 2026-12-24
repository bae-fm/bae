//! Edit's Select All and Ctrl+A: in the import list they select every release the list shows,
//! past the rows it has loaded, and in the filter field they select the field's text.

use bae_gpui_app_host::import_fixtures::request;
use bae_gpui_form_fields::edit_actions;
use gpui::TestAppContext;

use super::{
    import_selection_interaction_tests::two_hundred,
    sidebar_stage::{changes, page, release_key, SidebarStage},
};

#[gpui::test]
async fn select_all_reaches_every_listed_row_and_still_selects_text(_cx: &mut TestAppContext) {
    let mut fixtures = two_hundred();
    let filtered = |text: &str| {
        let mut request = request();
        request.view.filter_text = text.into();
        request
    };
    for text in ["Album", "Z"] {
        fixtures.pages.set(filtered(text), vec![Ok(page(Vec::new(), (200, 0, 0)))]);
    }
    let selected = vec![release_key(1)];
    changes(&mut fixtures, request(), filtered("Album"), selected.clone());
    changes(&mut fixtures, filtered("Album"), filtered("Z"), selected.clone());
    changes(&mut fixtures, filtered("Z"), request(), selected);
    let mut stage = SidebarStage::beside_the_pane(fixtures).await;

    stage.click("Release 1");
    stage.keys("ctrl-a");
    assert!(stage.lists("200 selected"));

    stage.click("Release 1");
    assert!(!stage.lists("200 selected"));
    stage.window.visual.dispatch_action(edit_actions::SelectAll);
    stage.app.settle().unwrap();
    assert!(stage.lists("200 selected"));

    stage.click("Release 1");
    stage.click_named("Filter");
    stage.window.visual.write_to_clipboard(gpui::ClipboardItem::new_string("Album".into()));
    stage.keys("ctrl-v");
    stage.keys("ctrl-a");
    stage.window.visual.simulate_input("Z");
    stage.app.settle().unwrap();
    let typed = stage.ui.read_with(&stage.app.cx, |ui, _| ui.import_filters().text.clone());
    assert_eq!(typed, "Z");
    stage.keys("ctrl-a delete");
    assert!(stage.lists("Release 1"));
    assert_eq!(stage.selected().len(), 1);
    assert_eq!(stage.calls("keys").len(), 2);
    stage.finish();
}
