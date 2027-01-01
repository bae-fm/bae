/// The site whose mark a link to the catalog draws: the catalog's own where
/// the apps have one, else the plain website's.
#[uniffi::export]
pub fn bridge_catalog_site(
    catalog: bae_bridge_shared::BridgeCatalog,
) -> bae_bridge_shared::BridgeLinkSite {
    use bae_bridge_shared::BridgeCatalog as C;
    use bae_bridge_shared::BridgeLinkSite as S;
    match catalog {
        C::MusicBrainz => S::MusicBrainz,
        C::Discogs => S::Discogs,
        C::AllMusic => S::AllMusic,
        C::Bandcamp => S::Bandcamp,
        C::Wikidata => S::Wikidata,
        C::AppleMusic | C::Deezer | C::Genius | C::MusikSammler | C::RateYourMusic | C::Spotify => {
            S::Website
        }
    }
}

/// A coven store registered on this device, with its current committed name.
/// Mirrors `LibraryInfo`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeLibrary {
    pub id: String,
    /// `None` when coven can't read the store's name
    /// ([`BridgeLibraryState::NameUnreadable`]).
    pub name: Option<String>,
    pub path: String,
    pub state: BridgeLibraryState,
    pub is_active: bool,
    /// Whether opening it goes on: it opens, or opening it finishes the
    /// reset, restore or removal that stopped partway. False when its
    /// settings or name can't be read. Mirrors `LibraryState::offers_open`.
    pub offers_open: bool,
    /// Whether this computer keeps the library, whatever its state: deleting
    /// it here deletes the copy its other devices sync with.
    #[uniffi(default = false)]
    pub kept_here: bool,
}

/// The libraries registered on this device, in the order the device lists
/// them, and which ones the next and previous library commands open. Mirrors
/// `LibraryListing`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeLibraryListing {
    pub libraries: Vec<BridgeLibrary>,
    /// Whether any library is registered on this device.
    pub has_libraries: bool,
    /// The libraries the next and previous library commands open, when
    /// the active library opens and another listed library opens too.
    pub active_neighbors: Option<BridgeLibraryNeighbors>,
}

/// The libraries registered on this device, with the answer about the one a screen asked about,
/// which the screen places by. The GPUI app alone asks.
#[derive(Debug, Clone)]
pub struct BridgeAskedLibraryListing {
    pub listing: BridgeLibraryListing,
    /// The library asked about, if one was.
    pub asked: Option<BridgeAskedLibrary>,
}

/// The library a screen asked about.
#[derive(Debug, Clone)]
pub struct BridgeAskedLibrary {
    pub id: String,
    /// Whether the listing has the library.
    pub listed: bool,
}

/// The ids of the libraries that open after and before the active one,
/// wrapping at the listing's ends. Mirrors `LibraryNeighbors`.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeLibraryNeighbors {
    pub next_id: String,
    pub previous_id: String,
}

mirror_struct! {
    BridgeLibraryNeighbors = bae_app_dir::LibraryNeighbors,
    from_core: pub(crate) fn,
    fields: { next_id, previous_id },
}

/// Whether a library on this device opens, and where it is stored. Mirrors
/// `LibraryState`.
#[derive(Debug, Clone, uniffi::Enum)]
pub enum BridgeLibraryState {
    /// It opens: stored in its storage, or on this device only (`None`).
    Openable { storage: Option<super::BridgeStorageLocation> },
    /// Its storage settings can't be read, which keeps it from opening.
    Unreadable { error: super::BridgeError },
    /// Its name can't be read, which keeps it from opening; its row shows
    /// its id, and removing it deletes its files.
    NameUnreadable,
    /// A reset of this device's copy stopped partway; it opens once the reset
    /// runs again and finishes.
    ResetUnfinished {
        /// Where the reset loads the library from.
        from: super::BridgeStoredAt,
        /// The line that says so.
        line: super::BridgeMessage,
    },
    /// A restore of this device's copy stopped partway; it opens once the
    /// restore runs again and finishes.
    RestoreUnfinished {
        /// The `Core` table key of the line that says so.
        line_key: String,
    },
    /// This device is removing it, and the removal stopped partway; it never
    /// opens again, and finishing the removal ends it.
    DeletionUnfinished {
        /// The `Core` table key of the line that says so.
        line_key: String,
    },
}

/// Localization key for a channel count's word ("Mono"/"Stereo"), or `None` for
/// counts the UI renders as "{n}ch". One source of the keys for every platform.
#[uniffi::export]
pub fn bridge_audio_channels_key(channels: i64) -> Option<String> {
    match channels {
        1 => Some("core.audio.channels.mono".to_string()),
        2 => Some("core.audio.channels.stereo".to_string()),
        _ => None,
    }
}
