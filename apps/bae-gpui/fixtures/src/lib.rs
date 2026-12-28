//! Fixture data for tests and screenshots.

#[cfg(all(debug_assertions, target_os = "linux"))]
mod board_picture;

#[cfg(all(debug_assertions, target_os = "linux"))]
pub use board_picture::{board_picture_bytes, board_picture_path, stand_in_picture_bytes};
#[cfg(all(debug_assertions, target_os = "linux"))]
mod board_portrait;

#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
mod real_library;

#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
pub use real_library::RealLibraryFixture;

#[cfg(all(debug_assertions, target_os = "linux"))]
mod cd_flac;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub use cd_flac::cd_flac;

#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod activity;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod album;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod errors;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod history;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod import;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod library;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod main_window;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod people_picker;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod person_reads;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod playback;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod playlists;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod pressings;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod release_gallery;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod search;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod settings;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod storage;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod welcome_opening;
#[cfg(all(debug_assertions, target_os = "linux"))]
pub mod welcome_screen;
