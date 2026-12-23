use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::{DesktopTimeZone, Strings},
    theme::GpuiWindowTheme,
};
use gpui::Entity;

/// What the Storage Manager's footer and toolbar draw their words and colours from.
#[derive(Clone)]
pub struct StorageBarLook {
    pub strings: Entity<Strings>,
    pub theme: Entity<GpuiWindowTheme>,
    /// The zone a retry's time is worded in.
    pub time_zone: DesktopTimeZone,
    pub report_bug: Rc<dyn Fn(&str)>,
}
