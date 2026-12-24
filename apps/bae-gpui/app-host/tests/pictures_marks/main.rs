#![cfg(all(debug_assertions, target_os = "linux"))]

mod pictures_marks;

use bae_gpui_app_host::{painted_scene, pictures, test_strings, FakeApp};
