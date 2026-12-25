use bae_gpui_bae_kit::bridge_words::DisplayError;
use bae_gpui_bae_kit_views::GpuiErrorDetailsText;

#[test]
fn line_without_detail() {
    let error = DisplayError::new("Offline".into());
    assert!(GpuiErrorDetailsText::from_failure(&error, "Offline").is_none());
}

#[test]
fn line_with_detail() {
    let original = format!("First cause\nCafé\n{}  ", "x".repeat(500));
    let mut error = DisplayError::new("Something failed".into());
    error.detail = Some(original.clone());

    let details = GpuiErrorDetailsText::from_failure(&error, "Something failed").unwrap();
    assert_eq!(details.displayed(), error.detail_excerpt().unwrap());
    assert_eq!(details.original().as_bytes(), original.as_bytes());
}

#[test]
fn titled_leads_with_line() {
    let mut error = DisplayError::new("Missing".into());
    error.detail = Some("OAuthConfig: no id".into());

    let details = GpuiErrorDetailsText::from_failure(&error, "Sign-in settings").unwrap();
    assert_eq!(details.displayed(), "Missing\nOAuthConfig: no id");
    assert_eq!(details.original(), "Missing\nOAuthConfig: no id");
}

#[test]
fn titled_without_detail() {
    let error = DisplayError::new("In use".into());
    let details = GpuiErrorDetailsText::from_failure(&error, "Could not remove").unwrap();
    assert_eq!(details.displayed(), "In use");
    assert_eq!(details.original(), "In use");
}

mod progress;
mod spinner;

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    text_direction::TextDirection,
    theme::{GpuiTheme, ThemeSpace},
};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, GpuiErrorDetails};
use bae_gpui_fake_core::FakeBridgeHost;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, px, size, App, AppContext, Context, Entity, FocusHandle, IntoElement, Modifiers,
    ParentElement, Render, Styled, TestAppContext, Window, WindowAppearance, WindowHandle,
};

use crate::FakeApp;

fn theme() -> GpuiTheme {
    GpuiTheme::resolve(Default::default(), WindowAppearance::Light)
}

async fn mount<V: Render>(
    app: &FakeApp,
    width: f32,
    height: f32,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V> + 'static,
) -> (WindowHandle<V>, HarnessWindow) {
    let opening = app.cx.update(|cx| cx.open_window(Default::default(), build));
    app.cx.run_until_parked();
    let handle = opening.await.unwrap();
    let mut input = HarnessWindow::new(handle.into(), &app.cx);
    input.resize(size(px(width), px(height)));
    input.scale(1.);
    app.settle().unwrap();
    (handle, input)
}

struct CausesFixture {
    original: String,
    copy_focus: FocusHandle,
}

impl Render for CausesFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let details = GpuiErrorDetails::new(
            self.original.clone().into(),
            Some("First cause\nSecond cause…".into()),
            "Copy details".into(),
            self.copy_focus.clone(),
            TextDirection::LeftToRight,
        );
        ViewWorkCounter::root(div().w(px(220.)).child(details.element(theme(), true, cx)), cx)
    }
}

#[gpui::test]
async fn copies_the_original_causes(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let counter = app.cx.update(ViewWorkCounter::install);
    let original = format!("First cause\n  Café\r\n{}  ", "x".repeat(500));
    let causes = original.clone();
    let (_, mut input) = mount(&app, 260., 160., |_, cx| {
        cx.new(move |cx| CausesFixture {
            original: causes,
            copy_focus: cx.focus_handle().tab_stop(true),
        })
    })
    .await;
    let button = input.visual.debug_bounds("alert-copy").unwrap();
    let panel = input.visual.debug_bounds("alert-causes").unwrap();
    assert!(panel.contains(&button.center()));
    counter.take();
    input.visual.simulate_mouse_move(button.center(), None, Modifiers::none());
    app.settle().unwrap();
    WorkBudget::discrete("Reveal Copy details").check(&counter.take()).unwrap();
    input.click("alert-copy");
    app.settle().unwrap();
    WorkBudget::discrete("Copy the causes").check(&counter.take()).unwrap();
    let copied = input.visual.read_from_clipboard().unwrap().text().unwrap();
    assert_eq!(copied.as_bytes(), original.as_bytes());

    input.activate_accessibility();
    app.settle().unwrap();
    counter.take();
    input.click_accessible("Button", "Copy details", "alert-copy");
    app.settle().unwrap();
    WorkBudget::discrete("Copy the accessible causes").check(&counter.take()).unwrap();
    assert_eq!(
        input.visual.read_from_clipboard().unwrap().text().unwrap().as_bytes(),
        original.as_bytes()
    );
    app.settle().unwrap();
    assert!(counter.take().is_empty());
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}

#[gpui::test]
async fn causes_panel_starts_two_points_down(_cx: &mut TestAppContext) {
    let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
    let (_, mut input) = mount(&app, 260., 160., |_, cx| {
        cx.new(|cx| CausesFixture {
            original: "First cause\nSecond cause".into(),
            copy_focus: cx.focus_handle().tab_stop(true),
        })
    })
    .await;
    let panel = input.visual.debug_bounds("alert-causes").unwrap();
    assert_eq!(panel.top(), ThemeSpace::LINE);
    input.visual.update(|window, _| window.remove_window());
    app.finish();
}
