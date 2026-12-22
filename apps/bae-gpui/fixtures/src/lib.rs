//! Fixture data for tests and screenshots.

#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
mod real_library;

#[cfg(all(debug_assertions, feature = "test-utils", target_os = "linux"))]
pub use real_library::RealLibraryFixture;
