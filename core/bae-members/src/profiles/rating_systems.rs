//! How the library shows ratings: the one `rating_systems` row, which the
//! library's first write inserts with stars for albums and for tracks, and
//! which only an admin changes. coven refuses anyone else's write to it on
//! every device (an admin-only table).

use super::*;
use crate::collections::Stars;
use crate::profiles::TrackRating;
use bae_diagnostics::{error_kind, ErrorFields, TypedError};
use bae_store::WriteStatements;

/// How the library shows the ratings of albums, or of tracks. Each person's
/// rating stays one to five stars, or none, under every system.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RatingSystem {
    /// One to five stars.
    Stars,
    /// A heart on what the person rated three stars or more.
    Heart,
    /// No ratings shown, which Library settings calls *None*. The ratings
    /// stay stored.
    Hidden,
}

impl RatingSystem {
    pub(super) fn as_str(self) -> &'static str {
        match self {
            Self::Stars => "stars",
            Self::Heart => "heart",
            Self::Hidden => "hidden",
        }
    }
}

impl std::str::FromStr for RatingSystem {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value {
            "stars" => Ok(Self::Stars),
            "heart" => Ok(Self::Heart),
            "hidden" => Ok(Self::Hidden),
            _ => Err(format!("{value:?} is not a rating system")),
        }
    }
}

/// What a rating system applies to: the library's albums or its tracks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RatedItems {
    Albums,
    Tracks,
}

/// How the library shows the ratings of its albums and of its tracks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RatingSystems {
    pub albums: RatingSystem,
    pub tracks: RatingSystem,
}

/// The rating systems as Library settings shows them to this member.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RatingSystemsSettings {
    pub systems: RatingSystems,
    pub can_change: bool,
}

#[derive(Debug, thiserror::Error)]
pub enum RatingSystemError {
    /// The person using this device is not an admin of the library, so coven
    /// refused the write.
    #[error("only an admin can change how the library shows ratings")]
    NotAdmin,
    #[error(transparent)]
    Database(bae_store::DbError),
}

impl TypedError for RatingSystemError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, RatingSystemError { NotAdmin, Database }));
        match self {
            Self::Database(error) => error.record(fields),
            Self::NotAdmin => {}
        }
    }
}

impl From<DbError> for RatingSystemError {
    fn from(error: DbError) -> Self {
        if admin_write_refused(&error) {
            Self::NotAdmin
        } else {
            Self::Database(error)
        }
    }
}

impl RatingSystemError {
    pub fn category(&self) -> bae_diagnostics::UiErrorCategory {
        use bae_diagnostics::UiErrorCategory as C;
        match self {
            Self::NotAdmin => C::Membership,
            Self::Database(error) => bae_diagnostics::database_category(error),
        }
    }
}

/// The library's rating systems as its first write sets them: stars for
/// albums and for tracks.
pub(crate) fn write_first_rating_systems(
    sql: &bae_store::MemberContext<'_>,
) -> rusqlite::Result<()> {
    sql.run(&InsertRatingSystemsParams { system: RatingSystem::Stars.as_str() })?;
    Ok(())
}

coven::write!(
    InsertRatingSystems(system: &'static str),
    r#"INSERT INTO rating_systems (id, albums, tracks) VALUES ('library', :system, :system)"#
);

coven::write!(
    SetAlbumRatingSystem(system: &'static str),
    r#"UPDATE rating_systems SET albums = :system WHERE id = 'library'"#
);

coven::write!(
    SetTrackRatingSystem(system: &'static str),
    r#"UPDATE rating_systems SET tracks = :system WHERE id = 'library'"#
);

// The library's one `rating_systems` row.
coven::fragment!(
    LibraryRatingSystems,
    r#"
    SELECT systems.albums, systems.tracks
    FROM rating_systems AS systems
    WHERE systems.id = 'library'
"#
);

// The library's rating systems, and whether the member using this device may
// change them.
coven::read!(
    RatingSystemsToChange,
    r#"
    SELECT library.*, viewer.*
    FROM @crate::profiles::rating_systems::LibraryRatingSystems AS library
    JOIN @crate::membership::fragments::SelfIsAdmin AS viewer ON 1
"#
);

/// The fewest stars *Heart* shows as a heart.
const MIN_HEART_STARS: Stars = Stars::Three;

/// `bae_fewest_stars_shown(system)`: the fewest stars of a rating the stored
/// rating system `system` shows: one under *Stars*, [`MIN_HEART_STARS`] under
/// *Heart*, and NULL, which no rating reaches, under *None*.
pub(crate) fn fewest_stars_shown(
    arguments: &bae_store::SqlArguments<'_>,
) -> rusqlite::Result<rusqlite::types::Value> {
    use rusqlite::types::Value;
    let system: RatingSystem = arguments
        .get::<String>(0)?
        .parse()
        .map_err(|refusal: String| rusqlite::Error::UserFunctionError(refusal.into()))?;
    Ok(match system {
        RatingSystem::Stars => Value::Integer(Stars::One as i64),
        RatingSystem::Heart => Value::Integer(MIN_HEART_STARS as i64),
        RatingSystem::Hidden => Value::Null,
    })
}

/// Whether *Heart* shows a rating of `stars` as a heart: three stars or
/// more.
fn is_heart(stars: Stars) -> bool {
    stars as i64 >= MIN_HEART_STARS as i64
}

/// How `system` shows the `stars` this person gave a track.
fn track_rating_shown_under(system: RatingSystem, stars: Option<Stars>) -> TrackRating {
    match system {
        RatingSystem::Hidden => TrackRating::Hidden,
        RatingSystem::Stars => TrackRating::Stars(stars),
        RatingSystem::Heart => TrackRating::Heart(stars.is_some_and(is_heart)),
    }
}

/// `bae_track_rating_shown(system, stars)`: the rating a track's row shows,
/// as the JSON of a [`TrackRating`], for the stored rating system `system` of
/// tracks and the stored `stars` this person gave the track, NULL when they
/// gave none.
pub(crate) fn track_rating_shown(
    arguments: &bae_store::SqlArguments<'_>,
) -> rusqlite::Result<rusqlite::types::Value> {
    use rusqlite::types::Value;
    let refuse = |refusal: String| rusqlite::Error::UserFunctionError(refusal.into());
    let system: RatingSystem = arguments.get::<String>(0)?.parse().map_err(refuse)?;
    let stars =
        arguments.get::<Option<i64>>(1)?.map(Stars::try_from).transpose().map_err(refuse)?;
    let shown = serde_json::to_string(&track_rating_shown_under(system, stars))
        .map_err(|error| rusqlite::Error::UserFunctionError(error.into()))?;
    Ok(Value::Text(shown))
}

impl LibraryRatingSystems {
    fn systems(&self) -> Result<RatingSystems, DbError> {
        let system = |stored: &str| {
            stored.parse().map_err(|refusal| DbError::unreadable("a rating system", refusal))
        };
        Ok(RatingSystems { albums: system(&self.albums)?, tracks: system(&self.tracks)? })
    }
}

impl Profiles {
    /// How the library shows ratings, live: the first value at once, then
    /// one after each change, with the permission to change either system.
    pub fn subscribe_rating_systems(&self) -> coven::LiveQuery<RatingSystemsSettings, DbError> {
        self.inner.store.subscribe_row(RatingSystemsToChangeParams {}).process(|row| {
            Ok(RatingSystemsSettings {
                systems: row.library.systems()?,
                can_change: row.viewer.self_is_admin,
            })
        })
    }

    /// Show the ratings of `items` with `system`, for everyone in the
    /// library. The library's other rating system stays as it is. No rating
    /// changes: each shows in the new system from the stars it holds.
    pub async fn set_rating_system(
        &self,
        items: RatedItems,
        system: RatingSystem,
    ) -> Result<(), RatingSystemError> {
        let system = system.as_str();
        self.inner
            .store
            .call(move |sql| {
                let changed = match items {
                    RatedItems::Albums => sql.run(&SetAlbumRatingSystemParams { system })?,
                    RatedItems::Tracks => sql.run(&SetTrackRatingSystemParams { system })?,
                };
                // The library's first write inserted the row, and nothing
                // deletes it.
                match changed {
                    0 => Err(rusqlite::Error::QueryReturnedNoRows.into()),
                    _ => Ok(()),
                }
            })
            .await?;
        Ok(())
    }
}

#[cfg(test)]
#[path = "rating_systems_tests.rs"]
mod tests;

/// Remove the required rating systems row from a test library's file.
#[cfg(any(test, feature = "test-utils"))]
pub async fn remove_rating_systems_for_test(directory: &std::path::Path) {
    let directory = directory.to_path_buf();
    bae_util::test_spawn::on_blocking_pool(move || {
        bae_store::test_fixtures::planted_damage::plant_in_library_file(
            &directory,
            "rating_systems",
            "DELETE FROM rating_systems WHERE id = 'library'",
        )
    })
    .await;
}
