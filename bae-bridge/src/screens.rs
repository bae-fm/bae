//! The only place a screen subscription is built. Every value a screen shows
//! comes from a coven live query (core's typed wrappers over one), from
//! coven's byte watch beside the catalog image cache's changes (what a
//! device keeps), or from a `FastValueStream`, and reaches the app by pull: the app awaits each
//! value's `next()`. Nothing here takes a channel or a closure loop.
//!
//! The submodules hold the pulls of the long lists, of the setup states and of
//! whether the system refuses bae the local network, and
//! the streams (fast values, and the steps of an open, a setup call or a close).
//! `AppHandle`'s `subscribe_*` and `feed_*` calls hand out the pull objects the
//! submodules build, and no other code builds one.

mod closing;
mod lists;
mod local_network;
mod setup;
mod streams;

pub use closing::*;
pub use lists::*;
pub use local_network::*;
pub use setup::*;
pub(crate) use streams::*;
pub use streams::{BridgeFastValueChange, FastValueStream};
