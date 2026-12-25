use std::{cell::Cell, rc::Rc};

use gpui::{App, Global, Window};

#[derive(Clone, Default)]
pub struct MotionSettings(Rc<Scope>);

#[derive(Default)]
struct Scope {
    parent: Option<MotionSettings>,
    fixed: Cell<Option<bool>>,
}

impl Global for MotionSettings {}

impl MotionSettings {
    pub fn for_window(window: &Window, cx: &App) -> Self {
        let settings = cx.try_global::<Self>().cloned().unwrap_or_default();
        if window.is_visible() {
            settings
        } else {
            settings.child(Some(true))
        }
    }

    /// Whether motion in `window` stays still: motion is reduced or the clock is fixed.
    pub fn holds_still(window: &Window, cx: &App) -> bool {
        cx.reduce_motion() || Self::for_window(window, cx).is_fixed()
    }

    /// A sheet or child window can use its parent's setting or choose its own.
    pub fn child(&self, fixed: Option<bool>) -> Self {
        Self(Rc::new(Scope { parent: Some(self.clone()), fixed: Cell::new(fixed) }))
    }

    pub fn set_fixed(&self, fixed: bool, cx: &mut App) {
        if self.0.fixed.replace(Some(fixed)) != Some(fixed) {
            cx.refresh_windows();
        }
    }

    pub fn is_fixed(&self) -> bool {
        self.0.fixed.get().unwrap_or_else(|| self.0.parent.as_ref().is_some_and(Self::is_fixed))
    }
}
