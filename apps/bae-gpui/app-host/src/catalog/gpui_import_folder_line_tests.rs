//! The folder line names the queue tab the folder is on, and shows the folder in the file
//! manager.

use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::BridgeTriageTab;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_release_editing::GpuiImportFolderLine;
use bae_gpui_services::file_manager::FileManagerError;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{Task, TestAppContext};

use crate::{
    notices_rows_steps::{close, stage, theme},
    test_strings::english,
    FakeApp,
};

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
            folder_paths: vec![folder.as_bytes().to_vec()],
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
