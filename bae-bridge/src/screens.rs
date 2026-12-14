//! The only place a screen subscription is built. Every value a screen shows
//! comes from a coven live query (core's typed wrappers over one), from
//! coven's byte watch beside the catalog image cache's changes (what a
//! device keeps), or from a `FastValueStream`, and reaches the app by pull: the app awaits each
//! value's `next()`. Nothing here takes a channel or a closure loop.
//!
//! This file holds the pulls of the bridge's own watches and the live queries a
//! screen follows whole, each a
//! [`pulled_read!`](bae_bridge_shared::pulled_read) object; the submodules hold the reads whose request a screen changes on the same live
//! query (lists, searches, details, the Storage Manager, the queue's tail) and
//! the streams (fast values, and the steps of an open, a setup
//! call or a close). `AppHandle`'s `subscribe_*` and `feed_*` calls hand out
//! the pull objects this file and its submodules build, and no other code
//! builds one.

use bae_store::live_query::LiveValues;

mod closing;
mod lists;
mod setup;
mod streams;

pub use closing::*;
pub use lists::*;
pub use setup::*;
pub(crate) use streams::*;
pub use streams::{BridgeFastValueChange, FastValueStream};
