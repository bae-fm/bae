#![cfg(all(debug_assertions, target_os = "linux"))]

mod menus_sheets_alerts;

use bae_gpui_app_host::{component_window, layer_window, painted_scene, FakeApp};
use bae_gpui_test_support::test_strings;
