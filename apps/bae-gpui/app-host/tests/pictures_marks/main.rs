#![cfg(all(debug_assertions, target_os = "linux"))]

mod pictures_marks;

use bae_gpui_app_host::{painted_scene, pictures, FakeApp};
use bae_gpui_test_support::test_strings;
