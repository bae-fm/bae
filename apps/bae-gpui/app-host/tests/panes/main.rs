#![cfg(all(debug_assertions, target_os = "linux"))]

mod panes;

use bae_gpui_app_host::{
    component_window, followed_stores, now_playing_window, painted_scene, settings_directory,
    stage, track_actions, FakeApp,
};
use bae_gpui_test_support::test_strings;
