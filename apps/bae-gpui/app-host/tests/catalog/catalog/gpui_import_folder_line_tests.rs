//! The folder line names the queue tab the folder is on, and shows the folder in the file
//! manager.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::BridgeTriageTab;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_release_editing::{FolderPaths, GpuiImportFolderLine};
use bae_gpui_services::file_manager::FileManagerError;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{Task, TestAppContext};

use crate::{
    stage::stacked,
    stage::{close, stage, theme},
    test_strings::english,
    FakeApp,
};

/// Folders the line is told of as soon as its button asks.
fn listed(paths: Vec<Vec<u8>>) -> FolderPaths {
    Rc::new(move |_| Task::ready(Some(paths.clone())))
}

#[test]
fn test_header_states_current_placement() {
    let strings = english();
    assert_eq!(GpuiImportFolderLine::label(BridgeTriageTab::Pending, &strings), "Found");
    assert_eq!(GpuiImportFolderLine::label(BridgeTriageTab::Done, &strings), "Imported");
    assert_eq!(GpuiImportFolderLine::label(BridgeTriageTab::Skipped, &strings), "Skipped");
}

/// The folder button shows the folder of the row the line is about, and hands a refusal to the
/// handler for errors.
#[gpui::test]
async fn show_in_file_manager_selects_the_rows_folder(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let row: Rc<RefCell<&str>> = Rc::new(RefCell::new("/watch/First"));
    let shown: Rc<RefCell<Vec<Vec<u8>>>> = Rc::default();
    let reported: Rc<RefCell<Vec<FileManagerError>>> = Rc::default();
    let (on_screen, showing, reporting) = (row.clone(), shown.clone(), reported.clone());
    let mut window = stage(&app, move |window, cx| {
        let (showing, reporting) = (showing.clone(), reporting.clone());
        let folder = *on_screen.borrow();
        GpuiImportFolderLine {
            id: "folder-line".into(),
            tab: Some(BridgeTriageTab::Pending),
            folder_name: folder.into(),
            folder_paths: listed(vec![folder.as_bytes().to_vec()]),
            navigate: Rc::new(|_, _| {}),
            show_folder: Rc::new(move |folder, _, _| {
                showing.borrow_mut().push(folder);
                Task::ready(Err(FileManagerError::Failed))
            }),
            report: Rc::new(move |error, _, _| reporting.borrow_mut().push(error)),
            theme: theme(),
        }
        .element(&english(), window, cx)
    })
    .await;

    app.counted(WorkBudget::discrete("Show the folder"), |_| window.click("folder-line-show"));
    assert_eq!(*shown.borrow(), [b"/watch/First".to_vec()]);
    assert_eq!(*reported.borrow(), [FileManagerError::Failed]);

    *row.borrow_mut() = "/watch/Second";
    window.visual.update(|window, _| window.refresh());
    app.cx.run_until_parked();
    app.counted(WorkBudget::discrete("Show the next folder"), |_| window.click("folder-line-show"));
    assert_eq!(*shown.borrow(), [b"/watch/First".to_vec(), b"/watch/Second".to_vec()]);

    close(window);
    app.finish();
}

/// A press while an earlier show still runs drops that show, so its failure is never said.
#[gpui::test]
async fn a_second_press_drops_the_first_show(_cx: &mut TestAppContext) {
    let mut app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let answers: Rc<RefCell<Vec<async_channel::Sender<FileManagerError>>>> = Rc::default();
    let reported: Rc<RefCell<Vec<FileManagerError>>> = Rc::default();
    let (asked, reporting) = (answers.clone(), reported.clone());
    let mut window = stage(&app, move |window, cx| {
        let (asked, reporting) = (asked.clone(), reporting.clone());
        GpuiImportFolderLine {
            id: "folder-line".into(),
            tab: None,
            folder_name: "First".into(),
            folder_paths: listed(vec![b"/watch/First".to_vec()]),
            navigate: Rc::new(|_, _| {}),
            show_folder: Rc::new(move |_, _, cx| {
                let (answer, answered) = async_channel::bounded(1);
                asked.borrow_mut().push(answer);
                cx.spawn(async move |_| answered.recv().await.map_or(Ok(()), Err))
            }),
            report: Rc::new(move |error, _, _| reporting.borrow_mut().push(error)),
            theme: theme(),
        }
        .element(&english(), window, cx)
    })
    .await;

    app.counted(WorkBudget::discrete("Show the folder"), |_| window.click("folder-line-show"));
    app.counted(WorkBudget::discrete("Show it again"), |_| window.click("folder-line-show"));
    // The first show's task is gone, so nothing hears its answer.
    assert!(answers.borrow()[0].try_send(FileManagerError::Missing).is_err());
    answers.borrow()[1].try_send(FileManagerError::Failed).unwrap();
    app.cx.run_until_parked();
    assert_eq!(*reported.borrow(), [FileManagerError::Failed]);

    close(window);
    app.finish();
}

/// A screen reader hears the tab and the folder button as buttons, and Tab reaches them in the
/// order they read.
#[gpui::test]
async fn the_tab_then_the_folder_button_take_focus(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (mut window, _) = stacked(&app, |_, window, cx| {
        GpuiImportFolderLine {
            id: "folder-line".into(),
            tab: Some(BridgeTriageTab::Pending),
            folder_name: "First".into(),
            folder_paths: listed(vec![b"/watch/First".to_vec()]),
            navigate: Rc::new(|_, _| {}),
            show_folder: Rc::new(|_, _, _| Task::ready(Ok(()))),
            report: Rc::new(|_, _, _| {}),
            theme: theme(),
        }
        .element(&english(), window, cx)
    })
    .await;
    window.activate_accessibility();
    app.cx.run_until_parked();

    let mut order = Vec::new();
    for step in 0..2 {
        match step {
            // Nothing has focus yet, so no element takes a Tab keystroke.
            0 => window.visual.update(|window, cx| window.focus_next(cx)),
            _ => window.shortcut("tab"),
        }
        app.cx.run_until_parked();
        let tree = window.tree();
        let focused = &tree["nodes"][tree["gpui_focus"].as_str().unwrap()]["aria"];
        order.push(format!("{} {}", focused["role"], focused["label"]));
    }
    assert_eq!(order, [r#""Button" "Found""#, r#""Button" "Show in file manager""#]);

    close(window);
    app.finish();
}
