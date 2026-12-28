//! The order of a playlist's entries, and the keys a change gives the entries it
//! moves or adds, so that it writes no other entry.
//!
//! Each entry has a position key, a text that sorts byte by byte, with another
//! key between any two that differ (David Greenspan's fractional indexing). A
//! playlist's order is its entries by key, and entries with equal keys by
//! position id: `(position, position_id)`, the columns of the index
//! `playlist_entries_position` after the playlist.
//! [`OrderedPlaylistEntries`](super::playlist_fragments::OrderedPlaylistEntries)
//! numbers a playlist's entries in that order. The statements that walk the
//! index instead order by the same pair: the listing of one playlist's
//! entries, the walk for its covers, and the seeks here for an entry's
//! neighbours.

use crate::collections::BesideEntry;
use bae_store::{DbError, WriteContext, WriteStatements};
use jittered_fractional_indexing::{generate_n_keys_between, Options};

// The entry `entry`; no row when the playlist holds no such entry.
coven::read!(
    EntryAt(playlist: String, entry: String),
    r#"
    SELECT held.position_id, held.position
    FROM playlist_entries AS held
    WHERE held.playlist_id = :playlist AND held.position_id = :entry
"#
);

// The playlist's first entry; no row when it has none.
coven::read!(
    FirstEntry(playlist: String),
    r#"
    SELECT held.position_id, held.position
    FROM playlist_entries AS held
    WHERE held.playlist_id = :playlist
    ORDER BY held.position, held.position_id
    LIMIT 1
"#
);

// The playlist's last entry; no row when it has none.
coven::read!(
    LastEntry(playlist: String),
    r#"
    SELECT held.position_id, held.position
    FROM playlist_entries AS held
    WHERE held.playlist_id = :playlist
    ORDER BY held.position DESC, held.position_id DESC
    LIMIT 1
"#
);

// The entry just after the entry `entry`, passing over `moved`.
coven::read!(
    EntryAfter(playlist: String, entry: String, moved: Option<String>),
    r#"
    SELECT later.position_id, later.position
    FROM playlist_entries AS own
    JOIN playlist_entries AS later
      ON later.playlist_id = own.playlist_id
     AND (later.position, later.position_id) > (own.position, own.position_id)
    WHERE own.playlist_id = :playlist AND own.position_id = :entry
      AND later.position_id IS NOT :moved
    ORDER BY later.position, later.position_id
    LIMIT 1
"#
);

// The entry just before the entry `entry`, passing over `moved`.
coven::read!(
    EntryBefore(playlist: String, entry: String, moved: Option<String>),
    r#"
    SELECT earlier.position_id, earlier.position
    FROM playlist_entries AS own
    JOIN playlist_entries AS earlier
      ON earlier.playlist_id = own.playlist_id
     AND (earlier.position, earlier.position_id) < (own.position, own.position_id)
    WHERE own.playlist_id = :playlist AND own.position_id = :entry
      AND earlier.position_id IS NOT :moved
    ORDER BY earlier.position DESC, earlier.position_id DESC
    LIMIT 1
"#
);

coven::write!(
    InsertPlaylistEntry(playlist: &'p str, entry: &'p str, track: &'p str, key: &'p str),
    r#"
    INSERT INTO playlist_entries (playlist_id, position_id, track_id, position)
    VALUES (:playlist, :entry, :track, :key)
"#
);

// One entry's position key.
coven::write!(
    SetEntryKey(playlist: &'p str, entry: &'p str, key: &'p str),
    r#"
    UPDATE playlist_entries SET position = :key
    WHERE playlist_id = :playlist AND position_id = :entry
"#
);

/// An entry of a playlist and its position key.
pub(super) struct KeyedEntry {
    pub(super) entry: String,
    key: String,
}

/// A place between two entries that are next to each other in the order: no
/// entry `before` it at the playlist's start, none `after` it at its end, and
/// neither in an empty playlist.
#[derive(Default)]
pub(super) struct Gap {
    before: Option<KeyedEntry>,
    after: Option<KeyedEntry>,
}

/// One playlist's order as one write sees it. `moved` is the entry that the
/// write moves, which is no neighbour of any place.
pub(super) struct PlaylistOrder<'a, 'ctx> {
    sql: &'a WriteContext<'ctx>,
    playlist: String,
    moved: Option<String>,
}

/// The [`KeyedEntry`] of the row, if any, that each of these reads returns.
macro_rules! keyed {
    ($sql:expr, $statement:expr) => {
        bae_store::statement_optional($sql, &$statement)?
            .map(|row| KeyedEntry { entry: row.position_id, key: row.position })
    };
}

impl<'a, 'ctx> PlaylistOrder<'a, 'ctx> {
    pub(super) fn new(
        sql: &'a WriteContext<'ctx>,
        playlist: uuid::Uuid,
        moved: Option<uuid::Uuid>,
    ) -> Self {
        let moved = moved.map(|moved| moved.to_string());
        Self { sql, playlist: playlist.to_string(), moved }
    }

    pub(super) fn entry(&self, entry: uuid::Uuid) -> Result<Option<KeyedEntry>, DbError> {
        let statement = EntryAtParams { playlist: self.playlist.clone(), entry: entry.to_string() };
        Ok(keyed!(self.sql, statement))
    }

    pub(super) fn after(&self, entry: &KeyedEntry) -> Result<Option<KeyedEntry>, DbError> {
        let statement = EntryAfterParams {
            playlist: self.playlist.clone(),
            entry: entry.entry.clone(),
            moved: self.moved.clone(),
        };
        Ok(keyed!(self.sql, statement))
    }

    pub(super) fn before(&self, entry: &KeyedEntry) -> Result<Option<KeyedEntry>, DbError> {
        let statement = EntryBeforeParams {
            playlist: self.playlist.clone(),
            entry: entry.entry.clone(),
            moved: self.moved.clone(),
        };
        Ok(keyed!(self.sql, statement))
    }

    /// The place before the playlist's first entry, for an insert.
    pub(super) fn start(&self) -> Result<Gap, DbError> {
        let statement = FirstEntryParams { playlist: self.playlist.clone() };
        Ok(Gap { before: None, after: keyed!(self.sql, statement) })
    }

    /// The place after the playlist's last entry, for an append.
    pub(super) fn end(&self) -> Result<Gap, DbError> {
        let statement = LastEntryParams { playlist: self.playlist.clone() };
        Ok(Gap { before: keyed!(self.sql, statement), after: None })
    }

    pub(super) fn gap_before(&self, entry: KeyedEntry) -> Result<Gap, DbError> {
        Ok(Gap { before: self.before(&entry)?, after: Some(entry) })
    }

    pub(super) fn gap_after(&self, entry: KeyedEntry) -> Result<Gap, DbError> {
        Ok(Gap { after: self.after(&entry)?, before: Some(entry) })
    }

    /// The place that `beside` names; none when the playlist holds no such
    /// entry, or it is the entry that moves.
    pub(super) fn beside(&self, beside: BesideEntry) -> Result<Option<Gap>, DbError> {
        let (BesideEntry::Before(named) | BesideEntry::After(named)) = beside;
        if self.moved.as_deref() == Some(named.to_string().as_str()) {
            return Ok(None);
        }
        let Some(entry) = self.entry(named)? else {
            return Ok(None);
        };
        let gap = match beside {
            BesideEntry::Before(_) => self.gap_before(entry)?,
            BesideEntry::After(_) => self.gap_after(entry)?,
        };
        Ok(Some(gap))
    }

    /// Add an entry at `gap` for each of `tracks`, in their order, with the
    /// position ids at the start of `positions`.
    pub(super) fn add(
        &self,
        gap: Gap,
        positions: &[uuid::Uuid],
        tracks: &[String],
    ) -> Result<(), DbError> {
        let keys = self.keys_in(gap, tracks.len())?;
        for ((position, track), key) in positions.iter().zip(tracks).zip(&keys) {
            self.sql.run(&InsertPlaylistEntryParams {
                playlist: &self.playlist,
                entry: &position.to_string(),
                track,
                key,
            })?;
        }
        Ok(())
    }

    /// `count` keys, in order, for entries put at `gap`.
    ///
    /// No key is between two equal ones. When the entries around the gap have
    /// equal keys, this also gives new keys, after the ones it returns, to the
    /// entries after the gap that have that key, and writes them.
    pub(super) fn keys_in(&self, gap: Gap, count: usize) -> Result<Vec<String>, DbError> {
        let lower = gap.before.map(|before| before.key);
        let mut tied = Vec::new();
        let mut upper = gap.after;
        while let Some(entry) = upper.take_if(|after| Some(&after.key) == lower.as_ref()) {
            upper = self.after(&entry)?;
            tied.push(entry);
        }
        let upper = upper.map(|after| after.key);
        let mut keys = keys_between(lower.as_deref(), upper.as_deref(), count + tied.len())?;
        for (entry, key) in tied.iter().zip(keys.split_off(count)) {
            self.set_key(&entry.entry, &key)?;
        }
        Ok(keys)
    }

    /// Give the entry `entry` the position key `key`.
    pub(super) fn set_key(&self, entry: &str, key: &str) -> Result<(), DbError> {
        self.sql.run(&SetEntryKeyParams { playlist: &self.playlist, entry, key })?;
        Ok(())
    }
}

/// `count` keys in order, above `lower` and below `upper`; none bounds that
/// side. Fails on a stored key that is not one of these keys.
fn keys_between(
    lower: Option<&str>,
    upper: Option<&str>,
    count: usize,
) -> Result<Vec<String>, DbError> {
    // The crate adds random bits to each key unless it is told to add none.
    let options = Options { jitter_bits: 0, ..Options::default() };
    generate_n_keys_between(lower, upper, count, options)
        .map_err(|error| DbError::unreadable("playlist_entries.position", error))
}

#[cfg(test)]
#[path = "entry_order_tests.rs"]
mod tests;
