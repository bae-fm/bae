#![cfg(all(debug_assertions, target_os = "linux"))]

mod buttons_choices;

use bae_gpui_app_host::{painted_scene, test_strings, FakeApp};
