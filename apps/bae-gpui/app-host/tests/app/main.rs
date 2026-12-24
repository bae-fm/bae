#![cfg(all(debug_assertions, target_os = "linux"))]

mod app_delegate_tests;
mod artwork_scan_tests;
mod interaction_harness_tests;
mod library_session_tests;
mod real_library_tests;
mod window_frame;

use bae_gpui_app_host::{settings_directory, FakeApp};
