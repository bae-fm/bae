#![cfg(all(debug_assertions, target_os = "linux"))]

mod edge_snapping;
mod layout_direction;
mod sections_boxes;

use bae_gpui_app_host::{painted_scene, FakeApp};
use bae_gpui_test_support::test_strings;
