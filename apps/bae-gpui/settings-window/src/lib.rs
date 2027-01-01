//! The settings window.

mod admin_changes_section;
mod cloud_home;
mod cloud_home_setup;
mod computer_away_notice;
mod device_change;
mod discogs_key;
mod gpui_folder_picker;
mod gpui_invite;
mod gpui_invite_fields;
mod gpui_invite_parts;
mod gpui_kept_here;
mod gpui_kept_on;
mod gpui_library_avatar_menu_no_cloud_home;
mod gpui_qr_scanner;
mod gpui_s3_form;
mod gpui_settings_invite;
mod gpui_settings_invite_code;
mod gpui_settings_invite_request;
mod gpui_settings_sync;
mod gpui_settings_sync_s3_replace_key;
mod gpui_settings_sync_setup;
mod gpui_sync_status;
mod gpui_welcome_add_code_scanning;
mod library_rename;
mod linked_paragraph;
mod membership_read_failure;
mod name_pieces;
mod name_sheet;
mod page_change;
mod page_heading;
mod pane_column;
mod paused_transfers;
mod picture_row;
mod rating_systems_section;
mod row_pop_up;
mod save_preset_editor;
mod setting_toggle_row;
mod setting_write;
mod settings_about;
mod settings_add_device;
mod settings_appearance;
mod settings_automation;
mod settings_devices;
mod settings_import;
mod settings_library;
mod settings_no_library;
mod settings_pane_parts;
mod settings_people;
mod settings_person;
mod settings_playback;
mod settings_save_as;
mod settings_sidebar;
mod settings_sidebar_view;
mod settings_storage;
mod settings_subsonic;
mod settings_transfers;
mod settings_window;
mod settings_your_name;
mod start_failed_notice;
mod sync_fix_button;
mod sync_sign_in;
mod undone_setup_line;

pub use admin_changes_section::AdminChangesSection;
pub use cloud_home::{CloudHomeKey, GpuiCloudHome, OpenCauses};
pub use cloud_home_setup::{cloud_home_setup, restore_code_printer};
pub use gpui_folder_picker::GpuiFolderPicker;
pub use gpui_invite_fields::{GpuiInviteFields, InviteAccessFields, InviteChoice};
pub use gpui_invite_parts::GpuiInviteParts;
pub use gpui_kept_here::{GpuiKeptHere, KeptHereCalls};
pub use gpui_kept_on::GpuiKeptOn;
pub use gpui_library_avatar_menu_no_cloud_home::{
    GpuiLibraryAvatarMenuNoCloudHome, NoCloudHomeReason,
};
pub use gpui_qr_scanner::{GpuiQrScanner, QrScannerState};
pub use gpui_s3_form::{GpuiS3Form, SetUpS3};
pub use gpui_settings_invite::GpuiSettingsInvite;
pub use gpui_settings_invite_code::GpuiSettingsInviteCode;
pub use gpui_settings_sync_setup::{GpuiSettingsSyncSetup, PrintRestoreCode, SyncSetupParts};
pub use gpui_sync_status::GpuiSyncStatus;
pub use gpui_welcome_add_code_scanning::{AcceptCode, GpuiWelcomeAddCodeScanning, ScanCode};
pub use library_rename::LibraryRename;
pub use page_heading::{GpuiPageHeading, PageBack};
pub use picture_row::{ChoosePicture, PictureAnswer};
pub use save_preset_editor::SavePresetEditors;
pub use setting_toggle_row::SettingToggleRow;
pub use settings_about::BuildStamp;
pub use settings_add_device::GpuiSettingsAddDevice;
pub use settings_devices::GpuiSettingsDevices;
pub use settings_import::{GpuiSettingsImport, ImportPaneCalls};
pub use settings_library::{
    FolderOpener, GpuiSettingsLibrary, LibraryPaneCaller, LibraryPaneStores, LibrarySettingsStores,
    MakePeoplePage, MakeSyncPage, SetUpCloudHome,
};
pub use settings_no_library::GpuiSettingsNoLibrary;
pub use settings_pane_parts::SettingsPaneParts;
pub use settings_people::{GpuiSettingsPeople, LibraryBack, PeoplePageStores};
pub use settings_sidebar::{GpuiSettingsSidebar, PaneStatus};
pub use settings_window::{
    GpuiSettingsLayout, GpuiSettingsWindow, ReportFailure, ServerPaneStores, SyncPageApp,
};
pub use sync_fix_button::SyncFixActions;
