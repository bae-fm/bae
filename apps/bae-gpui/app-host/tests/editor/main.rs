#![cfg(all(debug_assertions, target_os = "linux"))]

mod editor;

use bae_gpui_app_host::{component_window, test_strings, FakeApp};
