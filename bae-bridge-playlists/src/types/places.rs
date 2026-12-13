//! The places in a playlist's order that an insert or a move names.

use bae_bridge_shared::BridgeError;

/// A place in a playlist beside one of its entries, named by its position
/// id: just before it or just after it.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeBesideEntry {
    Before { position_id: String },
    After { position_id: String },
}

impl BridgeBesideEntry {
    pub(crate) fn into_core(self) -> Result<bae_members::collections::BesideEntry, BridgeError> {
        use bae_members::collections::BesideEntry;
        let id = |position_id: String| -> Result<_, BridgeError> {
            position_id.parse().map_err(BridgeError::config)
        };
        Ok(match self {
            Self::Before { position_id } => BesideEntry::Before(id(position_id)?),
            Self::After { position_id } => BesideEntry::After(id(position_id)?),
        })
    }
}

/// Where an insert puts new playlist entries: at the playlist's start, the
/// one place a playlist with no entries has, or beside one of its entries.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeInsertPlace {
    Start,
    Beside { place: BridgeBesideEntry },
}

impl BridgeInsertPlace {
    pub(crate) fn into_core(self) -> Result<bae_members::collections::InsertPlace, BridgeError> {
        use bae_members::collections::InsertPlace;
        Ok(match self {
            Self::Start => InsertPlace::Start,
            Self::Beside { place } => InsertPlace::Beside(place.into_core()?),
        })
    }
}

/// Where a move puts a playlist entry: beside another entry, or one place up
/// or down.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeEntryPlace {
    Beside { place: BridgeBesideEntry },
    Up,
    Down,
}

impl BridgeEntryPlace {
    pub(crate) fn into_core(self) -> Result<bae_members::collections::EntryPlace, BridgeError> {
        use bae_members::collections::EntryPlace;
        Ok(match self {
            Self::Beside { place } => EntryPlace::Beside(place.into_core()?),
            Self::Up => EntryPlace::Up,
            Self::Down => EntryPlace::Down,
        })
    }
}
