#![cfg(all(debug_assertions, target_os = "linux"))]

mod buttons_choices;

use bae_gpui_app_host::{component_window, painted_scene, FakeApp};
use bae_gpui_test_support::test_strings;
