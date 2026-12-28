#![cfg(all(debug_assertions, target_os = "linux"))]

mod mac_components_tests;
mod track_save_as_tests;

use bae_gpui_app_host::component_window;
use bae_gpui_test_support::test_strings;
