//! The identify bar at the pane's narrowest width, 489 logical pixels.

use std::rc::Rc;

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    strings::Strings, theme::GpuiWindowTheme, BridgeImportDestination, LibraryHome,
};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_release_editing::{
    GpuiIdentifyBar, GpuiImportDestination, IdentifyBarEnd, ImportAction, ImportCommit,
};
use gpui::{
    div, px, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Pixels, Render,
    Styled, TestAppContext, Window,
};

use crate::{stage::theme, test_strings::english, FakeApp};

/// The bar in a pane of one width, with an import that goes to this computer.
struct Pane {
    width: Pixels,
    stack: Entity<Presentations>,
    destination: FocusHandle,
    strings: Strings,
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let destination = GpuiImportDestination {
            control: GpuiImportDestination::control(
                "identify-bar-destination",
                &self.destination,
                &self.strings,
            ),
            home: LibraryHome::Cloud,
            destination: BridgeImportDestination::ThisDevice,
            stack: self.stack.clone(),
            select: Rc::new(|_, _, _| {}),
        };
        let bar = GpuiIdentifyBar {
            id: "identify-bar".into(),
            identify_enabled: true,
            wait: None,
            automatic: Rc::new(|_, _| {}),
            search: Rc::new(|_, _| {}),
            metadata: Rc::new(|_, _, _| {}),
            stack: self.stack.clone(),
            end: IdentifyBarEnd::Import(ImportCommit {
                untitled_tracks: 2,
                destination: Some(destination),
                action: Some(ImportAction {
                    retry: false,
                    enabled: true,
                    import: Rc::new(|_, _| {}),
                }),
            }),
            theme: theme(),
        }
        .element(&self.strings, window, cx);
        div().w(self.width).child(bar)
    }
}

/// The heights at which *Automatic* and *Import* are centered.
fn centers(input: &mut HarnessWindow) -> (Pixels, Pixels) {
    let automatic = input.visual.debug_bounds("identify-bar-automatic").unwrap().center().y;
    let import = input.visual.debug_bounds("identify-bar-import").unwrap().center().y;
    (automatic, import)
}

/// The right-hand group wraps onto a second line when the pane has no room.
#[gpui::test]
async fn the_trailing_group_wraps(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let opening = app.cx.update(|cx| {
        cx.open_window(Default::default(), |window, cx| {
            let strings = english().into_entity(cx);
            let window_theme = GpuiWindowTheme::fixed(theme(), cx);
            let root = cx.focus_handle();
            let stack =
                cx.new(|cx| Presentations::new(root, window_theme, strings, true, window, cx));
            let destination = cx.focus_handle();
            cx.new(|_| Pane { width: px(1000.), stack, destination, strings: english() })
        })
    });
    app.cx.run_until_parked();
    let window = opening.await.unwrap();
    let mut input = HarnessWindow::new(window.into(), &app.cx);
    input.set_viewport();
    app.cx.run_until_parked();

    let (identify, import) = centers(&mut input);
    assert_eq!(identify, import, "the groups share a line at 1000");

    app.cx
        .update(|cx| {
            window.update(cx, |pane, _, cx| {
                pane.width = px(489.);
                cx.notify();
            })
        })
        .unwrap();
    app.cx.run_until_parked();
    let (identify, import) = centers(&mut input);
    assert!(import > identify, "the end group wraps at 489");

    input.visual.update(|window, _| window.remove_window());
    app.finish();
}
