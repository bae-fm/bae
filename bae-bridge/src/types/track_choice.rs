//! The tracks that a drop or an add from the album grid names.

/// What an add to Up Next or to a playlist names its tracks by: what a drag
/// carries, or what the album grid's menu acts on.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeTrackChoice {
    /// Albums picked in the album grid, in no order.
    Albums { album_ids: Vec<String> },
    /// Tracks picked in `list`, in no order.
    Picked { list: bae_bridge_shared::BridgeTrackList, track_ids: Vec<String> },
    /// One track.
    Track { track_id: String },
}
