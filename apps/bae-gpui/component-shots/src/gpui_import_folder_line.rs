use std::rc::Rc;

use bae_gpui_bae_kit::{theme::ThemeSpace, BridgeTriageTab};
use bae_gpui_release_editing::GpuiImportFolderLine;
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, ParentElement, Styled, Task, Window};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.import-folder-line.default", draw)];

fn draw(window: &mut Window, cx: &mut App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let line = GpuiImportFolderLine {
        id: "folder-line".into(),
        tab: Some(BridgeTriageTab::Pending),
        folder_name: "Mara Quill - Low Tide Hours (1992) [FLAC]".into(),
        folder_paths: Rc::new(|_| Task::ready(None)),
        navigate: Rc::new(|_, _| unreachable!("a shot goes to no tab")),
        show_folder: Rc::new(|_, _, _| unreachable!("a shot shows no folder")),
        report: Rc::new(|_, _, _| unreachable!("a shot shows no folder")),
        theme: look.theme(),
    };
    let line = line.element(&look.strings(), window, cx);
    preview(div().w_full().px(ThemeSpace::EDGE).child(line))
}
