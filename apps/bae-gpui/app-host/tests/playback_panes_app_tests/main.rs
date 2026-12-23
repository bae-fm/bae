#![cfg(all(debug_assertions, target_os = "linux"))]

mod playback_panes_app_tests;

use bae_gpui_app_host::{
    component_window, followed_stores, layer_window, painted_scene, people_window, test_strings,
    track_actions, view_stage,
};
