mod layout;

use std::{cell::Cell, rc::Rc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::theme::{GpuiTheme, GpuiThemeColor};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, GpuiDivider, Pasteboard,
};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, AppContext, ClipboardItem, Context, FocusHandle, IntoElement, Modifiers,
    ParentElement, Render, Role, Styled, TestAppContext, Window, WindowAppearance,
};

use crate::FakeApp;

const COPY_TEXT: &str = "  First line\nCafé ♫  ";

struct CopyControl {
    focus: FocusHandle,
    activations: Rc<Cell<usize>>,
}

impl Render for CopyControl {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
        ViewWorkCounter::render(window, cx);
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        let control = Control::new("copy", "Copy", &self.focus);
        let button = control.element(div().px_2().child("Copy"), Role::Button, theme);
        let activations = self.activations.clone();
        let button = control.action(button, false, move |_, cx| {
            Pasteboard::copy(COPY_TEXT, cx);
            activations.set(activations.get() + 1);
        });
        ViewWorkCounter::root(div().p_4().child(button), cx)
    }
}

#[gpui::test]
async fn copy_control_writes_plain_text_on_click(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let activations = Rc::new(Cell::new(0));
    let (counter, opening) = app.cx.update(|cx| {
        let counter = ViewWorkCounter::install(cx);
        let activations = activations.clone();
        let opening = cx.open_window(Default::default(), move |_, cx| {
            cx.new(|cx| CopyControl { focus: cx.focus_handle(), activations })
        });
        (counter, opening)
    });
    app.cx.run_until_parked();
    let mut window = HarnessWindow::new(opening.await.unwrap().into(), &app.cx);
    window.set_viewport();
    app.settle().unwrap();

    let previous = "Clipboard before the click";
    window.visual.write_to_clipboard(ClipboardItem::new_string(previous.to_owned()));
    let center = window.visual.debug_bounds("copy").unwrap().center();
    counter.take();
    window.visual.simulate_mouse_move(center, None, Modifiers::none());
    app.settle().unwrap();
    WorkBudget::discrete("Hover over Copy").check(&counter.take()).unwrap();
    assert_eq!(activations.get(), 0);
    let unchanged = window.visual.read_from_clipboard().unwrap();
    assert!(unchanged.text().as_deref() == Some(previous), "Hover changed the clipboard");

    window.click("copy");
    app.settle().unwrap();
    WorkBudget::discrete("Click Copy").check(&counter.take()).unwrap();
    assert_eq!(activations.get(), 1);
    let copied = window.visual.read_from_clipboard().unwrap();
    assert_eq!(copied.entries().len(), 1);
    assert!(copied.metadata().is_none());
    assert!(copied.text().as_deref() == Some(COPY_TEXT), "Copy changed the supplied text");

    window.visual.update(|window, _| window.remove_window());
    app.finish();
}

struct DividerPair;

impl Render for DividerPair {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        #[cfg(debug_assertions)]
        ViewWorkCounter::render(window, cx);
        let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
        div()
            .p(px(2.))
            .flex()
            .gap(px(4.))
            .child(div().w(px(40.)).child(GpuiDivider::horizontal().element(theme, window)))
            .child(div().h(px(40.)).child(GpuiDivider::vertical().element(theme, window)))
    }
}

#[gpui::test]
async fn dividers_snap_themed_thickness_at_fractional_scale(cx: &mut TestAppContext) {
    let opening = cx.update(|cx| {
        cx.set_reduce_motion(true);
        cx.open_window(Default::default(), |_, cx| cx.new(|_| DividerPair))
    });
    cx.run_until_parked();
    let mut window = HarnessWindow::new(opening.await.unwrap().into(), cx);
    window.scale(1.75);
    cx.run_until_parked();

    let theme = GpuiTheme::resolve(Default::default(), WindowAppearance::Light);
    let color: gpui::Background = theme.color(GpuiThemeColor::HAIRLINE).into();
    window.visual.update(|window, _| {
        let lines = window
            .painted_quads()
            .into_iter()
            .filter(|quad| quad.background == color)
            .map(|quad| (quad.bounds.size.width.as_f32(), quad.bounds.size.height.as_f32()))
            .collect::<Vec<_>>();
        assert_eq!(lines, [(70., 2.), (2., 70.)]);
        window.remove_window();
    });
}
