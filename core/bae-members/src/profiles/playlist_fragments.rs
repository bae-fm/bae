//! Playlist facts and entry order, and whether the device has a profile.

// The person using this device, as the member whose playlists are their own.
coven::fragment!(
    SelfMember { own_member: sql },
    r#"
    SELECT own.member AS own_member
    FROM coven_members AS own
    WHERE own.is_self AND NOT own.removed
"#
);

// Whether the person using this device made each playlist.
coven::fragment!(
    PlaylistOwnership complete { yours: bool },
    r#"
    SELECT pl.id AS playlist_id,
           COALESCE(pl.profile_id = (SELECT self.own_member
                                    FROM @crate::profiles::playlist_fragments::SelfMember AS self), 0) AS yours
    FROM playlists AS pl
"#
);

// Each playlist's owner, how many entries it has, how long their tracks play, and the covers of
// the first four different releases its entries are on, in entry order. The covers' subquery
// goes from each of those releases to the next entry on another one, so it reads no entry
// after the fourth release's first. A recursive CTE would hide from coven which rows it reads.
coven::fragment!(
    PlaylistFacts complete {
        profile_id: coven::MemberId,
        audience: coven::Audience,
        track_count: u64,
        total_duration_ms: u64,
        struct PlaylistCoverDocument { release_id: String, version: Option<String> }
        covers: json<Vec<PlaylistCoverDocument>>,
    },
    r#"
    SELECT pl.id AS playlist_id, pl.name AS playlist_name, pl.audience, pl.profile_id,
           (SELECT COUNT(*) FROM playlist_entries AS counted
            WHERE counted.playlist_id = pl.id) AS track_count,
           (SELECT COALESCE(SUM(timed.duration_ms), 0)
            FROM playlist_entries AS played
            JOIN @bae_records::records::spread_fragments::TrackRow AS timed
              ON timed.track_id = played.track_id
            WHERE played.playlist_id = pl.id) AS total_duration_ms,
           (SELECT json_group_array(json_object(
                       'release_id', shown.value, 'version', cover.version) ORDER BY shown.key)
            FROM playlist_entries AS first
            CROSS JOIN @bae_records::records::spread_fragments::TrackRow AS first_track
              ON first_track.track_id = first.track_id
            LEFT JOIN playlist_entries AS second
              ON second.playlist_id = pl.id
             AND second.position_id = (
                     SELECT later.position_id
                     FROM playlist_entries AS later
                     CROSS JOIN @bae_records::records::spread_fragments::TrackRow AS held
                       ON held.track_id = later.track_id
                     WHERE later.playlist_id = pl.id AND later.position >= first.position
                       AND held.release_id <> first_track.release_id
                     ORDER BY later.position LIMIT 1)
            LEFT JOIN @bae_records::records::spread_fragments::TrackRow AS second_track
              ON second_track.track_id = second.track_id
            LEFT JOIN playlist_entries AS third
              ON third.playlist_id = pl.id
             AND third.position_id = (
                     SELECT later.position_id
                     FROM playlist_entries AS later
                     CROSS JOIN @bae_records::records::spread_fragments::TrackRow AS held
                       ON held.track_id = later.track_id
                     WHERE later.playlist_id = pl.id AND later.position >= second.position
                       AND held.release_id <> first_track.release_id
                       AND held.release_id <> second_track.release_id
                     ORDER BY later.position LIMIT 1)
            LEFT JOIN @bae_records::records::spread_fragments::TrackRow AS third_track
              ON third_track.track_id = third.track_id
            LEFT JOIN playlist_entries AS fourth
              ON fourth.playlist_id = pl.id
             AND fourth.position_id = (
                     SELECT later.position_id
                     FROM playlist_entries AS later
                     CROSS JOIN @bae_records::records::spread_fragments::TrackRow AS held
                       ON held.track_id = later.track_id
                     WHERE later.playlist_id = pl.id AND later.position >= third.position
                       AND held.release_id <> first_track.release_id
                       AND held.release_id <> second_track.release_id
                       AND held.release_id <> third_track.release_id
                     ORDER BY later.position LIMIT 1)
            LEFT JOIN @bae_records::records::spread_fragments::TrackRow AS fourth_track
              ON fourth_track.track_id = fourth.track_id
            CROSS JOIN json_each(json_array(
                first_track.release_id, second_track.release_id,
                third_track.release_id, fourth_track.release_id)) AS shown
            LEFT JOIN @bae_records::records::files::CoverVersion AS cover
                   ON cover.id = shown.value
            WHERE first.playlist_id = pl.id
              AND first.position_id = (
                      SELECT earliest.position_id
                      FROM playlist_entries AS earliest
                      WHERE earliest.playlist_id = pl.id
                      ORDER BY earliest.position LIMIT 1)
              AND shown.value IS NOT NULL) AS covers
    FROM playlists AS pl
"#
);

impl PlaylistCoverDocument {
    /// The release whose cover the playlist uses and the cover's version.
    pub fn into_parts(self) -> (String, Option<String>) {
        (self.release_id, self.version)
    }
}

// Each entry's track, position id, number from 1, and whether another entry
// comes before or after it. The position index serves the lookup and order.
coven::fragment!(
    OrderedPlaylistEntries complete(playlist: String) {
        position_id: String,
        number: u64,
        can_move_up: bool,
        can_move_down: bool,
    },
    r#"
    SELECT entry.position_id, entry.track_id,
           ROW_NUMBER() OVER entries AS number,
           LAG(entry.position_id) OVER entries IS NOT NULL AS can_move_up,
           LEAD(entry.position_id) OVER entries IS NOT NULL AS can_move_down
    FROM playlist_entries AS entry
    WHERE entry.playlist_id = :playlist
    WINDOW entries AS (ORDER BY entry.position)
"#
);

// The tracks of the playlist `playlist`'s entries, each with its entry's place
// in the playlist. A track in two entries is in two rows.
// `playlist_entries_position` serves the lookup and the order.
coven::fragment!(
    PlaylistEntryTracks complete(playlist: String) { track_id: String, position: i64 },
    r#"
    SELECT entry.track_id, entry.position
    FROM playlist_entries AS entry
    WHERE entry.playlist_id = :playlist
"#
);

// Whether the person using this device has a profile, which a playlist needs
// to have an owner.
coven::fragment!(
    OwnProfileExists complete { has_profile: bool },
    r#"
    SELECT COUNT(*) > 0 AS has_profile
    FROM coven_members AS viewing
    JOIN profiles AS profiled ON profiled.id = viewing.member
    WHERE viewing.is_self AND NOT viewing.removed
"#
);

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    StoredPlaylists { profile_id: coven::MemberId, audience: coven::Audience },
    r#"
    SELECT playlist.playlist_id, playlist.profile_id, playlist.playlist_name, playlist.audience
    FROM @crate::profiles::playlist_fragments::PlaylistFacts AS playlist
"#
);

#[cfg(any(test, feature = "test-utils"))]
impl crate::Profiles {
    /// The playlists the library stores, with their authors and audiences.
    pub async fn playlists_for_test(
        &self,
    ) -> Result<Vec<crate::collections::Playlist>, bae_store::DbError> {
        self.inner
            .store
            .read_rows(StoredPlaylistsParams {})
            .await?
            .into_iter()
            .map(|row| {
                Ok(crate::collections::Playlist {
                    id: super::stored_uuid("a playlist's id", &row.playlist_id)?,
                    member: row.profile_id,
                    name: row.playlist_name,
                    audience: row.audience,
                })
            })
            .collect()
    }
}
