#![cfg(all(debug_assertions, target_os = "linux"))]

mod add_library_tests;
mod app_delegate_tests;
mod app_menu_tests;
mod app_shell;
mod app_start_tests;
mod artwork_scan_tests;
mod close_library_tests;
mod copy_reset_tests;
#[cfg(all(feature = "dev-reset", unix))]
mod dev_reset_tests;
mod interaction_harness_tests;
mod library_session_tests;
mod opened_folder_tests;
mod quit_tests;
mod setup_menu_bar_tests;
mod window_frame;

use bae_gpui_app_host::FakeApp;
use bae_gpui_test_support::test_strings;
