use bae_bridge_shared::BridgeStars;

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
