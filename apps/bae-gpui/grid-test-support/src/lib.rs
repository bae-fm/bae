//! The grid helpers and motion checks.

#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod album_grid_app_tests;
#[cfg(test)]
mod album_grid_tests;
#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod album_page;
#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod grid_app_tests;
#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod grid_fixture;
#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod grid_input_app_tests;
#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod grid_motion_frame;
#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod grid_pictures_app_tests;
#[cfg(all(debug_assertions, target_os = "linux", feature = "test-utils"))]
pub mod grid_window;
#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod grouped_grid_app_tests;
#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod library_heading_row_tests;
#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod library_view;
#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod main_window;
#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod main_window_parts;
#[cfg(all(test, debug_assertions, target_os = "linux"))]
mod test_detail;
