#![cfg(all(debug_assertions, target_os = "linux"))]

mod menus_sheets_alerts;

use bae_gpui_app_host::{layer_window, test_strings, FakeApp};
