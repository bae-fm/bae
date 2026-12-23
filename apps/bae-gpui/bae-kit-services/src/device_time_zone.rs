use std::sync::{Arc, RwLock};

use bae_gpui_bae_kit::{strings::DesktopTimeZone, BridgeError, BridgeLocalTimeZone};
use gpui::{BackgroundExecutor, Task};
use jiff::Timestamp;

#[derive(Clone, Default)]
pub struct PlaybackTimeZone(Arc<RwLock<Option<DesktopTimeZone>>>);

impl PlaybackTimeZone {
    pub fn set(&self, zone: Option<DesktopTimeZone>) {
        *self.0.write().expect("the device time zone lock can be written") = zone;
    }

    pub fn snapshot(&self) -> Option<DesktopTimeZone> {
        self.0.read().expect("the device time zone lock can be read").clone()
    }
}

impl BridgeLocalTimeZone for PlaybackTimeZone {
    fn utc_offset_seconds(&self, unix_millis: i64) -> i32 {
        let Some(zone) = self.snapshot() else { return i32::MAX };
        match Timestamp::from_millisecond(unix_millis) {
            Ok(timestamp) => zone.to_offset(timestamp).seconds(),
            Err(_) => i32::MAX,
        }
    }
}

pub fn read_device_zone(
    background: &BackgroundExecutor,
) -> Task<Result<DesktopTimeZone, BridgeError>> {
    background.spawn(async { DesktopTimeZone::try_system().map_err(BridgeError::config) })
}
