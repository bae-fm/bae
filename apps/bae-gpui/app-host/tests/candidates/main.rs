#![cfg(all(debug_assertions, target_os = "linux"))]

mod candidates;

use bae_gpui_app_host::{component_window, layer_window, test_strings};
