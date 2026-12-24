//! The question that says a cloud home comes first.

use std::{cell::Cell, rc::Rc};

use bae_gpui_settings_window::{GpuiLibraryAvatarMenuNoCloudHome, NoCloudHomeReason};
use gpui::TestAppContext;

use super::stack::Stack;
use crate::layer_window::LayerWindow;

/// The question for `reason` over its window, and how often it asked for the setup.
async fn open(reason: NoCloudHomeReason) -> (LayerWindow<Stack>, Rc<Cell<usize>>) {
    let asked = Rc::new(Cell::new(0));
    let counted = asked.clone();
    let window = LayerWindow::open("en-US", move |parts, window, cx| {
        let set_up =
            Rc::new(move |_: &mut gpui::Window, _: &mut gpui::App| counted.set(counted.get() + 1));
        GpuiLibraryAvatarMenuNoCloudHome::open(
            reason,
            set_up,
            &parts.stack,
            parts.theme.clone(),
            parts.strings.clone(),
            window,
            cx,
        );
        Stack::new(parts)
    })
    .await;
    (window, asked)
}

fn says(window: &mut LayerWindow<Stack>, words: &str) -> bool {
    window.component.input.painted_words().iter().any(|painted| painted.contains(words))
}

#[gpui::test]
async fn set_up_a_cloud_home_opens_the_setup(_cx: &mut TestAppContext) {
    let (mut window, asked) = open(NoCloudHomeReason::AddDevice).await;
    assert!(says(&mut window, "Add a device"));

    window.input("Press Set up", 3, "the press, the release and the closed sheet", |window| {
        window.click("no-cloud-home-set-up")
    });

    assert_eq!(asked.get(), 1);
    assert!(window.component.input.visual.debug_bounds("sheet").is_none());
    window.close();
}

#[gpui::test]
async fn cancel_closes_the_question(_cx: &mut TestAppContext) {
    let (mut window, asked) = open(NoCloudHomeReason::Invite).await;
    assert!(says(&mut window, "Invite someone"));

    window.input("Press Cancel", 3, "the press, the release and the closed sheet", |window| {
        window.click("no-cloud-home-cancel")
    });

    assert_eq!(asked.get(), 0);
    assert!(window.component.input.visual.debug_bounds("sheet").is_none());
    window.close();
}
