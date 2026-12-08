//! Profiles belong to coven members; private data belongs to their
//! self-only circle.

use bae_store::{DbError, Store};
use bae_store::{ReadContext, WriteContext};
use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ValueRef};
use std::sync::Arc;
use time::UtcDateTime;

mod avatar;
pub use avatar::AvatarError;
mod collections;
pub mod fragments;
mod history;
mod initials;
pub use initials::initials;
pub mod listed_track;
pub use listed_track::{ListedTrack, TrackRating};
pub(crate) mod joining;
pub use joining::private_circle_name;
pub mod playlist_fragments;
mod profile;
pub(crate) use profile::name_this_member_goes_by;
pub mod library_languages;
pub use library_languages::{LibraryLanguageError, LibraryLanguageName};
pub mod rating_systems;
pub use rating_systems::{
    RatedItems, RatingSystem, RatingSystemError, RatingSystems, RatingSystemsSettings,
};

struct ProfilesInner {
    /// The store every read and write of the people runs through.
    store: Store,
    /// The installation's budget of open files, which a read of an avatar
    /// takes its place from.
    files: coven::FileBudget,
}

/// The library's profiles, ratings and rating systems, playlists and plays
/// over the store.
#[derive(Clone)]
pub struct Profiles {
    inner: Arc<ProfilesInner>,
}

impl std::fmt::Debug for Profiles {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Profiles").finish_non_exhaustive()
    }
}

impl Profiles {
    pub fn new(store: Store, files: coven::FileBudget) -> Self {
        Profiles { inner: Arc::new(ProfilesInner { store, files }) }
    }
}

/// The UUID `text` that `what` holds.
fn stored_uuid(what: &str, text: &str) -> Result<uuid::Uuid, DbError> {
    uuid::Uuid::parse_str(text).map_err(|_error| DbError::unreadable(what, text))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sharing {
    Private,
    Household,
}

impl Sharing {
    /// Who a stored audience lets see a playlist: the store is the household,
    /// a circle is the person alone.
    pub fn of_audience(audience: coven::Audience) -> Self {
        match audience {
            coven::Audience::Store => Self::Household,
            coven::Audience::Circle(_) => Self::Private,
        }
    }

    pub fn audience(self, circle: coven::CircleId) -> coven::Audience {
        match self {
            Self::Private => coven::Audience::Circle(circle),
            Self::Household => coven::Audience::Store,
        }
    }
}

/// Who sees a person's listening history, or that none is kept (§5.3).
/// Playlists take only [`Sharing`]: a playlist has no "off".
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HistorySharing {
    /// New plays are not recorded at all.
    Off,
    Private,
    Household,
}

impl HistorySharing {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::Private => "private",
            Self::Household => "household",
        }
    }

    /// Where a play begun under this setting goes; `None` when none is kept.
    pub fn audience(self, circle: coven::CircleId) -> Option<coven::Audience> {
        match self {
            Self::Off => None,
            Self::Private => Some(Sharing::Private.audience(circle)),
            Self::Household => Some(Sharing::Household.audience(circle)),
        }
    }
}

impl FromSql for HistorySharing {
    /// The setting a `history_sharing` column holds.
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        match value.as_str()? {
            "off" => Ok(Self::Off),
            "private" => Ok(Self::Private),
            "household" => Ok(Self::Household),
            other => {
                Err(FromSqlError::Other(format!("{other} names no history sharing setting").into()))
            }
        }
    }
}

/// A person as a screen's row refers to them: who made a playlist, whose play
/// it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MemberRef {
    pub member: coven::MemberId,
    pub name: String,
    /// The version of the person's avatar; `None` without one.
    pub avatar_version: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub id: coven::MemberId,
    pub name: String,
    pub private_circle: coven::CircleId,
    pub history_sharing: HistorySharing,
    /// The avatar the row references, if any.
    pub avatar: Option<Avatar>,
}

/// A person's avatar: the coven file the row references, and its version,
/// which the apps cache the image by as they do covers
/// ([`bae_store::file_version`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Avatar {
    pub file: coven::FileId,
    pub version: String,
}

/// Someone in the library: their membership, and their profile, which a
/// device of theirs writes as it registers: another device may read the
/// membership before that write has synced. A removed person's profile
/// stays, read-only, but they are no one in the library.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Member {
    pub profile: Option<Profile>,
    pub membership: crate::membership::MembershipMember,
}

/// What the library's people screens show: the person using this device, the
/// other people in member-id order, and how many people and devices the
/// library has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MembersView {
    pub own: Option<Member>,
    pub others: Vec<Member>,
    /// Everyone in the library, this device's person included.
    pub members: u64,
    /// The active devices of everyone in the library.
    pub devices: u64,
}

#[derive(Debug, thiserror::Error)]
pub enum ProfileError {
    #[error("this device is not registered in the library yet")]
    NotRegistered,
    #[error("this person has no profile")]
    Missing,
    #[error("a person's name cannot be empty")]
    EmptyName,
    #[error(transparent)]
    Database(#[from] bae_store::DbError),
}

/// A bug the store carried back, which the store reported as it returned;
/// a refusal of the profile holds none.
impl bae_util::task_failure::ReportedBug for ProfileError {
    fn reported_bug(&self) -> Option<&coven::task::Bug> {
        match self {
            Self::Database(error) => error.reported_bug(),
            Self::NotRegistered | Self::Missing | Self::EmptyName => None,
        }
    }
}

impl From<coven::CovenError> for ProfileError {
    fn from(error: coven::CovenError) -> Self {
        Self::Database(error.into())
    }
}

impl From<bae_store::BlankName> for ProfileError {
    fn from(_: bae_store::BlankName) -> Self {
        Self::EmptyName
    }
}

impl ProfileError {
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        match self {
            Self::NotRegistered | Self::Missing | Self::EmptyName => C::Config,
            Self::Database(error) => bae_diagnostics::database_category(error),
        }
    }
}

/// The library's first write: its rating systems and its language.
pub(crate) fn write_first_settings(sql: &bae_store::MemberContext<'_>) -> rusqlite::Result<()> {
    rating_systems::write_first_rating_systems(sql)?;
    library_languages::write_first_library_languages(sql)
}
