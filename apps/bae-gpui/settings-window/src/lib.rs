//! The settings window.

mod cloud_home;
mod failed_read_notice;
mod gpui_qr_scanner;
mod gpui_welcome_add_code_scanning;
mod page_heading;
mod pane_column;
mod paused_transfers;
mod row_pop_up;
mod setting_toggle_row;
mod settings_appearance;
mod settings_pane_parts;
mod settings_sidebar;
mod settings_sidebar_view;
mod settings_window;

pub use cloud_home::{CloudHomeKey, GpuiCloudHome, OpenCauses, OpenPage};
pub use failed_read_notice::FailedReadNotice;
pub use gpui_qr_scanner::{GpuiQrScanner, QrScannerState};
pub use gpui_welcome_add_code_scanning::{AcceptCode, GpuiWelcomeAddCodeScanning, ScanCode};
pub use page_heading::{GpuiPageHeading, PageBack};
pub use setting_toggle_row::SettingToggleRow;
pub use settings_sidebar::{GpuiSettingsSidebar, PaneStatus};
pub use settings_window::{GpuiSettingsLayout, GpuiSettingsWindow, ReportFailure};
