use super::*;
use bae_bridge_shared::BridgeMemberRef;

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

/// An album's ratings as its page shows them under the library's rating
/// system for albums.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeAlbumRating {
    /// *None*: the page shows no rating.
    Hidden,
    /// *Stars*: the person's stars, and who rated the album.
    Stars {
        /// The stars this person gave the album.
        mine: Option<BridgeStars>,
        /// Who rated the album: this person first, when they did, then each
        /// other person who did, by name. None when nobody rated the album.
        raters: Option<Vec<BridgeRater>>,
    },
    /// *Heart*: whether this person hearted the album, and who did.
    Heart {
        hearted: bool,
        /// Who has a heart on the album: this person first, when they do,
        /// then each other person who does, by name. None when nobody has
        /// a heart on the album.
        hearters: Option<Vec<BridgeHearter>>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeRater {
    /// This person; their stars are `BridgeAlbumRating::Stars.mine`.
    You,
    Member {
        name: String,
        stars: BridgeStars,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeHearter {
    You,
    Member { name: String },
}

impl BridgeAlbumRating {
    /// The album's ratings `ratings` under the library's rating system for
    /// albums.
    pub(crate) fn of(
        system: bae_members::profiles::RatingSystem,
        ratings: bae_members::collections::AlbumRatings,
    ) -> Self {
        use bae_members::profiles::RatingSystem;
        match system {
            RatingSystem::Hidden => Self::Hidden,
            RatingSystem::Stars => {
                let raters = ratings.has_raters.then(|| {
                    ratings
                        .mine
                        .map(|_| BridgeRater::You)
                        .into_iter()
                        .chain(ratings.others.into_iter().map(|other| BridgeRater::Member {
                            name: other.name,
                            stars: BridgeStars::from_core(other.stars),
                        }))
                        .collect()
                });
                Self::Stars { mine: ratings.mine.map(BridgeStars::from_core), raters }
            }
            RatingSystem::Heart => {
                let hearted = ratings.mine.is_some();
                let hearters = ratings.has_raters.then(|| {
                    hearted
                        .then_some(BridgeHearter::You)
                        .into_iter()
                        .chain(
                            ratings
                                .others
                                .into_iter()
                                .map(|other| BridgeHearter::Member { name: other.name }),
                        )
                        .collect()
                });
                Self::Heart { hearted, hearters }
            }
        }
    }
}

/// A calendar day: the date the playing device showed when a play began.
#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Record)]
pub struct BridgeDay {
    pub year: i32,
    /// From 1 for January.
    pub month: u8,
    pub day: u8,
}
impl BridgeDay {
    fn from_core(day: time::Date) -> Self {
        Self { year: day.year(), month: u8::from(day.month()), day: day.day() }
    }
}

/// One play as History lists it: the track, when it began, the day it was
/// played and whose it is.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeHistoryPlay {
    pub id: String,
    pub track: BridgeListedTrack,
    /// When the play began, as Unix epoch milliseconds; the app formats it.
    pub started_at: i64,
    /// The day the play was played on, as the playing device's calendar
    /// showed it.
    pub played_on: BridgeDay,
    /// Whether this is the newest play the list shows of its day, which
    /// starts the day's heading.
    pub opens_day: bool,
    /// Whose play it is.
    pub member: BridgeMemberRef,
}
impl BridgeHistoryPlay {
    pub(crate) fn from_core(value: bae_views::history::HistoryRow) -> Self {
        use bae_util::timestamp::StoredTimestamp as _;
        let bae_views::history::HistoryRow { id, track, started_at, played_on, opens_day, member } =
            value;
        Self {
            id: id.to_string(),
            track: BridgeListedTrack::from_core(track),
            started_at: started_at.unix_timestamp_millis(),
            played_on: BridgeDay::from_core(played_on),
            opens_day,
            member: BridgeMemberRef::from_core(member),
        }
    }
}

/// A person whose plays History's menu offers to show.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeHistoryMember {
    /// Their member id, which History's list takes to show their plays.
    pub member: String,
    pub name: String,
    /// Whether History shows this person's plays.
    pub chosen: bool,
}
impl BridgeHistoryMember {
    pub(crate) fn from_core(value: bae_views::history::HistoryMember) -> Self {
        let bae_views::history::HistoryMember { member, name, chosen } = value;
        Self { member: member.to_string(), name, chosen }
    }
}

/// Whose plays History shows, as its menu names them.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum BridgeHistoryShown {
    Everyone,
    Member { name: String },
}
impl BridgeHistoryShown {
    pub(crate) fn from_core(value: bae_views::history::HistoryShown) -> Self {
        match value {
            bae_views::history::HistoryShown::Everyone => Self::Everyone,
            bae_views::history::HistoryShown::Member { name } => Self::Member { name },
        }
    }
}
