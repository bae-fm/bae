use std::rc::Rc;

use bae_gpui_bae_kit::{diagnostics::AppBug, strings::Strings, theme::GpuiWindowTheme};
use gpui::Entity;

/// What the Storage Manager's footer and toolbar draw their words and colours from.
#[derive(Clone)]
pub struct StorageBarLook {
    pub strings: Entity<Strings>,
    pub theme: Entity<GpuiWindowTheme>,
    pub report_bug: Rc<dyn Fn(AppBug)>,
}
