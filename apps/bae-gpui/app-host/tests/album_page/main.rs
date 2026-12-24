#![cfg(all(debug_assertions, target_os = "linux"))]

mod album_page;

use bae_gpui_app_host::{
    component_window, painted_scene, pictures, stage, test_strings, track_actions,
};
