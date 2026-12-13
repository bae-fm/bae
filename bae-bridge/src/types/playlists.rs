//! Playlist pictures and the live listings that pair rows with their SQL count.

use super::{BridgePlaylistAddTarget, BridgePlaylistListRow};
use bae_bridge_shared::BridgeImageRef;

/// The picture of a playlist.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePlaylistCover {
    /// The first entry's cover, if it has one.
    Single { cover: Option<BridgeImageRef> },
    /// Four releases' covers in the order their tracks first appear.
    Grid { covers: Vec<Option<BridgeImageRef>> },
}

/// The visible playlists and their count from one snapshot.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgePlaylistList {
    pub playlists: Vec<BridgePlaylistListRow>,
    pub count: u64,
}

/// The person's own playlists and their count from one snapshot.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgePlaylistAddTargets {
    pub playlists: Vec<BridgePlaylistAddTarget>,
    pub count: u64,
}
