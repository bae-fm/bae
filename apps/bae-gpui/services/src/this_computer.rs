//! What the app reads of the computer it runs on.

use std::{rc::Rc, time::SystemTime};

use crate::{network_names::ReadNetworkNames, scanner_camera::ScannerCamera};

#[derive(Clone)]
pub struct ThisComputer {
    /// The name this computer goes by among the person's devices.
    pub name: String,
    /// The camera that reads codes.
    pub scanner_camera: ScannerCamera,
    /// The names of the computer's network interfaces.
    pub network_names: ReadNetworkNames,
    /// The time by the computer's clock.
    pub now: Rc<dyn Fn() -> SystemTime>,
}
