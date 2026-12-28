#![cfg(all(debug_assertions, target_os = "linux"))]

mod field_edits;
mod field_reading;
mod fields_start_at_the_right;
mod painted_texts;
mod right_to_left_fields;
mod right_to_left_texts;
mod screen_reader_texts;
mod search_fields;
mod selected_text;
mod text_fields;
mod text_starts_at_the_right;
mod text_width;
mod theme_text;
mod translated_text_direction;
mod wrapped_text;

use bae_gpui_app_host::{answer, component_window, painted_scene, settings_directory};
use bae_gpui_test_support::test_strings;
