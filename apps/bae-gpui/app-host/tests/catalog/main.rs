#![cfg(all(debug_assertions, target_os = "linux"))]

mod catalog;

use bae_gpui_app_host::{
    component_window, import_fixtures, painted_scene, selection_observation, stage, FakeApp,
};
use bae_gpui_test_support::test_strings;
