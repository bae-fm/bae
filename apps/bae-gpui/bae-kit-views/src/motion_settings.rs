use std::{cell::Cell, rc::Rc};

use gpui::{App, Global, Window};

/// Whether the app's motion is fixed, as it is for a shot.
#[derive(Clone, Default)]
pub struct MotionSettings(Rc<Cell<bool>>);

impl Global for MotionSettings {}

impl MotionSettings {
    /// Whether motion in `window` is fixed: the app's motion is, or the desktop does not show
    /// the window.
    pub fn fixed_in(window: &Window, cx: &App) -> bool {
        !window.is_visible() || cx.try_global::<Self>().is_some_and(Self::is_fixed)
    }

    /// Whether motion in `window` stays still: motion is reduced or fixed.
    pub fn holds_still(window: &Window, cx: &App) -> bool {
        cx.reduce_motion() || Self::fixed_in(window, cx)
    }

    pub fn set_fixed(&self, fixed: bool, cx: &mut App) {
        if self.0.replace(fixed) != fixed {
            cx.refresh_windows();
        }
    }

    pub fn is_fixed(&self) -> bool {
        self.0.get()
    }
}
