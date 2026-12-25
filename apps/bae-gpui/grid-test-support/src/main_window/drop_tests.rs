//! Spec, §3.1: a folder that a person drops on the window goes to Import once, whichever part
//! of the window takes the drop.

use std::{fs, path::PathBuf};

use bae_gpui_app_host::FakeApp;
use bae_gpui_work_budgets::{
    folder_drop_on_import, folder_drop_on_library, show_section, WorkBudget,
};
use gpui::{point, px, ExternalPaths, FileDropEvent, TestAppContext};

use super::app_stage::{open, paints, FIRST_ALBUM};

/// A folder that a person drags from another program.
#[expect(clippy::disallowed_methods, reason = "what a person drags lies outside the library")]
fn dragged() -> (tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().expect("a temporary folder");
    let folder = directory.path().join("Low Tide Hours");
    fs::create_dir(&folder).expect("a folder");
    (directory, folder)
}

/// Drags `folder` to the middle of the window's section and lets it go there.
fn drop_folder(app: &mut FakeApp, folder: PathBuf, budget: WorkBudget) {
    let position = point(px(700.), px(350.));
    let paths = ExternalPaths(vec![folder].into());
    app.interaction(budget, |window| {
        window.visual.simulate_event(FileDropEvent::Entered { position, paths });
        window.visual.simulate_event(FileDropEvent::Pending { position });
        window.visual.simulate_event(FileDropEvent::Submit { position });
    });
}

mod a_folder_dropped_on_the_window_is_added_once {
    use super::*;

    #[gpui::test]
    async fn on_the_library(_cx: &mut TestAppContext) {
        let mut app = open(|_| {}).await;
        let (_directory, folder) = dragged();
        drop_folder(&mut app, folder, folder_drop_on_library());
        assert_eq!(app.host.line.call_count("add_watched_folder"), 1);
        assert!(!paints(&mut app, FIRST_ALBUM));
        app.finish();
    }

    #[gpui::test]
    async fn on_import(_cx: &mut TestAppContext) {
        let mut app = open(|_| {}).await;
        app.interaction(show_section(), |window| window.click("section-tab-importing"));
        let (_directory, folder) = dragged();
        drop_folder(&mut app, folder, folder_drop_on_import());
        assert_eq!(app.host.line.call_count("add_watched_folder"), 1);
        app.finish();
    }
}
