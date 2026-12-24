#![cfg(all(debug_assertions, target_os = "linux"))]

mod activity;

use bae_gpui_app_host::{followed_stores, layer_window, FakeApp};
