//! What the app reads of the computer it runs on.

use std::{rc::Rc, time::SystemTime};

use crate::scanner_camera::ScannerCamera;

#[derive(Clone)]
pub struct ThisComputer {
    /// The name this computer goes by among the person's devices.
    pub name: String,
    /// The camera that reads codes.
    pub scanner_camera: ScannerCamera,
    /// The time by the computer's clock.
    pub now: Rc<dyn Fn() -> SystemTime>,
}
