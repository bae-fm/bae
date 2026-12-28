#![cfg(all(debug_assertions, target_os = "linux"))]

mod album_page;

use bae_gpui_app_host::{
    component_window, painted_scene, pictures, release_details_fixtures, stage,
    storage_action_stage, storage_fixtures, track_actions,
};
use bae_gpui_test_support::test_strings;
