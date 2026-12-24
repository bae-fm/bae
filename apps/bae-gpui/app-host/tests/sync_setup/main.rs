#![cfg(all(debug_assertions, target_os = "linux"))]

mod sync_setup;

use bae_gpui_app_host::{
    component_window, layer_window, settings_directory, storage_fixtures, FakeApp,
};
