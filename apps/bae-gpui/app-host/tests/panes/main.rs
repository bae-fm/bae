#![cfg(all(debug_assertions, target_os = "linux"))]

mod panes;

use bae_gpui_app_host::{painted_scene, stage, test_strings, FakeApp};
