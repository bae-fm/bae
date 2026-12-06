//! What the people domain offers to the playlist screens: a playlist as it is
//! listed, a playlist's entries in order, and whether the person using this
//! device can make a playlist.

use crate::collections::{PlaylistCover, PlaylistEntryRow, PlaylistSummary, COVER_GRID};
use crate::profiles::{stored_uuid, ListedTrack, MemberRef, RatingSystem, Sharing};
use bae_records::cover_ref;
use bae_store::DbError;
use bae_types::count_label::CountLabel;

// The person using this device, as the member whose playlists are their own.
coven::fragment!(
    SelfMember { own_member: String },
    r#"
    SELECT own.member AS own_member
    FROM coven_members AS own
    WHERE own.is_self AND NOT own.removed
"#
);

// Each playlist as it is listed: its owner, whether this device's person made
// it, how many entries it has, how long their tracks play, and the covers of
// the first four different releases its entries are on, in entry order.
coven::fragment!(
    ListedPlaylist {
        audience: coven::Audience,
        yours: bool,
        track_count: u64,
        total_duration_ms: u64,
        struct PlaylistCoverDocument { release_id: String, version: Option<String> }
        covers: json<Vec<PlaylistCoverDocument>>,
    },
    r#"
    SELECT pl.id AS playlist_id, pl.name AS playlist_name, pl.audience, owner.*,
           COALESCE(pl.profile_id = (SELECT self.own_member
                                    FROM @crate::profiles::playlist_fragments::SelfMember AS self), 0) AS yours,
           (SELECT COUNT(*) FROM playlist_entries AS counted
            WHERE counted.playlist_id = pl.id) AS track_count,
           (SELECT COALESCE(SUM(timed.duration_ms), 0)
            FROM playlist_entries AS played
            JOIN @bae_records::records::spread_fragments::TrackRow AS timed
              ON timed.track_id = played.track_id
            WHERE played.playlist_id = pl.id) AS total_duration_ms,
           (SELECT json_group_array(json_object(
                       'release_id', first.release_id, 'version', first.version)
                       ORDER BY first.first_position)
            FROM (SELECT held.release_id, cover.version,
                         MIN(entry.position) AS first_position
                  FROM playlist_entries AS entry
                  JOIN @bae_records::records::spread_fragments::TrackRow AS held
                    ON held.track_id = entry.track_id
                  LEFT JOIN @bae_records::records::files::CoverVersion AS cover
                         ON cover.id = held.release_id
                  WHERE entry.playlist_id = pl.id
                  GROUP BY held.release_id
                  ORDER BY first_position
                  LIMIT 4) AS first) AS covers
    FROM playlists AS pl
    JOIN @crate::profiles::fragments::ProfileRow AS owner ON owner.id = pl.profile_id
"#
);

// The entries of the playlist `playlist` as its page lists them, one row each,
// with its track, the track's album, its release's cover, its number from 1,
// and whether an entry comes before it and after it.
// `playlist_entries_position` serves the lookup and the numbering's order.
coven::fragment!(
    PagedEntries(playlist: Option<String>) {
        position_id: String,
        number: u64,
        can_move_up: bool,
        can_move_down: bool,
    },
    r#"
    SELECT listed.position_id, listed.number, listed.can_move_up, listed.can_move_down,
           listed_track.*
    FROM (SELECT entry.position_id, entry.track_id,
                 ROW_NUMBER() OVER entries AS number,
                 LAG(entry.position_id) OVER entries IS NOT NULL AS can_move_up,
                 LEAD(entry.position_id) OVER entries IS NOT NULL AS can_move_down
          FROM playlist_entries AS entry
          WHERE entry.playlist_id = :playlist
          WINDOW entries AS (ORDER BY entry.position)) AS listed
    JOIN @bae_records::records::track_display::ListedTracks(
        stars: @crate::profiles::fragments::OwnTrackStars) AS listed_track
      ON listed_track.listed_track_id = listed.track_id
"#
);

// How many playlists the library holds.
coven::fragment!(
    PlaylistCount { total: u64 },
    r#"
    SELECT COUNT(*) AS total FROM playlists AS counted
"#
);

// How many of the playlists the library holds the person using this device
// made.
coven::fragment!(
    OwnPlaylistCount { total: u64 },
    r#"
    SELECT COUNT(*) AS total
    FROM playlists AS counted
    WHERE counted.profile_id = (SELECT self.own_member
                                FROM @crate::profiles::playlist_fragments::SelfMember AS self)
"#
);

impl PlaylistCount {
    /// How many playlists the library holds.
    pub fn total(&self) -> u64 {
        self.total
    }
}

impl OwnPlaylistCount {
    /// How many playlists the person made.
    pub fn total(&self) -> u64 {
        self.total
    }
}

// The tracks of the playlist `playlist`'s entries, each with its entry's place
// in the playlist. A track in two entries is in two rows.
// `playlist_entries_position` serves the lookup and the order.
coven::fragment!(
    PlaylistEntryTracks(playlist: Option<String>) { track_id: String, position: i64 },
    r#"
    SELECT entry.track_id, entry.position
    FROM playlist_entries AS entry
    WHERE entry.playlist_id = :playlist
"#
);

// Whether the person using this device has a profile, which a playlist needs
// to have an owner.
coven::fragment!(
    OwnProfileExists { has_profile: bool },
    r#"
    SELECT COUNT(*) > 0 AS has_profile
    FROM coven_members AS viewing
    JOIN profiles AS profiled ON profiled.id = viewing.member
    WHERE viewing.is_self AND NOT viewing.removed
"#
);

impl OwnProfileExists {
    /// Whether the person has a profile.
    pub fn has_profile(&self) -> bool {
        self.has_profile
    }
}

impl ListedPlaylist {
    /// The playlist as its views list it.
    pub fn into_summary(self) -> Result<PlaylistSummary, DbError> {
        let owner = self.owner.into_profile();
        let mut covers =
            self.covers.into_iter().map(|cover| cover_ref(&cover.release_id, cover.version));
        let cover = match <[_; COVER_GRID]>::try_from(covers.by_ref().collect::<Vec<_>>()) {
            Ok(grid) => PlaylistCover::Grid(grid),
            Err(fewer) => PlaylistCover::Single(fewer.into_iter().next().flatten()),
        };
        Ok(PlaylistSummary {
            id: stored_uuid("a playlist's id", &self.playlist_id)?,
            name: self.playlist_name,
            sharing: Sharing::of_audience(self.audience),
            owner: MemberRef {
                member: owner.id,
                name: owner.name,
                avatar_version: owner.avatar.map(|avatar| avatar.version),
            },
            yours: self.yours,
            track_count: CountLabel {
                key: "core.library.track_count".to_string(),
                count: self.track_count,
            },
            total_duration_ms: self.total_duration_ms,
            cover,
        })
    }
}

impl PagedEntries {
    /// The entry as the playlist's page lists it, its track's rating shown
    /// under `system`, the library's rating system for tracks.
    pub fn into_row(self, system: RatingSystem) -> Result<PlaylistEntryRow, DbError> {
        Ok(PlaylistEntryRow {
            position_id: stored_uuid("a playlist entry's id", &self.position_id)?,
            track: ListedTrack::of(self.listed_track.into_document(), system)?,
            number: self.number,
            can_move_up: self.can_move_up,
            can_move_down: self.can_move_down,
        })
    }
}
