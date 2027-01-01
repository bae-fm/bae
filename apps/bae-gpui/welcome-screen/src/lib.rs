//! The welcome screen and its steps and sheets.
mod ended_step;
mod failure_notice;
mod gpui_welcome;
mod gpui_welcome_actions;
mod gpui_welcome_add_code;
mod gpui_welcome_add_code_adding;
mod gpui_welcome_add_code_entering;
mod gpui_welcome_add_code_s3_key;
mod gpui_welcome_add_this_device;
mod gpui_welcome_add_this_device_ended;
mod gpui_welcome_bootstrap_status;
mod gpui_welcome_create;
mod gpui_welcome_home;
mod gpui_welcome_join;
mod gpui_welcome_join_ended;
mod gpui_welcome_library_details;
mod gpui_welcome_library_list;
mod gpui_welcome_name_step;
mod gpui_welcome_reset;
mod gpui_welcome_window;
mod library_removal_alerts;
mod unreached_notice;
mod welcome_choice;

pub use gpui_welcome::{
    welcome_element, AddLibrary, GpuiWelcome, GpuiWelcomeContext, LibraryRestore, WelcomeEvent,
};
pub use gpui_welcome_actions::GpuiWelcomeActions;
pub use gpui_welcome_bootstrap_status::reset_progress;
pub use gpui_welcome_home::{GpuiWelcomeHome, UnfinishedRemovalShown};
pub use gpui_welcome_library_list::{GpuiWelcomeLibraryList, RowRemoval};
pub use gpui_welcome_reset::{
    GpuiWelcomeReset, ResetCause, ResetChoice, ResetChoose, ResetPrompt, ResetReason,
};
pub use gpui_welcome_window::GpuiWelcomeWindow;
pub use welcome_choice::{WelcomeChoice, WelcomeChoose};
