//! Personal ratings and ordered playlists shared through coven's owner tables.

use bae_diagnostics::{error_kind, ErrorFields, TypedError};
pub use bae_types::stars::Stars;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RatingTarget {
    Album(String),
    Track(String),
}

/// A place in a playlist beside one of its entries, named by its position
/// id: just before it or just after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BesideEntry {
    Before(uuid::Uuid),
    After(uuid::Uuid),
}

/// Where an insert puts new playlist entries: at the playlist's start, the
/// one place a playlist with no entries has, or beside one of its entries.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InsertPlace {
    Start,
    Beside(BesideEntry),
}

/// Where a move puts a playlist entry: beside another entry, or one place up
/// or down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EntryPlace {
    Beside(BesideEntry),
    Up,
    Down,
}

#[cfg(any(test, feature = "test-utils"))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Rating {
    pub member: coven::MemberId,
    pub target: RatingTarget,
    pub stars: Stars,
}

/// What the album's page shows of its ratings in the library's system: this
/// person's stars and each other's, in name and id order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlbumRatings {
    pub mine: Option<Stars>,
    pub others: Vec<OtherRating>,
    pub has_raters: bool,
}

/// One other person's stars for an album, under the name their profile
/// carries. A removed person's profile stays, so their rating still names
/// them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OtherRating {
    pub name: String,
    pub stars: Stars,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Playlist {
    pub id: uuid::Uuid,
    pub member: coven::MemberId,
    pub name: String,
    pub audience: coven::Audience,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlaylistEntry {
    pub position_id: uuid::Uuid,
    pub track_id: String,
}

#[derive(Debug, thiserror::Error)]
pub enum CollectionError {
    #[error("a playlist's name cannot be empty")]
    EmptyName,
    #[error("the playlist no longer exists")]
    PlaylistGone,
    #[error("the playlist no longer holds the entry")]
    PlaylistEntryGone,
    #[error("only the playlist's author can change it")]
    NotOwner,
    #[error(transparent)]
    Profile(#[from] crate::profiles::ProfileError),
    #[error(transparent)]
    Database(#[from] bae_store::DbError),
}

impl TypedError for CollectionError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(
            self,
            CollectionError {
                EmptyName,
                PlaylistGone,
                PlaylistEntryGone,
                NotOwner,
                Profile,
                Database,
            }
        ));
        match self {
            Self::Profile(error) => error.record(fields),
            Self::Database(error) => error.record(fields),
            Self::EmptyName | Self::PlaylistGone | Self::PlaylistEntryGone | Self::NotOwner => {}
        }
    }
}

impl From<bae_store::BlankName> for CollectionError {
    fn from(_: bae_store::BlankName) -> Self {
        Self::EmptyName
    }
}

impl CollectionError {
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        match self {
            Self::EmptyName => C::Config,
            Self::PlaylistGone => C::PlaylistGone,
            Self::PlaylistEntryGone => C::PlaylistEntryGone,
            Self::NotOwner => C::Membership,
            Self::Profile(error) => error.category(),
            Self::Database(error) => bae_diagnostics::database_category(error),
        }
    }
}
