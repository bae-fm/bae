//! What the app reads of the computer it runs on.

use std::{rc::Rc, time::SystemTime};

use bae_gpui_bae_kit_services::ReadDeviceZone;

use crate::{
    file_manager::OpenFolder, file_panels::PickPath, network_names::ReadNetworkNames,
    scanner_camera::ScannerCamera, windows_security::OpenWindowsSecurity,
};

#[derive(Clone)]
pub struct ThisComputer {
    /// The name this computer goes by among the person's devices.
    pub name: String,
    /// The camera that reads codes.
    pub scanner_camera: ScannerCamera,
    /// The names of the computer's network interfaces.
    pub network_names: ReadNetworkNames,
    /// Opens a folder in the desktop's file manager.
    pub open_folder: OpenFolder,
    /// Opens the firewall's page of Windows Security.
    pub open_windows_security: OpenWindowsSecurity,
    /// Asks the person for a file or a folder.
    pub pick_path: PickPath,
    /// The time by the computer's clock.
    pub now: Rc<dyn Fn() -> SystemTime>,
    /// Reads the time zone the computer is in.
    pub time_zone: ReadDeviceZone,
}
