//! The live reads the transfers screens pull besides their lists.

#[cfg(desktop)]
mod storage_inspector;

#[cfg(desktop)]
pub use storage_inspector::*;

#[cfg(desktop)]
use bae_app_base::LibraryManager;
use bae_store::live_query::LiveRead;

/// A live read of the rows of the selected releases the Storage Manager list
/// holds. The selection changes in place through [`LiveRead::set`].
pub type LiveStorageSelection =
    LiveRead<std::collections::BTreeSet<String>, crate::screens::BridgeStorageSelection>;
