//! The started app and its service over the fake core, and what the app's tests share.

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
mod fake_app;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
mod scene_hands;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub use fake_app::{FakeApp, SceneWindow};

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub use scene_hands::SceneHands;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod answer;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod browse;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod component_window;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod credit_fixtures;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod devices_window;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod editor_fixtures;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod folder_fixtures;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod followed_stores;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod import_fixtures;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod layer_window;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod list_parts;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod now_playing_window;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod painted_scene;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod people_fixtures;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod people_window;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod pictures;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod progress;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod release_details_fixtures;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod release_gallery;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod screen_reader;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod selection_observation;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod sort_row;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod stage;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod storage_action_stage;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod storage_fixtures;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod test_strings;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod track_actions;

#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod view_stage;

/// An empty folder in place of the device's settings, which its app saves sort orders in.
#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
#[expect(clippy::disallowed_methods, reason = "device preferences live outside the library")]
pub fn settings_directory() -> tempfile::TempDir {
    tempfile::tempdir().expect("create a temporary settings folder")
}
