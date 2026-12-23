//! The started app and its service over the fake core, and what the app's tests share.

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod editor;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod image_loading;

#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
mod fake_app;

#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
pub use fake_app::FakeApp;

#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
pub mod component_window;

#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
pub mod followed_stores;

#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
pub mod import_fixtures;

#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
pub mod layer_window;

#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
pub mod painted_scene;

#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
pub mod people_window;

#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
pub mod pictures;

#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
pub mod progress;

#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
pub mod selection_observation;

#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
pub mod sort_row;

#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
pub mod stage;

#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
pub mod storage_fixtures;

#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
pub mod test_strings;

#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
pub mod view_stage;

/// An empty folder in place of the device's settings, which its app saves sort orders in.
#[cfg(all(debug_assertions, target_os = "linux", any(test, feature = "test-utils")))]
#[expect(clippy::disallowed_methods, reason = "device preferences live outside the library")]
pub fn settings_directory() -> tempfile::TempDir {
    tempfile::tempdir().expect("create a temporary settings folder")
}

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod settings;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod interaction_harness_tests;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod library_session_tests;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod artwork_scan_tests;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod real_library_tests;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod theme_text;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod wrapped_text;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod buttons_choices;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod catalog;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod pictures_marks;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod sections_boxes;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod screen_reads;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod people_works;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod storage;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod storage_transfers;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod settings_sync;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod window_frame;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod playback_queue;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod playback_panes_app_tests;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod panes;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod media_session;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod mac_components_tests;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod track_save_as_tests;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod scan_codes;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod waits_placeholders;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod library_stores;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod library_kit_tests;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod bae_app_tests;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod import_stores;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod import_commands;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod library_setup;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod text_fields;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod welcome_screen;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod menus_sheets_alerts;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod library_kit_app_tests;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod notices_rows_steps;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod lightbox_pick_list;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod library_browse_app_tests;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod track_actions;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod album_page;

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod playback_panes_tests;
