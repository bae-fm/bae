//! What a scene does to a window before its picture, as a person would.

use bae_gpui_bae_kit_views::shot_elements::Role;
use gpui::{
    point, px, App, Keystroke, Modifiers, MouseButton, MouseDownEvent, MouseUpEvent, Pixels,
    PlatformInput, Point, ScrollDelta, ScrollEvent, Window,
};

use crate::painted_elements;

/// One thing a person does to a window.
#[derive(Clone, Copy)]
pub enum WindowStep {
    /// Clicks the first control whose painted label starts with this, so that a
    /// status after a pane's name does not change the step.
    Click(&'static str),
    /// Clicks the control whose painted label is this, then moves the pointer out
    /// of the window, so that no control draws as hovered.
    ClickAndLeave(&'static str),
    /// Moves the pointer out of the window, so that no control draws as hovered.
    Leave,
    /// Clicks the control whose painted label starts with this that comes after as many others
    /// in the order of the paint.
    ClickNth(&'static str, usize),
    /// Clicks the first painted text that says this.
    Press(&'static str),
    /// Clicks the first painted text that says this, with Ctrl held.
    CtrlPress(&'static str),
    /// Double-clicks the first painted text that says this.
    DoublePress(&'static str),
    /// Presses the menu button on the first painted text that says this.
    MenuPress(&'static str),
    /// Presses the menu button this far right of and below the window's corner, where the
    /// menu then opens.
    MenuPressAt(f32, f32),
    /// Turns the wheel over the first painted text that says this, as far down as its list goes.
    ScrollToEnd(&'static str),
    /// Presses a shortcut.
    Key(&'static str),
    /// Types into the field that has the keys.
    Type(&'static str),
}

impl WindowStep {
    /// Do the step to `window`.
    pub fn perform(self, window: &mut Window, cx: &mut App) {
        match self {
            Self::Click(label) => click_control(label, 0, window, cx),
            Self::ClickNth(label, nth) => click_control(label, nth, window, cx),
            Self::ClickAndLeave(label) => {
                let (_, _, bounds) = painted_elements(window, cx)
                    .into_iter()
                    .find(|(role, painted, _)| *role != Role::Text && painted == label)
                    .unwrap_or_else(|| panic!("The window paints no control {label}"));
                click(bounds.center(), MouseButton::Left, Modifiers::none(), 1, window, cx);
                leave(window, cx);
            }
            Self::Leave => leave(window, cx),
            Self::Press(text) => {
                let at = text_at(text, window, cx);
                click(at, MouseButton::Left, Modifiers::none(), 1, window, cx);
            }
            Self::CtrlPress(text) => {
                let at = text_at(text, window, cx);
                click(at, MouseButton::Left, Modifiers::control(), 1, window, cx);
            }
            Self::DoublePress(text) => {
                let at = text_at(text, window, cx);
                click(at, MouseButton::Left, Modifiers::none(), 1, window, cx);
                click(at, MouseButton::Left, Modifiers::none(), 2, window, cx);
            }
            Self::MenuPress(text) => {
                let at = text_at(text, window, cx);
                click(at, MouseButton::Right, Modifiers::none(), 1, window, cx);
            }
            Self::MenuPressAt(x, y) => {
                let at = point(px(x), px(y));
                click(at, MouseButton::Right, Modifiers::none(), 1, window, cx);
            }
            Self::ScrollToEnd(text) => {
                let position = text_at(text, window, cx);
                let wheel = ScrollEvent {
                    position,
                    delta: ScrollDelta::Pixels(point(px(0.), px(-100_000.))),
                    ..Default::default()
                };
                window.dispatch_event(PlatformInput::Scroll(wheel), cx);
            }
            Self::Key(shortcut) => {
                let keystroke = Keystroke::parse(shortcut).expect("a step names a shortcut");
                window.dispatch_keystroke(keystroke, cx);
            }
            Self::Type(text) => {
                for character in text.chars() {
                    // What the platform sends for a key that types `character`.
                    let keystroke = Keystroke {
                        modifiers: Modifiers {
                            shift: character.is_uppercase(),
                            ..Default::default()
                        },
                        key: match character {
                            ' ' => "space".into(),
                            _ => character.to_lowercase().to_string(),
                        },
                        key_char: Some(character.to_string()),
                    };
                    window.dispatch_keystroke(keystroke, cx);
                }
            }
        }
    }
}

/// Clicks the control whose painted label starts with `label` and comes after `nth` others in
/// the order of the paint.
fn click_control(label: &str, nth: usize, window: &mut Window, cx: &mut App) {
    let (_, _, bounds) = painted_elements(window, cx)
        .into_iter()
        .filter(|(role, painted, _)| *role != Role::Text && painted.starts_with(label))
        .nth(nth)
        .unwrap_or_else(|| panic!("The window paints no control {label}"));
    click(bounds.center(), MouseButton::Left, Modifiers::none(), 1, window, cx);
}

/// Moves the pointer out of `window`.
fn leave(window: &mut Window, cx: &mut App) {
    window.simulate_mouse_move(point(px(-1.), px(-1.)), cx);
}

/// The middle of the first painted text that says `text`.
fn text_at(text: &str, window: &mut Window, cx: &mut App) -> Point<Pixels> {
    let (_, _, bounds) = painted_elements(window, cx)
        .into_iter()
        .find(|(role, painted, _)| *role == Role::Text && painted == text)
        .unwrap_or_else(|| panic!("The window paints no text {text:?}"));
    bounds.center()
}

/// Presses and releases `button` at `position`, as the `count`th press of its run.
pub fn click(
    position: Point<Pixels>,
    button: MouseButton,
    modifiers: Modifiers,
    count: usize,
    window: &mut Window,
    cx: &mut App,
) {
    let down =
        MouseDownEvent { position, button, modifiers, click_count: count, first_mouse: false };
    window.dispatch_event(PlatformInput::MouseDown(down), cx);
    let up = MouseUpEvent { position, button, modifiers, click_count: count };
    window.dispatch_event(PlatformInput::MouseUp(up), cx);
}
