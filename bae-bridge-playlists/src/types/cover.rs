//! Playlist pictures.

use bae_bridge_shared::BridgeImageRef;

/// The picture of a playlist.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgePlaylistCover {
    /// The first entry's cover, if it has one.
    Single { cover: Option<BridgeImageRef> },
    /// Four releases' covers in the order their tracks first appear.
    Grid { covers: Vec<Option<BridgeImageRef>> },
}
