use std::rc::Rc;

use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{AccentChoice, GpuiTheme},
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_storage_manager::QueueRow;
use gpui::{
    Context, FocusHandle, IntoElement, ParentElement, Render, Styled, TestAppContext, Window,
};

use crate::component_window::{dark_theme, ComponentWindow};

struct RowWindow {
    theme: GpuiTheme,
    cancel: FocusHandle,
}

impl Render for RowWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let cancel = QueueRow::cancel_button(
            "queue-row-cancel",
            "Cancel".into(),
            &self.cancel,
            self.theme,
            Rc::new(|_, _| ()),
            cx,
        );
        let row = QueueRow {
            icon: "keep.svg",
            content: vec!["Blue Room".into_any_element()],
            queued: None,
            cancel: Some(cancel),
            below: None,
        }
        .element(self.theme, TextDirection::LeftToRight, cx);
        ViewWorkCounter::root(gpui::div().size_full().child(row), cx)
    }
}

/// A queue row's cancel control is named for what it cancels.
#[gpui::test]
async fn queue_row_cancel(_cx: &mut TestAppContext) {
    let mut view = ComponentWindow::open(|_, cx| RowWindow {
        theme: dark_theme(AccentChoice::Mint),
        cancel: cx.focus_handle(),
    })
    .await;
    view.input.activate_accessibility();
    let tree = view.input.tree();
    let nodes: Vec<_> = tree["nodes"].as_object().expect("GPUI reports nodes").values().collect();
    let images: Vec<_> = nodes.iter().filter(|node| node["aria"]["role"] == "Image").collect();
    assert!(images.is_empty(), "listed images {images:?}");
    assert!(
        nodes
            .iter()
            .any(|node| node["aria"]["role"] == "Button" && node["aria"]["label"] == "Cancel"),
        "listed {nodes:?}"
    );
    view.finish();
}
