use super::*;
#[cfg(any(test, feature = "test-utils"))]
use crate::collections::Rating;
use crate::collections::{
    BesideEntry, CollectionError, EntryPlace, InsertPlace, Playlist, PlaylistEntry, RatingTarget,
    Stars,
};
use crate::profiles::{Profile, Sharing};
use bae_store::WriteStatements;

coven::write!(
    KeepRating(
        id: &'p str,
        profile: coven::MemberId,
        album: Option<&'p str>,
        track: Option<&'p str>,
        stars: i64,
    ),
    r#"
    INSERT INTO ratings (id, profile_id, album_id, track_id, stars)
    VALUES (:id, :profile, :album, :track, :stars)
    ON CONFLICT (id) DO UPDATE SET stars = excluded.stars
"#
);

coven::write!(DeleteRating(id: &'p str), r#"DELETE FROM ratings WHERE id = :id"#);

coven::write!(
    InsertPlaylist(
        id: &'p str,
        profile: coven::MemberId,
        name: &'p str,
        audience: &'p coven::Audience,
    ),
    r#"
    INSERT INTO playlists (id, profile_id, name, audience)
    VALUES (:id, :profile, :name, :audience)
"#
);

coven::write!(
    SetPlaylist(id: &'p str, name: &'p str, audience: &'p coven::Audience),
    r#"UPDATE playlists SET name = :name, audience = :audience WHERE id = :id"#
);

coven::write!(DeletePlaylist(id: &'p str), r#"DELETE FROM playlists WHERE id = :id"#);

coven::write!(
    InsertPlaylistEntry(playlist: &'p str, entry: &'p str, track: &'p str, position: i64),
    r#"
    INSERT INTO playlist_entries (playlist_id, position_id, track_id, position)
    VALUES (:playlist, :entry, :track, :position)
"#
);

// An entry after the playlist's last one.
coven::write!(
    AppendPlaylistEntry(playlist: &'p str, entry: &'p str, track: &'p str),
    r#"
    INSERT INTO playlist_entries (playlist_id, position_id, track_id, position)
    SELECT :playlist, :entry, :track, COALESCE(MAX(held.position) + 1, 0)
    FROM playlist_entries AS held
    WHERE held.playlist_id = :playlist
"#
);

coven::write!(
    DeletePlaylistEntry(playlist: &'p str, entry: &'p str),
    r#"DELETE FROM playlist_entries WHERE playlist_id = :playlist AND position_id = :entry"#
);

// The entry `entry` at place `to` among the playlist's others, and every entry
// numbered from 0 in that order.
coven::write!(
    MovePlaylistEntry(playlist: &'p str, entry: &'p str, to: i64),
    r#"
    WITH others AS (
        SELECT position_id, ROW_NUMBER() OVER (ORDER BY position) - 1 AS place
        FROM playlist_entries WHERE playlist_id = :playlist AND position_id <> :entry),
    placed AS (
        SELECT position_id, CASE WHEN place >= :to THEN place + 1 ELSE place END AS place
        FROM others
        UNION ALL
        SELECT :entry, MIN(:to, (SELECT COUNT(*) FROM others)))
    UPDATE playlist_entries SET position = placed.place FROM placed
    WHERE playlist_entries.playlist_id = :playlist
      AND playlist_entries.position_id = placed.position_id
"#
);

// The playlist's entries numbered from 0, with `entries` numbers left free
// before the entry now at place `at`.
coven::write!(
    MakeRoomForPlaylistEntries(playlist: &'p str, at: i64, entries: i64),
    r#"
    WITH placed AS (
        SELECT position_id, ROW_NUMBER() OVER (ORDER BY position) - 1 AS place
        FROM playlist_entries WHERE playlist_id = :playlist)
    UPDATE playlist_entries
    SET position = CASE WHEN placed.place >= :at THEN placed.place + :entries
                        ELSE placed.place END
    FROM placed
    WHERE playlist_entries.playlist_id = :playlist
      AND playlist_entries.position_id = placed.position_id
"#
);

impl Profiles {
    pub async fn set_rating(
        &self,
        target: RatingTarget,
        stars: Option<Stars>,
    ) -> Result<(), CollectionError> {
        let (kind, target_id, album, track) = match target {
            RatingTarget::Album(id) => ("album", id.clone(), Some(id), None),
            RatingTarget::Track(id) => ("track", id.clone(), None, Some(id)),
        };
        self.write_as_self(move |sql, profile| {
            let profile = profile.id;
            let id = format!("{profile}:{kind}:{target_id}");
            match stars {
                Some(stars) => {
                    sql.run(&KeepRatingParams {
                        id: &id,
                        profile,
                        album: album.as_deref(),
                        track: track.as_deref(),
                        stars: stars as i64,
                    })?;
                }
                None => {
                    sql.run(&DeleteRatingParams { id: &id })?;
                }
            }
            Ok(Ok(()))
        })
        .await
    }

    /// Turn this person's heart on `target` on or off. A heart is five stars
    /// and no heart is no rating, whatever stars the target held before.
    pub async fn set_hearted(
        &self,
        target: RatingTarget,
        hearted: bool,
    ) -> Result<(), CollectionError> {
        self.set_rating(target, hearted.then_some(Stars::Five)).await
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub async fn ratings(&self) -> Result<Vec<Rating>, DbError> {
        let ratings = self.inner.store.read_rows(EveryRatingParams {}).await?;
        ratings.into_iter().map(EveryRatingRow::into_rating).collect()
    }

    /// One fresh position id from `ids` for each track `tracks` names, the
    /// `positions` of the writes below.
    pub fn minted_positions(
        ids: &coven::IdSourceRef,
        tracks: &bae_records::TrackList,
    ) -> Vec<uuid::Uuid> {
        (0..tracks.track_count()).map(|_| ids.new_id()).collect()
    }

    /// Writes the playlist and an entry for each of `tracks`, in the list's
    /// order at positions 0…n, with the position ids `positions` (one per
    /// track the list names), in one write, so a playlist is never seen, or
    /// left, without the tracks it was made with. A given track the library
    /// lacks fails the write; a picked list makes entries only for the tracks
    /// the library holds.
    /// The caller obtains ids from its injected IdSource, including on
    /// retries.
    pub async fn create_playlist(
        &self,
        id: uuid::Uuid,
        name: &str,
        sharing: Sharing,
        positions: Vec<uuid::Uuid>,
        tracks: bae_records::TrackList,
    ) -> Result<Playlist, CollectionError> {
        let name = bae_store::EnteredName::parse(name)?.into_string();
        self.write_as_self(move |sql, profile| {
            let playlist = Playlist {
                id,
                member: profile.id,
                name,
                audience: sharing.audience(profile.private_circle),
            };
            let id = playlist.id.to_string();
            sql.run(&InsertPlaylistParams {
                id: &id,
                profile: playlist.member,
                name: &playlist.name,
                audience: &playlist.audience,
            })?;
            let track_ids = tracks.ordered_leaving_out_missing_picks(sql)?;
            assert!(positions.len() >= track_ids.len(), "a position id for each entry");
            for (position, (position_id, track_id)) in positions.iter().zip(&track_ids).enumerate()
            {
                sql.run(&InsertPlaylistEntryParams {
                    playlist: &id,
                    entry: &position_id.to_string(),
                    track: track_id,
                    position: position as i64,
                })?;
            }
            Ok(Ok(playlist))
        })
        .await
    }

    /// Sets a playlist's name and who sees it in one write, so no reader ever
    /// sees the playlist with only one of the two changed. edit_playlist
    /// refuses a blank name before it writes anything.
    pub async fn edit_playlist(
        &self,
        id: uuid::Uuid,
        name: &str,
        sharing: Sharing,
    ) -> Result<(), CollectionError> {
        let name = bae_store::EnteredName::parse(name)?.into_string();
        self.change_playlist(id, move |sql, profile| {
            sql.run(&SetPlaylistParams {
                id: &id.to_string(),
                name: &name,
                audience: &sharing.audience(profile.private_circle),
            })?;
            Ok(Ok(()))
        })
        .await
    }

    pub async fn delete_playlist(&self, id: uuid::Uuid) -> Result<(), CollectionError> {
        self.change_playlist(id, move |sql, _| {
            sql.run(&DeletePlaylistParams { id: &id.to_string() })?;
            Ok(Ok(()))
        })
        .await
    }

    pub async fn playlist_entries(&self, id: uuid::Uuid) -> Result<Vec<PlaylistEntry>, DbError> {
        self.inner.store.read(move |sql| entries(&sql, id)).await
    }

    pub async fn append_playlist_entry(
        &self,
        playlist: uuid::Uuid,
        position: uuid::Uuid,
        track: String,
    ) -> Result<(), CollectionError> {
        self.append_playlist_entries(playlist, vec![position], vec![track].into()).await
    }

    /// Adds an entry for each of `tracks` after the playlist's last entry, in
    /// the list's order, with the fresh position ids `positions` (one per
    /// track), in one write. A track the library lacks fails the write.
    pub async fn append_playlist_entries(
        &self,
        playlist: uuid::Uuid,
        positions: Vec<uuid::Uuid>,
        tracks: bae_records::TrackList,
    ) -> Result<(), CollectionError> {
        self.change_playlist(playlist, move |sql, _| {
            let track_ids = tracks.ordered_on(sql, bae_records::TrackReading::Named)?;
            assert_eq!(positions.len(), track_ids.len(), "a playlist entry for each track");
            for (position, track) in positions.iter().zip(&track_ids) {
                sql.run(&AppendPlaylistEntryParams {
                    playlist: &playlist.to_string(),
                    entry: &position.to_string(),
                    track,
                })?;
            }
            Ok(Ok(()))
        })
        .await
    }

    pub async fn remove_playlist_entry(
        &self,
        playlist: uuid::Uuid,
        position: uuid::Uuid,
    ) -> Result<(), CollectionError> {
        self.change_playlist(playlist, move |sql, _| {
            let changed = sql.run(&DeletePlaylistEntryParams {
                playlist: &playlist.to_string(),
                entry: &position.to_string(),
            })?;
            Ok(if changed == 1 { Ok(()) } else { Err(CollectionError::PlaylistEntryGone) })
        })
        .await
    }

    /// Moves the entry `position` to `place` in the playlist, and renumbers
    /// every entry from 0 in the resulting order. Fails with the entry gone
    /// when the playlist holds no such entry, or no entry `place` names.
    pub async fn move_playlist_entry(
        &self,
        playlist: uuid::Uuid,
        position: uuid::Uuid,
        place: EntryPlace,
    ) -> Result<(), CollectionError> {
        self.change_playlist(playlist, move |sql, _| {
            let Some(to) = place_among_others_on(sql, playlist, position, place)? else {
                return Ok(Err(CollectionError::PlaylistEntryGone));
            };
            sql.run(&MovePlaylistEntryParams {
                playlist: &playlist.to_string(),
                entry: &position.to_string(),
                to,
            })?;
            Ok(Ok(()))
        })
        .await
    }

    /// Adds an entry for each of `tracks` at `place` in the playlist, in the
    /// list's order, with the fresh position ids `positions` (one per track),
    /// and renumbers every entry from 0 in the resulting order, in one write.
    /// Fails with the entry gone when `place` is beside an entry the playlist
    /// does not hold; a track the library lacks fails the write.
    pub async fn insert_playlist_entries(
        &self,
        playlist: uuid::Uuid,
        positions: Vec<uuid::Uuid>,
        tracks: bae_records::TrackList,
        place: InsertPlace,
    ) -> Result<(), CollectionError> {
        self.change_playlist(playlist, move |sql, _| {
            let at = match place {
                InsertPlace::Start => Some(0),
                InsertPlace::Beside(beside) => entries_before_on(sql, playlist, beside, None)?,
            };
            let Some(at) = at else {
                return Ok(Err(CollectionError::PlaylistEntryGone));
            };
            let track_ids = tracks.ordered_on(sql, bae_records::TrackReading::Named)?;
            assert_eq!(positions.len(), track_ids.len(), "a playlist entry for each track");
            sql.run(&MakeRoomForPlaylistEntriesParams {
                playlist: &playlist.to_string(),
                at,
                entries: track_ids.len() as i64,
            })?;
            for (offset, (position, track)) in positions.iter().zip(&track_ids).enumerate() {
                sql.run(&InsertPlaylistEntryParams {
                    playlist: &playlist.to_string(),
                    entry: &position.to_string(),
                    track,
                    position: at + offset as i64,
                })?;
            }
            Ok(Ok(()))
        })
        .await
    }

    /// Make `change` to the playlist `id` in one write, which refuses a
    /// playlist the library lacks and one of another person's. `change` is
    /// handed this device's person.
    async fn change_playlist(
        &self,
        id: uuid::Uuid,
        change: impl for<'ctx> FnOnce(
                &WriteContext<'ctx>,
                Profile,
            ) -> Result<Result<(), CollectionError>, DbError>
            + Send
            + 'static,
    ) -> Result<(), CollectionError> {
        self.write_as_self(move |sql, profile| {
            let owner = bae_store::statement_optional(
                sql,
                &PlaylistOwnerParams { playlist: id.to_string() },
            )?
            .map(|row| row.profile_id);
            match owner {
                None => Ok(Err(CollectionError::PlaylistGone)),
                Some(owner) if owner != profile.id.to_string() => {
                    Ok(Err(CollectionError::NotOwner))
                }
                Some(_) => change(sql, profile),
            }
        })
        .await
    }
}

// Every rating the library holds, in the order they were made.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    EveryRating { profile_id: coven::MemberId },
    r#"
    SELECT rating.profile_id, rating.album_id, rating.track_id, rating.stars
    FROM ratings AS rating
    ORDER BY rating.id
"#
);

#[cfg(any(test, feature = "test-utils"))]
impl EveryRatingRow {
    fn into_rating(self) -> Result<Rating, DbError> {
        let target = match (self.album_id, self.track_id) {
            (Some(album), None) => RatingTarget::Album(album),
            (None, Some(track)) => RatingTarget::Track(track),
            targets => return Err(DbError::unreadable("a rating's album and track", targets)),
        };
        let stars = crate::collections::Stars::from_stored(self.stars)
            .ok_or_else(|| DbError::unreadable("ratings.stars", self.stars))?;
        Ok(Rating { member: self.profile_id, target, stars })
    }
}

// One playlist's entries, in order; `playlist_entries_position` serves the
// lookup and the order.
coven::read!(
    EntriesOfPlaylist(playlist: String),
    r#"
    SELECT entry.position_id, entry.track_id
    FROM playlist_entries AS entry
    WHERE entry.playlist_id = :playlist
    ORDER BY entry.position
"#
);

fn entries(sql: &ReadContext<'_>, playlist: uuid::Uuid) -> Result<Vec<PlaylistEntry>, DbError> {
    let statement = EntriesOfPlaylistParams { playlist: playlist.to_string() };
    bae_store::statement_rows(sql, &statement)?
        .into_iter()
        .map(|row| {
            let position_id = stored_uuid("a playlist entry's id", &row.position_id)?;
            Ok(PlaylistEntry { position_id, track_id: row.track_id })
        })
        .collect()
}

#[cfg(test)]
#[path = "collections_tests.rs"]
mod tests;

// The person whose playlist `playlist` is.
coven::read!(
    PlaylistOwner(playlist: String),
    r#"
    SELECT playlist.profile_id
    FROM playlists AS playlist
    WHERE playlist.id = :playlist
"#
);

// How many of the playlist's entries come before the entry `moved`; no row when
// the playlist holds no such entry.
coven::read!(
    EntriesBeforeOwn(playlist: String, moved: String) { before: i64 },
    r#"
    SELECT (SELECT COUNT(*) FROM playlist_entries AS other
            WHERE other.playlist_id = :playlist AND other.position < own.position) AS before
    FROM playlist_entries AS own
    WHERE own.playlist_id = :playlist AND own.position_id = :moved
"#
);

// How many of the playlist's entries, other than `moved`, come before the
// entry `beside`; no row when the playlist holds no entry `beside`, `beside` is
// `moved`, or the playlist holds no `moved`.
coven::read!(
    EntriesBeforeBeside(playlist: String, moved: Option<String>, beside: String) {
        before: i64,
    },
    r#"
    SELECT (SELECT COUNT(*) FROM playlist_entries AS other
            WHERE other.playlist_id = :playlist AND other.position_id IS NOT :moved
              AND other.position < beside.position) AS before
    FROM playlist_entries AS beside
    WHERE beside.playlist_id = :playlist AND beside.position_id = :beside
      AND beside.position_id IS NOT :moved
      AND (:moved IS NULL OR EXISTS (SELECT 1 FROM playlist_entries AS held
                                     WHERE held.playlist_id = :playlist
                                       AND held.position_id = :moved))
"#
);

// [`EntriesBeforeBeside`] counting `beside` too, for a place just after it.
coven::read!(
    EntriesThroughBeside(playlist: String, moved: Option<String>, beside: String) {
        before: i64,
    },
    r#"
    SELECT (SELECT COUNT(*) FROM playlist_entries AS other
            WHERE other.playlist_id = :playlist AND other.position_id IS NOT :moved
              AND other.position <= beside.position) AS before
    FROM playlist_entries AS beside
    WHERE beside.playlist_id = :playlist AND beside.position_id = :beside
      AND beside.position_id IS NOT :moved
      AND (:moved IS NULL OR EXISTS (SELECT 1 FROM playlist_entries AS held
                                     WHERE held.playlist_id = :playlist
                                       AND held.position_id = :moved))
"#
);

/// The place, counted from 0 among the playlist's other entries, that a move
/// of the entry `moved` to `place` puts it at; none when the playlist holds no
/// such entry, or no entry `place` names.
fn place_among_others_on(
    sql: &WriteContext<'_>,
    playlist: uuid::Uuid,
    moved: uuid::Uuid,
    place: EntryPlace,
) -> Result<Option<i64>, DbError> {
    match place {
        EntryPlace::Beside(beside) => entries_before_on(sql, playlist, beside, Some(moved)),
        EntryPlace::Up | EntryPlace::Down => {
            let statement =
                EntriesBeforeOwnParams { playlist: playlist.to_string(), moved: moved.to_string() };
            let own = bae_store::statement_optional(sql, &statement)?.map(|row| row.before);
            Ok(own.map(|own| if place == EntryPlace::Up { (own - 1).max(0) } else { own + 1 }))
        }
    }
}

/// How many of the playlist's entries, other than `moved`, sit before the
/// place `beside` names; none when the playlist holds no entry `beside`
/// names, `beside` names `moved`, or the playlist holds no `moved`.
fn entries_before_on(
    sql: &WriteContext<'_>,
    playlist: uuid::Uuid,
    beside: BesideEntry,
    moved: Option<uuid::Uuid>,
) -> Result<Option<i64>, DbError> {
    let (playlist, moved) = (playlist.to_string(), moved.map(|moved| moved.to_string()));
    // An entry just after `beside` follows every entry up to `beside` itself.
    let before = match beside {
        BesideEntry::Before(entry) => {
            let beside = entry.to_string();
            let statement = EntriesBeforeBesideParams { playlist, moved, beside };
            bae_store::statement_optional(sql, &statement)?.map(|row| row.before)
        }
        BesideEntry::After(entry) => {
            let beside = entry.to_string();
            let statement = EntriesThroughBesideParams { playlist, moved, beside };
            bae_store::statement_optional(sql, &statement)?.map(|row| row.before)
        }
    };
    Ok(before)
}
