use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme};
use bae_gpui_bae_kit_services::DeviceTimeZone;
use gpui::Entity;

/// What the Storage Manager's footer and toolbar draw their words and colours from.
#[derive(Clone)]
pub struct StorageBarLook {
    pub strings: Entity<Strings>,
    pub theme: Entity<GpuiWindowTheme>,
    /// The device's zone, in which a retry's time is worded.
    pub time_zone: Entity<DeviceTimeZone>,
    pub report_bug: Rc<dyn Fn(&str)>,
}
