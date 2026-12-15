//! What the people domain offers to other reads: a person's profile, the
//! stars the person using this device gave tracks, an album's ratings, and the
//! plays History lists.

use crate::collections::{AlbumRatings, OtherRating, Stars};
use crate::profiles::RatingSystem;
use bae_store::DbError;

// A person's profile, which keeps its member id after the member's removal,
// with its avatar's stored file, none for a profile with no avatar. An
// avatar's reference always names a record in `coven_files`, which coven
// deletes only with the last reference (coven 17.2).
coven::fragment!(
    ProfileRow complete {
        id: coven::MemberId,
        private_circle: coven::CircleId,
        history_sharing: crate::profiles::HistorySharing
    },
    r#"
    SELECT p.id, p.name, p.private_circle, p.history_sharing, avatar.*
    FROM profiles AS p
    LEFT JOIN @bae_store::file_version::StoredFileVersion AS avatar ON avatar.file = p.avatar_id
"#
);

// The rating each track's row shows the person using this device, as the JSON of
// a `TrackRating` (`bae_track_rating_shown`): the stars they gave the track,
// under the library's rating system for tracks. The `given` relation of a
// read of track rows.
coven::fragment!(
    OwnTrackRatings complete { track_id: String, shown: String },
    r#"
    SELECT track.track_id,
           bae_track_rating_shown(
               (SELECT systems.tracks FROM rating_systems AS systems WHERE systems.id = 'library'),
               (SELECT rated.stars FROM ratings AS rated
                WHERE rated.profile_id = (SELECT own.member FROM coven_members AS own
                                          WHERE own.is_self)
                  AND rated.track_id = track.track_id)) AS shown
    FROM @bae_records::records::spread_fragments::TrackRow AS track
"#
);

// The library's rating system for albums, as `albums`, with the ratings of the
// album `album` that the system shows: those of at least
// `bae_fewest_stars_shown` stars. `mine` is the rating of the person using this
// device, `others` each other person's, in name then id order, and
// `has_raters` whether either shows one. SQLite finds the album's ratings
// through `ratings_album`.
coven::fragment!(
    AlbumRatingsShown complete(album: String) {
        struct ShownRating { name: String, stars: i64 }
        mine: Option<i64>,
        others: json<Vec<ShownRating>>,
        has_raters: bool,
    },
    r#"
    WITH system AS (
        SELECT library.albums, bae_fewest_stars_shown(library.albums) AS minimum
        FROM @crate::profiles::rating_systems::LibraryRatingSystems AS library
    ),
    shown AS MATERIALIZED (
        SELECT system.albums,
               (SELECT rated.stars FROM ratings AS rated
                WHERE rated.album_id = :album
                  AND rated.profile_id = (SELECT own.member FROM coven_members AS own
                                         WHERE own.is_self)
                  AND rated.stars >= system.minimum) AS mine,
               (SELECT json_group_array(json_object('name', rater.name, 'stars', rated.stars)
                                        ORDER BY rater.name, rater.id)
                FROM ratings AS rated JOIN profiles AS rater ON rater.id = rated.profile_id
                WHERE rated.album_id = :album
                  AND rated.profile_id IS NOT (SELECT own.member FROM coven_members AS own
                                              WHERE own.is_self)
                  AND rated.stars >= system.minimum) AS others
        FROM system
    )
    SELECT shown.albums, shown.mine, shown.others,
           shown.mine IS NOT NULL OR json_array_length(shown.others) > 0 AS has_raters
    FROM shown
"#
);

impl AlbumRatingsShown {
    /// The album ratings a read of an existing album must find. The library's
    /// first write installs the rating system, and no operation removes it.
    pub fn required(
        ratings: Option<Self>,
        bugs: &dyn coven::task::BugSink,
    ) -> Result<(RatingSystem, AlbumRatings), DbError> {
        ratings
            .ok_or_else(|| {
                DbError::reported_invariant(
                    bugs,
                    "read an album's ratings",
                    "the library has no album rating system",
                )
            })?
            .into_ratings()
    }

    /// The library's rating system for albums, and the album's ratings it
    /// shows.
    pub fn into_ratings(self) -> Result<(RatingSystem, AlbumRatings), DbError> {
        let system = self
            .albums
            .parse()
            .map_err(|refusal| DbError::unreadable("a rating system", refusal))?;
        let stars = |value: i64| {
            Stars::from_stored(value)
                .ok_or_else(|| DbError::unreadable("an album rating's stars", value))
        };
        let others = self
            .others
            .into_iter()
            .map(|other| Ok(OtherRating { name: other.name, stars: stars(other.stars)? }))
            .collect::<Result<_, DbError>>()?;
        let mine = self.mine.map(stars).transpose()?;
        Ok((system, AlbumRatings { mine, others, has_raters: self.has_raters }))
    }
}

// [`AlbumRatingsShown`]'s row, which tests read, and whose plan one reads.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    AlbumRatingsRead(album: String),
    r#"
    SELECT ratings.*
    FROM @crate::profiles::fragments::AlbumRatingsShown(album: :album) AS ratings
"#
);

/// The library's rating system for albums and the ratings of the album
/// `album` it shows, followed as they change.
#[cfg(any(test, feature = "test-utils"))]
pub fn subscribe_album_ratings(
    store: &bae_store::Store,
    album: &str,
) -> coven::LiveQuery<(RatingSystem, AlbumRatings), DbError> {
    store.subscribe(AlbumRatingsReadParams { album: album.to_string() }).process(|rows| {
        bae_store::exactly_one::<AlbumRatingsReadParams, _>(rows)?.ratings.into_ratings()
    })
}

impl ProfileRow {
    /// The person as a row beside their work shows them.
    pub fn into_member_ref(self) -> crate::profiles::MemberRef {
        crate::profiles::MemberRef {
            member: self.id,
            name: self.name,
            avatar_version: self.avatar.map(|avatar| avatar.into_parts().1),
        }
    }
}

// Each play's place in History's order, newest first (when it began, then its
// id), and whose it is. `history_order` and `history_profile_order` index that
// order over everyone's plays and over one person's.
coven::fragment!(
    PlayPlace complete,
    r#"
    SELECT play.started_at, play.id, play.profile_id
    FROM history AS play
"#
);

// Each play as History of everyone's plays lists it. `opens_day`: it is the
// newest play of its day, which `history_day` finds.
coven::fragment!(
    ListedPlay complete { opens_day: bool },
    r#"
    SELECT play.started_at, play.id, play.profile_id, play.track_id, play.played_on,
           play.id = (SELECT newest.id FROM history AS newest
                      WHERE newest.played_on = play.played_on
                      ORDER BY newest.started_at DESC, newest.id DESC
                      LIMIT 1) AS opens_day
    FROM history AS play
"#
);

// Each play as History of one person's plays lists it. `opens_day`: it is that
// person's newest play of its day, which `history_profile_day` finds.
coven::fragment!(
    ListedMemberPlay complete { opens_day: bool },
    r#"
    SELECT play.started_at, play.id, play.profile_id, play.track_id, play.played_on,
           play.id = (SELECT newest.id FROM history AS newest
                      WHERE newest.profile_id = play.profile_id
                        AND newest.played_on = play.played_on
                      ORDER BY newest.started_at DESC, newest.id DESC
                      LIMIT 1) AS opens_day
    FROM history AS play
"#
);

// Whether any of the tracks `asked` has what a person keeps of it: a rating,
// a play in the history or a playlist entry. Deleting the track deletes them.
coven::fragment!(
    TracksHaveKeptData complete with asked(track_id TEXT) { kept: bool },
    r#"
    SELECT EXISTS (SELECT 1 FROM asked
                   JOIN ratings AS rated ON rated.track_id = asked.track_id)
        OR EXISTS (SELECT 1 FROM asked
                   JOIN history AS played ON played.track_id = asked.track_id)
        OR EXISTS (SELECT 1 FROM asked
                   JOIN playlist_entries AS entry ON entry.track_id = asked.track_id) AS kept
"#
);

impl TracksHaveKeptData {
    /// Whether any of the tracks has a rating, a play or a playlist entry.
    pub fn any(&self) -> bool {
        self.kept
    }
}
