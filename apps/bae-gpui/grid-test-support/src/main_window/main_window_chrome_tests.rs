//! The main window's size limits, which it takes from what it shows: the library's, or a
//! setup screen's fixed size.

use std::sync::Arc;

use bae_gpui::{MainWindow, MainWindowLimits, WelcomeWindow};
use bae_gpui_app_host::FakeApp;
use bae_gpui_fake_core::{FakeBridgeHost, FakeLibrary};
use gpui::{px, size, AnyWindowHandle, Bounds, Empty, Pixels, Size, TestAppContext};

const WINDOW_SIZE: Size<Pixels> = size(px(1100.), px(700.));

type Limits = Option<(Size<Pixels>, Option<Size<Pixels>>)>;

/// The limits of `window` and where it stands.
fn read(cx: &mut TestAppContext, window: AnyWindowHandle) -> (Limits, Bounds<Pixels>) {
    window.update(cx, |_, window, _| (window.size_limits(), window.bounds())).unwrap()
}

/// Gives a window of `size` the `limits`, and reads the window before and after.
fn applied(
    cx: &mut TestAppContext,
    size: Size<Pixels>,
    limits: MainWindowLimits,
) -> (Bounds<Pixels>, (Limits, Bounds<Pixels>)) {
    let window: AnyWindowHandle = cx.open_window(size, |_, _| Empty).into();
    let (_, before) = read(cx, window);
    window.update(cx, |_, window, cx| limits.apply(window, cx)).unwrap();
    (before, read(cx, window))
}

#[gpui::test]
fn library_limits(cx: &mut TestAppContext) {
    let (_, (limits, bounds)) = applied(cx, WINDOW_SIZE, MainWindowLimits::Library);
    assert_eq!(limits, Some((MainWindow::MIN_SIZE, None)));
    assert_eq!(bounds.size, WINDOW_SIZE);
}

#[gpui::test]
fn library_grows_to_its_minimum(cx: &mut TestAppContext) {
    let (_, (_, bounds)) = applied(cx, WelcomeWindow::SIZE, MainWindowLimits::Library);
    assert_eq!(bounds.size, MainWindow::MIN_SIZE);
}

#[gpui::test]
fn setup_screen_fixes_the_size(cx: &mut TestAppContext) {
    let fixed = WelcomeWindow::SIZE;
    let (before, (limits, bounds)) = applied(cx, WINDOW_SIZE, MainWindowLimits::Fixed(fixed));
    assert_eq!(limits, Some((fixed, Some(fixed))));
    assert_eq!(bounds.size, fixed);
    assert_eq!(bounds.origin, before.origin);
}

/// The welcome screen fixes the window, and the library that opens from it takes the size a
/// library opens at on the test's display of 1920 by 1080.
#[gpui::test]
async fn a_library_opens_at_its_size_after_a_setup_screen(_cx: &mut TestAppContext) {
    let host = FakeBridgeHost::empty_device();
    host.queue_creation(Ok(Arc::new(FakeLibrary::new("new-library"))));
    let mut app = FakeApp::open(host).await;
    app.settle().unwrap();
    let window: AnyWindowHandle = app.root.into();
    let fixed = WelcomeWindow::SIZE;
    assert_eq!(read(&mut app.cx, window).0, Some((fixed, Some(fixed))));
    app.window.click("welcome-create");
    app.settle().unwrap();
    app.window.type_text("Nora");
    app.settle().unwrap();
    app.window.click("welcome-create-confirm");
    app.settle().unwrap();
    let (limits, bounds) = read(&mut app.cx, window);
    assert_eq!(limits, Some((MainWindow::MIN_SIZE, None)));
    assert_eq!(bounds.size, MainWindow::DEFAULT_SIZE);
    app.finish();
}
