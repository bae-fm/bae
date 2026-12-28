use std::{
    rc::Rc,
    sync::{Arc, RwLock},
};

use bae_gpui_bae_kit::{strings::DesktopTimeZone, BridgeError, BridgeLocalTimeZone};
use gpui::{BackgroundExecutor, Context, Task};
use jiff::Timestamp;

#[derive(Clone, Default)]
pub struct DeviceTimeZone(Arc<RwLock<Option<DesktopTimeZone>>>);

impl DeviceTimeZone {
    pub fn set(&self, zone: Option<DesktopTimeZone>) {
        *self.0.write().expect("the device time zone lock can be written") = zone;
    }

    pub fn snapshot(&self) -> Option<DesktopTimeZone> {
        self.0.read().expect("the device time zone lock can be read").clone()
    }

    /// Take the zone the device is in now, and tell what shows times in it when
    /// that is another zone.
    pub fn change(&mut self, zone: Option<DesktopTimeZone>, cx: &mut Context<Self>) {
        if self.snapshot() != zone {
            self.set(zone);
            cx.notify();
        }
    }
}

impl BridgeLocalTimeZone for DeviceTimeZone {
    fn utc_offset_seconds(&self, unix_millis: i64) -> i32 {
        let Some(zone) = self.snapshot() else { return i32::MAX };
        match Timestamp::from_millisecond(unix_millis) {
            Ok(timestamp) => zone.to_offset(timestamp).seconds(),
            Err(_) => i32::MAX,
        }
    }
}

/// Reads the zone the device is in now, as [`read_device_zone`] does on a real computer.
pub type ReadDeviceZone =
    Rc<dyn Fn(&BackgroundExecutor) -> Task<Result<DesktopTimeZone, BridgeError>>>;

pub fn read_device_zone(
    background: &BackgroundExecutor,
) -> Task<Result<DesktopTimeZone, BridgeError>> {
    background.spawn(async { DesktopTimeZone::try_system().map_err(BridgeError::config) })
}
