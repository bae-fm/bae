//! What a person does on a shot scene's settled window before its picture.

use std::{path::PathBuf, time::Duration};

use bae_gpui::RootView;
use bae_gpui_app_test_support::{click, painted_elements};
use bae_gpui_bae_kit::theme::GpuiWindowTheme;
use bae_gpui_bae_kit_views::{
    shot_elements::{self, Role},
    view_work_counter::ViewWorkCounter,
};
use bae_gpui_fake_core::{FakeBridgeHost, FakeFilePicker};
use bae_gpui_services::settings_navigation::SettingsPage;
use bae_gpui_settings_window::GpuiSettingsWindow;
use bae_gpui_shots_harness::BaeShotLook;
use bae_gpui_test_support::{HeldCommand, Settling};
use gpui::{
    div, point, px, App, Bounds, Context, Entity, HeadlessAppContext, InputEvent, IntoElement,
    Keystroke, Modifiers, MouseButton, MouseMoveEvent, ParentElement, Pixels, PlatformInput, Point,
    Render, ScrollDelta, ScrollEvent, Styled, Window, WindowHandle,
};

use crate::fake_app::unanswered;

/// A scene's window with, over part of it, the content of a second window, for one picture of
/// both.
struct TwoWindows {
    main: Entity<RootView<FakeBridgeHost>>,
    /// The second window's content and its place, while the picture has one.
    second: Option<(Entity<GpuiSettingsWindow>, Bounds<Pixels>)>,
}

impl Render for TwoWindows {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        #[expect(
            clippy::disallowed_methods,
            reason = "the second window's place is measured from the left in each language"
        )]
        let second = self.second.as_ref().map(|(content, place)| {
            div()
                .absolute()
                .left(place.origin.x)
                .top(place.origin.y)
                .w(place.size.width)
                .h(place.size.height)
                .child(content.clone())
        });
        shot_elements::shot_root(div().size_full().child(self.main.clone()).children(second), cx)
    }
}

/// What a person does on a scene's settled window before its picture.
pub struct SceneHands<'a> {
    cx: &'a mut HeadlessAppContext,
    window: WindowHandle<RootView<FakeBridgeHost>>,
    settling: &'a Settling,
    /// The computer's core, whose answers and steps the scene gives.
    pub host: &'a FakeBridgeHost,
    /// The computer's file picker, whose answer the scene chooses.
    picker: FakeFilePicker,
    /// The held calls whose commands the picture shows running, released after it.
    running: Vec<String>,
    /// The window's content once a second window's was drawn over it.
    two_windows: Option<Entity<TwoWindows>>,
}

impl<'a> SceneHands<'a> {
    /// The hands on `window`, the app's settled window over `host`.
    pub(crate) fn new(
        cx: &'a mut HeadlessAppContext,
        window: WindowHandle<RootView<FakeBridgeHost>>,
        settling: &'a Settling,
        host: &'a FakeBridgeHost,
        picker: FakeFilePicker,
    ) -> Self {
        Self { cx, window, settling, host, picker, running: Vec::new(), two_windows: None }
    }

    /// The held calls whose commands the picture shows running.
    pub(crate) fn into_running(self) -> Vec<String> {
        self.running
    }

    /// Has the computer's file picker answer with `path` when the app next asks it.
    pub fn choose_file(&self, path: impl Into<PathBuf>) {
        self.picker.choose(path.into());
    }

    /// Clicks the first control or line that says `label`, and waits for the app to settle.
    pub fn press(&mut self, label: &str) -> gpui::Result<()> {
        self.press_nth(label, 0)
    }

    /// Clicks the `nth` control that says `label`, counting from the top of the paint order,
    /// and waits for the app to settle.
    pub fn press_nth(&mut self, label: &str, nth: usize) -> gpui::Result<()> {
        self.click(label, nth)?;
        self.settle()
    }

    /// Clicks the control or line painted last that says `label`, which is the topmost one, as
    /// over a sheet, and waits for the app to settle.
    pub fn press_last(&mut self, label: &str) -> gpui::Result<()> {
        let said = self.cx.update_window(self.window.into(), |_, window, cx| {
            painted_elements(window, cx).iter().filter(|(_, said, _)| said == label).count()
        })?;
        // None that says it fails as a press of the first does.
        self.press_nth(label, said.saturating_sub(1))
    }

    /// Clicks the `nth` button that says `label`, counting from the top of the paint order,
    /// among the controls that say it, and waits for the app to settle.
    pub fn press_button(&mut self, label: &str, nth: usize) -> gpui::Result<()> {
        self.cx.update_window(self.window.into(), |_, window, cx| {
            let painted = painted_elements(window, cx);
            let mut buttons =
                painted.iter().filter(|(role, said, _)| *role == Role::Button && said == label);
            let (_, _, bounds) = buttons.nth(nth).ok_or_else(|| {
                std::io::Error::other(format!("No button {nth} says {label}: {painted:?}"))
            })?;
            click_at(bounds.center(), MouseButton::Left, Modifiers::none(), window, cx);
            Ok::<_, std::io::Error>(())
        })??;
        self.settle()
    }

    /// Clicks the first control or line that says `label` with the platform's key that adds a
    /// row to the selection, and waits for the app to settle.
    pub fn press_adding(&mut self, label: &str) -> gpui::Result<()> {
        self.cx.update_window(self.window.into(), |_, window, cx| {
            let position = center_of(label, 0, window, cx)?;
            let adding = Modifiers::secondary_key(cx);
            click_at(position, MouseButton::Left, adding, window, cx);
            Ok::<_, std::io::Error>(())
        })??;
        self.settle()
    }

    /// Clicks `label` for a command whose `call` the fixture holds, and waits for the app to
    /// settle around it.
    pub fn press_holding(&mut self, label: &str, call: &str) -> gpui::Result<()> {
        self.click(label, 0)?;
        self.settle_holding(call)
    }

    /// Clicks `label` for a write whose `call` core keeps running, which the picture shows, and
    /// waits for the app to settle around it.
    pub fn press_keeping_running(&mut self, label: &str, call: &str) -> gpui::Result<()> {
        self.host.line.hold(call);
        self.running.push(call.to_owned());
        self.press(label)
    }

    /// Waits for the app to settle around the running command whose `call` the fixture holds.
    pub fn settle_holding(&mut self, call: &str) -> gpui::Result<()> {
        self.running.push(call.to_owned());
        let held = HeldCommand { call, work: RootView::<FakeBridgeHost>::SESSION_CHANGE_WORK };
        self.settle_with(Some(&held))
    }

    /// Clicks `position` of the window, for a control that says nothing, and waits for the app
    /// to settle.
    pub fn press_at(&mut self, position: Point<Pixels>) -> gpui::Result<()> {
        self.cx.update_window(self.window.into(), |_, window, cx| {
            click_at(position, MouseButton::Left, Modifiers::none(), window, cx);
        })?;
        self.settle()
    }

    /// Clicks the secondary button at `position`, as a person does to open the menu of what is
    /// there, and waits for the app to settle. The menu opens at the pointer.
    pub fn press_secondary_at(&mut self, position: Point<Pixels>) -> gpui::Result<()> {
        self.cx.update_window(self.window.into(), |_, window, cx| {
            window.dispatch_event(moved_to(position).to_platform_input(), cx);
            click(position, MouseButton::Right, Modifiers::none(), 1, window, cx);
        })?;
        self.settle()
    }

    /// Rests the pointer on the first control or line that says `label`, which the picture
    /// draws as hovered, and waits for the app to settle.
    pub fn hover(&mut self, label: &str) -> gpui::Result<()> {
        self.cx.update_window(self.window.into(), |_, window, cx| {
            let position = center_of(label, 0, window, cx)?;
            window.dispatch_event(moved_to(position).to_platform_input(), cx);
            Ok::<_, std::io::Error>(())
        })??;
        self.settle()
    }

    /// Turns the wheel over the first control or line that says `label` until what is under
    /// it has scrolled `down` further, and waits for the app to settle.
    pub fn scroll(&mut self, label: &str, down: Pixels) -> gpui::Result<()> {
        let position = self
            .cx
            .update_window(self.window.into(), |_, window, cx| center_of(label, 0, window, cx))??;
        // A list scrolls no further in one turn than the rows it has laid out.
        let notch = px(100.);
        let mut left = down;
        while left > px(0.) {
            let turn = left.min(notch);
            let delta = ScrollDelta::Pixels(point(px(0.), -turn));
            let wheel = ScrollEvent { position, delta, ..Default::default() };
            self.cx.update_window(self.window.into(), |_, window, cx| {
                window.dispatch_event(PlatformInput::Scroll(wheel), cx);
                pointer_leaves(window, cx);
            })?;
            self.settle()?;
            left -= turn;
        }
        Ok(())
    }

    /// Lets `time` pass on the app's clock, as while a person waits, and waits for the app
    /// to settle.
    pub fn pass(&mut self, time: Duration) -> gpui::Result<()> {
        self.cx.background_executor().advance_clock(time);
        self.settle()
    }

    /// Types `text` into the focused field, as the keyboard does.
    pub fn type_text(&mut self, text: &str) -> gpui::Result<()> {
        self.keys(text)?;
        self.settle()
    }

    /// Types `text` into the focused field and lets `pause` pass, leaving what the app then
    /// asked of the fake core for the scene to answer before it settles.
    pub fn type_and_pause(&mut self, text: &str, pause: Duration) -> gpui::Result<()> {
        self.keys(text)?;
        self.cx.background_executor().advance_clock(pause);
        self.cx.run_until_parked();
        Ok(())
    }

    fn keys(&mut self, text: &str) -> gpui::Result<()> {
        for typed in text.chars() {
            self.cx.update_window(self.window.into(), |_, window, cx| {
                let os = cx.platform_info().os;
                let keystroke = Keystroke::parse_with_os(&typed.to_string(), os)
                    .map_err(|error| std::io::Error::other(error.to_string()))?;
                window.dispatch_keystroke(keystroke, cx);
                Ok::<_, std::io::Error>(())
            })??;
        }
        Ok(())
    }

    pub fn settle(&mut self) -> gpui::Result<()> {
        self.settle_with(None)
    }

    /// Asks the window for the library `id`, as choosing it does, and waits for the app to
    /// settle.
    pub fn switch_library(&mut self, id: &str) -> gpui::Result<()> {
        self.window
            .update(self.cx, |root, _, cx| root.switch_library(id.into(), cx))?
            .map_err(std::io::Error::other)?;
        self.settle()
    }

    /// Makes the window the one the person works in, which its title bar shows, and waits
    /// for the app to settle.
    pub fn activate_window(&mut self) -> gpui::Result<()> {
        self.cx.update_window(self.window.into(), |_, window, _| window.activate_window())?;
        self.settle()
    }

    /// Draws Settings on `page` over the window at `place`, as a Settings window over this
    /// one shows in a picture of both, and waits for the app to settle. The computer opens no
    /// second window.
    pub fn show_settings_over(
        &mut self,
        page: SettingsPage,
        place: Bounds<Pixels>,
    ) -> gpui::Result<()> {
        let two_windows = self.two_windows()?;
        let theme = self.cx.update(|cx| GpuiWindowTheme::fixed(BaeShotLook::theme(), cx));
        self.cx.update_window(self.window.into(), |_, window, cx| {
            let main = two_windows.read(cx).main.clone();
            let settings = main.update(cx, |main, cx| {
                main.select_settings_page(page, cx);
                main.settings_window(theme, window, cx).expect("a library is open")
            });
            two_windows.update(cx, |windows, cx| {
                windows.second = Some((settings, place));
                cx.notify();
            });
        })?;
        self.draw_and_settle()
    }

    /// Takes away what [`Self::show_settings_over`] drew, as closing that window does.
    pub fn close_settings_over(&mut self) -> gpui::Result<()> {
        let two_windows = self.two_windows()?;
        self.cx.update(|cx| {
            two_windows.update(cx, |windows, cx| {
                windows.second = None;
                cx.notify();
            })
        });
        self.draw_and_settle()
    }

    /// The window's content as [`TwoWindows`], which the first call makes it.
    fn two_windows(&mut self) -> gpui::Result<Entity<TwoWindows>> {
        if let Some(two_windows) = &self.two_windows {
            return Ok(two_windows.clone());
        }
        let main = self.window.entity(&*self.cx)?;
        let two_windows = self.cx.update_window(self.window.into(), |_, window, cx| {
            window.replace_root(cx, |_, _| TwoWindows { main, second: None })
        })?;
        self.two_windows = Some(two_windows.clone());
        Ok(two_windows)
    }

    /// Draws a frame, which asks for the pictures the window now shows, and waits for the app
    /// to settle.
    fn draw_and_settle(&mut self) -> gpui::Result<()> {
        self.cx.update_window(self.window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })?;
        self.settle()
    }

    pub(crate) fn show_startup_details(&mut self) -> gpui::Result<()> {
        let window = self.window;
        self.cx.update(|cx| window.update(cx, RootView::show_startup_details))??;
        self.settle()
    }

    fn settle_with(&mut self, held: Option<&HeldCommand<'_>>) -> gpui::Result<()> {
        let window = self.window;
        let two_windows = self.two_windows.clone();
        let unanswered = move |cx: &App| match &two_windows {
            None => unanswered(window, cx),
            // The window's content is no longer the app's view alone.
            Some(two_windows) => {
                let main = two_windows.read(cx).main.read(cx);
                main.unanswered_reads() + main.unanswered_images()
            }
        };
        self.settling.wait_for_shot(self.cx, held, unanswered).map_err(std::io::Error::other)?;
        Ok(())
    }

    fn click(&mut self, label: &str, nth: usize) -> gpui::Result<()> {
        self.cx.update_window(self.window.into(), |_, window, cx| {
            let position = center_of(label, nth, window, cx)?;
            click_at(position, MouseButton::Left, Modifiers::none(), window, cx);
            Ok::<_, std::io::Error>(())
        })??;
        Ok(())
    }
}

fn moved_to(position: Point<Pixels>) -> MouseMoveEvent {
    MouseMoveEvent { position, ..Default::default() }
}

/// The middle of the `nth` control or line that says `label`, counting from the top of the
/// paint order.
fn center_of(
    label: &str,
    nth: usize,
    window: &mut Window,
    cx: &mut App,
) -> std::io::Result<Point<Pixels>> {
    let painted = painted_elements(window, cx);
    let found = painted.iter().filter(|(_, said, _)| said == label).nth(nth);
    let said = || painted.iter().map(|(_, said, _)| said).collect::<Vec<_>>();
    let (_, _, bounds) = found
        .ok_or_else(|| std::io::Error::other(format!("Nothing says {label}: {:?}", said())))?;
    Ok(bounds.center())
}

/// Moves the pointer to `position` and presses `button` there with `modifiers` held.
fn click_at(
    position: Point<Pixels>,
    button: MouseButton,
    modifiers: Modifiers,
    window: &mut Window,
    cx: &mut App,
) {
    window.dispatch_event(moved_to(position).to_platform_input(), cx);
    click(position, button, modifiers, 1, window, cx);
    pointer_leaves(window, cx);
}

/// Moves the pointer out of the window, so that nothing under it draws as hovered.
fn pointer_leaves(window: &mut Window, cx: &mut App) {
    window.simulate_mouse_move(point(px(-1.), px(-1.)), cx);
}
