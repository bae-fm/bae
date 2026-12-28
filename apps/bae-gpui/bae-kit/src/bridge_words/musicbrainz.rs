//! The words of a wait on a MusicBrainz that turns everyone away.

use bae_bridge_shared::bridge_musicbrainz_busy_key;

use crate::BridgeMessage;

/// What a place where a person waits for MusicBrainz says while it turns everyone away.
pub fn bridge_musicbrainz_busy_line() -> BridgeMessage {
    BridgeMessage { key: bridge_musicbrainz_busy_key(), args: Vec::new() }
}
