#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeHistorySharing {
    Off,
    Private,
    Household,
}
mirror_enum! { BridgeHistorySharing = bae_members::profiles::HistorySharing,
    from_core: pub(crate) fn, into_core: pub(crate) fn,
    variants: { Off, Private, Household },
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeRatingTarget {
    Album { id: String },
    Track { id: String },
}
mirror_enum! { BridgeRatingTarget = bae_members::collections::RatingTarget,
    from_core: pub(crate) fn, into_core: pub(crate) fn,
    variants: { Album(id), Track(id) },
}

/// How the library shows the ratings of albums, or of tracks. `Hidden` is
/// Library settings' *None*: no ratings show, and they stay stored.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeRatingSystem {
    Stars,
    Heart,
    Hidden,
}
mirror_enum! { BridgeRatingSystem = bae_members::profiles::RatingSystem,
    from_core: pub(crate) fn, into_core: pub(crate) fn,
    variants: { Stars, Heart, Hidden },
}

/// What a rating system applies to: the library's albums or its tracks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeRatedItems {
    Albums,
    Tracks,
}
mirror_enum! { BridgeRatedItems = bae_members::profiles::RatedItems,
    from_core: pub(crate) fn, into_core: pub(crate) fn,
    variants: { Albums, Tracks },
}

/// How the library shows the ratings of its albums and of its tracks, which
/// only an admin changes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeRatingSystems {
    pub albums: BridgeRatingSystem,
    pub tracks: BridgeRatingSystem,
    /// Whether the member using this device can change the systems.
    pub can_change: bool,
}

impl BridgeRatingSystems {
    pub(crate) fn from_core(settings: bae_members::profiles::RatingSystemsSettings) -> Self {
        Self {
            albums: BridgeRatingSystem::from_core(settings.systems.albums),
            tracks: BridgeRatingSystem::from_core(settings.systems.tracks),
            can_change: settings.can_change,
        }
    }
}
