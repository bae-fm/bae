//! The apps' library service: [`AppServices`], which the bridge's exports
//! call, over the [`bae_library::OpenLibrary`] the composition root opened,
//! and the live reads the screens pull over the library and its views.

mod app_services;
pub mod live_reads;
#[cfg(all(desktop, any(test, feature = "test-utils")))]
pub mod test_services;

pub use app_services::*;
mod watched_values;
pub use watched_values::{WatchEnded, WatchedValues};
