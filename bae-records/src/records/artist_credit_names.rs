//! An artist's other printed names (`artist_credits`): what links settle on
//! when a credit prints one, what the artist page lists and edits, and what
//! the artist picker offers under each artist.
//!
//! A credit name is keyed by its artist and its folded name: one printed name
//! of an artist is one row. A link names it by that key; a
//! name the person removes or renames is first unlinked or relinked in the
//! same write, so no link names a key its artist no longer holds.

use super::artist_edits::{ArtistEditError, ArtistEditRefusal};
use super::*;
use crate::credits::{ArtistCreditName, CreditName};
use bae_store::WriteStatements as _;
use bae_util::timestamp::StoredTimestamp as _;
use std::collections::BTreeMap;

/// Why an artist's other printed name could not be added or renamed.
#[derive(Debug, thiserror::Error)]
pub enum CreditNameError {
    /// The artist is not in the library: it was deleted, or merged into
    /// another, after the person opened it. Nothing was written.
    #[error("artist {0} is not in the library")]
    ArtistMissing(String),
    #[error(transparent)]
    Database(#[from] DbError),
}

/// A bug the store's write carried back, which the store reported as it
/// returned; a refusal holds none.
impl bae_util::task_failure::ReportedBug for CreditNameError {
    fn reported_bug(&self) -> Option<&coven::task::Bug> {
        match self {
            Self::Database(error) => error.reported_bug(),
            Self::ArtistMissing(_) => None,
        }
    }
}

/// The credit name a link to `artist_id` stores for `credit`: none where it
/// folds to the artist's own name, else its key, the name added to the
/// artist's `artist_credits` if it is new there. A name already there keeps
/// its spelling. Every link a write makes names an artist the write holds,
/// so a missing one is a bug, which panics in the store's work.
pub(super) fn settle_credit_name(
    conn: &WriteContext<'_>,
    artist_id: &str,
    credit: Option<&CreditName>,
    now: &str,
) -> Result<Option<String>, DbError> {
    let Some(credit) = credit else {
        return Ok(None);
    };
    let own = own_name_key_on(conn, artist_id)?.unwrap_or_else(|| {
        panic!("a link names artist {artist_id}, which the write does not hold")
    });
    settle_credit_name_beside(conn, artist_id, &own, credit, now)
}

coven::write!(
    KeepCreditName(artist_id: &'p str, name_key: &'p str, name: &'p str, created_at: &'p str),
    r#"
    INSERT INTO artist_credits (artist_id, name_key, name, created_at)
    VALUES (:artist_id, :name_key, :name, :created_at)
    ON CONFLICT (artist_id, name_key) DO NOTHING
"#
);

/// [`settle_credit_name`] for an artist whose own name's key is `own`.
pub(super) fn settle_credit_name_beside(
    conn: &WriteContext<'_>,
    artist_id: &str,
    own: &str,
    credit: &CreditName,
    now: &str,
) -> Result<Option<String>, DbError> {
    if own == credit.key {
        return Ok(None);
    }
    conn.run(&KeepCreditNameParams {
        artist_id,
        name_key: &credit.key,
        name: &credit.name,
        created_at: now,
    })?;
    Ok(Some(credit.key.clone()))
}

// The key of the artist `artist`'s own name; no row when the library holds
// no such artist.
coven::read!(
    writer OwnNameKey(artist: String),
    r#"
    SELECT artist.name_key
    FROM artists AS artist
    WHERE artist.id = :artist
"#
);

/// The key of `artist_id`'s own name; `None` when the library holds no such
/// artist.
pub(super) fn own_name_key_on(
    conn: &WriteContext<'_>,
    artist_id: &str,
) -> Result<Option<String>, DbError> {
    let statement = OwnNameKeyParams { artist: artist_id.to_owned() };
    Ok(bae_store::statement_optional(conn, &statement)?.map(|row| row.name_key))
}

coven::write!(
    RelinkAlbumArtistsCreditNames(artist_id: &'p str, moves: &'p str),
    r#"
    UPDATE album_artists
    SET credit_key = (SELECT moved.value FROM json_each(:moves) AS moved
                      WHERE moved.key = album_artists.credit_key)
    WHERE artist_id = :artist_id
      AND credit_key IN (SELECT moved.key FROM json_each(:moves) AS moved)
"#
);

coven::write!(
    RelinkTrackArtistsCreditNames(artist_id: &'p str, moves: &'p str),
    r#"
    UPDATE track_artists
    SET credit_key = (SELECT moved.value FROM json_each(:moves) AS moved
                      WHERE moved.key = track_artists.credit_key)
    WHERE artist_id = :artist_id
      AND credit_key IN (SELECT moved.key FROM json_each(:moves) AS moved)
"#
);

coven::write!(
    RelinkReleaseArtistRolesCreditNames(artist_id: &'p str, moves: &'p str),
    r#"
    UPDATE release_artist_roles
    SET credit_key = (SELECT moved.value FROM json_each(:moves) AS moved
                      WHERE moved.key = release_artist_roles.credit_key)
    WHERE artist_id = :artist_id
      AND credit_key IN (SELECT moved.key FROM json_each(:moves) AS moved)
"#
);

coven::write!(
    RelinkTrackArtistRolesCreditNames(artist_id: &'p str, moves: &'p str),
    r#"
    UPDATE track_artist_roles
    SET credit_key = (SELECT moved.value FROM json_each(:moves) AS moved
                      WHERE moved.key = track_artist_roles.credit_key)
    WHERE artist_id = :artist_id
      AND credit_key IN (SELECT moved.key FROM json_each(:moves) AS moved)
"#
);

coven::write!(
    RelinkWorkArtistsCreditNames(artist_id: &'p str, moves: &'p str),
    r#"
    UPDATE work_artists
    SET credit_key = (SELECT moved.value FROM json_each(:moves) AS moved
                      WHERE moved.key = work_artists.credit_key)
    WHERE artist_id = :artist_id
      AND credit_key IN (SELECT moved.key FROM json_each(:moves) AS moved)
"#
);

/// Point every link naming one of `artist_id`'s credit names in `moves` at
/// the name `moves` gives its key (`None`: the artist's own name), all at
/// once, so two names can trade places.
fn relink_credit_names(
    conn: &WriteContext<'_>,
    artist_id: &str,
    moves: &BTreeMap<&str, Option<&str>>,
) -> Result<(), DbError> {
    if moves.is_empty() {
        return Ok(());
    }
    let moves = serde_json::to_string(moves).expect("a map of strings is JSON");
    let moves = moves.as_str();
    conn.run(&RelinkAlbumArtistsCreditNamesParams { artist_id, moves })?;
    conn.run(&RelinkTrackArtistsCreditNamesParams { artist_id, moves })?;
    conn.run(&RelinkReleaseArtistRolesCreditNamesParams { artist_id, moves })?;
    conn.run(&RelinkTrackArtistRolesCreditNamesParams { artist_id, moves })?;
    conn.run(&RelinkWorkArtistsCreditNamesParams { artist_id, moves })?;
    Ok(())
}

coven::write!(
    SpellCreditName(artist_id: &'p str, name_key: &'p str, name: &'p str, created_at: &'p str),
    r#"
    INSERT INTO artist_credits (artist_id, name_key, name, created_at)
    VALUES (:artist_id, :name_key, :name, :created_at)
    ON CONFLICT (artist_id, name_key) DO UPDATE SET name = excluded.name
"#
);

coven::write!(
    DeleteCreditName(artist_id: &'p str, name_key: &'p str),
    "DELETE FROM artist_credits WHERE artist_id = :artist_id AND name_key = :name_key"
);

/// Change the credit names of `artist_id`, whose person's own name's key is
/// `own`, each by its key in `changes`: renamed to a name, or removed
/// (`None`). The changes apply together. A renamed name's links follow it. A
/// new spelling of the same folded name rewrites the name; a name another of
/// the artist's names already is, and keeps being, joins that one; the
/// person's own name leaves the links printing it. A removed name's links
/// print the artist's own name.
fn change_credit_names_on(
    conn: &WriteContext<'_>,
    artist_id: &str,
    own: &str,
    changes: &BTreeMap<&str, Option<&CreditName>>,
    now: &str,
) -> Result<(), DbError> {
    // The name each change leaves its credits printing, `None` for the
    // artist's own.
    let printed: BTreeMap<&str, Option<&CreditName>> =
        changes.iter().map(|(key, change)| (*key, change.filter(|name| name.key != own))).collect();
    for name in printed.values().copied().flatten() {
        let (name_key, spelled) = (name.key.as_str(), name.name.as_str());
        // A name this change takes away gets the spelling that comes to it.
        if changes.contains_key(name_key) {
            conn.run(&SpellCreditNameParams {
                artist_id,
                name_key,
                name: spelled,
                created_at: now,
            })?;
        } else {
            conn.run(&KeepCreditNameParams {
                artist_id,
                name_key,
                name: spelled,
                created_at: now,
            })?;
        }
    }
    let moves = printed
        .iter()
        .map(|(key, name)| (*key, name.map(|name| name.key.as_str())))
        .filter(|(key, to)| *to != Some(*key))
        .collect();
    relink_credit_names(conn, artist_id, &moves)?;
    for key in printed.keys() {
        if !printed.values().copied().flatten().any(|name| name.key == *key) {
            conn.run(&DeleteCreditNameParams { artist_id, name_key: key })?;
        }
    }
    Ok(())
}

// The artists shown as `shown` that hold a printed name keyed `key`, the
// artist itself and the artists merged into it, each with its spelling: the
// artist's own row first.
coven::read!(
    writer HoldersOfCreditName(shown: String, key: String) { artist_id: String, name: String },
    r#"
    SELECT credit_name.artist_id, credit_name.name
    FROM artist_shown_as AS shown
    JOIN artist_credits AS credit_name ON credit_name.artist_id = shown.artist_id
    WHERE shown.shown_artist_id = :shown AND credit_name.name_key = :key
    ORDER BY credit_name.artist_id <> :shown, credit_name.artist_id
"#
);

/// The holders of the printed name `key` of the person `shown`.
fn holders_of_credit_name_on(
    conn: &WriteContext<'_>,
    shown: &str,
    key: &str,
) -> Result<Vec<HoldersOfCreditNameRow>, DbError> {
    Ok(bae_store::statement_rows(
        conn,
        &HoldersOfCreditNameParams { shown: shown.to_owned(), key: key.to_owned() },
    )?)
}

/// Change the printed names of the person `shown`, whose own name's key is
/// `own`, each by its key in `changes`: renamed to a name, or removed
/// (`None`), as [`change_credit_names_on`] changes the names of each artist
/// holding one: `shown` itself or an artist merged into it. A key the person
/// has no name under is refused.
pub(super) fn change_person_credit_names_on(
    conn: &WriteContext<'_>,
    shown: &str,
    own: &str,
    changes: &BTreeMap<String, Option<CreditName>>,
    now: &str,
) -> Result<(), ArtistEditError> {
    let mut held: BTreeMap<String, Vec<(&str, Option<CreditName>)>> = BTreeMap::new();
    for (key, change) in changes {
        let holders = holders_of_credit_name_on(conn, shown, key)?;
        if holders.is_empty() {
            return Err(WriteError::Refused(ArtistEditRefusal::OtherNameMissing {
                artist: shown.to_owned(),
                key: key.clone(),
            }));
        }
        let change = match change {
            // A name the person keeps being known by joins as it is spelled.
            Some(name) if !changes.contains_key(&name.key) => {
                let spelled = holders_of_credit_name_on(conn, shown, &name.key)?
                    .into_iter()
                    .next()
                    .map_or_else(|| name.name.clone(), |holder| holder.name);
                Some(CreditName { key: name.key.clone(), name: spelled })
            }
            change => change.clone(),
        };
        for holder in holders {
            held.entry(holder.artist_id).or_default().push((key.as_str(), change.clone()));
        }
    }
    for (artist_id, changes) in &held {
        let changes = changes.iter().map(|(key, change)| (*key, change.as_ref())).collect();
        change_credit_names_on(conn, artist_id, own, &changes, now)?;
    }
    Ok(())
}

/// Give the person `shown`, whose own name's key is `own`, the printed name
/// `name`. A name that folds to their own, or to one they or an artist merged
/// into them already holds, adds nothing.
pub(super) fn add_person_credit_name_on(
    conn: &WriteContext<'_>,
    shown: &str,
    own: &str,
    name: &CreditName,
    now: &str,
) -> Result<(), DbError> {
    if holders_of_credit_name_on(conn, shown, &name.key)?.is_empty() {
        settle_credit_name_beside(conn, shown, own, name, now)?;
    }
    Ok(())
}

/// Remove the printed names keyed `own`, the own name of the artist `shown`,
/// from it and from the artists merged into it, after a write gave `shown`
/// that name: a name that folds to the artist's own is no other name, so the
/// links printing it link none and print the artist's own name.
pub(super) fn drop_credit_names_of_own_name(
    conn: &WriteContext<'_>,
    shown: &str,
    own: &str,
) -> Result<(), DbError> {
    for holder in holders_of_credit_name_on(conn, shown, own)? {
        remove_credit_name_on(conn, &holder.artist_id, own)?;
    }
    Ok(())
}

// The other printed names of the artist the parent row shows as, those of the
// artists merged into it among them, in name order in the device's language,
// ties going by key, as a JSON array. A name several of them hold is one name,
// as the artist's own row spells it, else the row of the smallest id among
// them.
coven::fragment!(
    OtherNames on artists {
        struct OtherName { artist_id: String, key: String, name: String }
        names: json<Vec<OtherName>>,
    },
    r#"
    SELECT json_group_array(json_object('artist_id', credit_name.artist_id,
                                        'key', credit_name.name_key,
                                        'name', credit_name.name)
                            ORDER BY bae_name_key(credit_name.name, (
                                SELECT sort.language
                                FROM @crate::records::name_sort::NameSortLanguage AS sort)),
                                     credit_name.name_key) AS names
    FROM artist_shown_as AS shown
    JOIN artist_credits AS credit_name ON credit_name.artist_id = shown.artist_id
    WHERE shown.shown_artist_id = @parent.id
      AND NOT EXISTS (
          SELECT 1
          FROM artist_shown_as AS earlier_shown
          JOIN artist_credits AS earlier ON earlier.artist_id = earlier_shown.artist_id
          WHERE earlier_shown.shown_artist_id = @parent.id
            AND earlier.name_key = credit_name.name_key
            AND (earlier.artist_id <> @parent.id, earlier.artist_id)
              < (credit_name.artist_id <> @parent.id, credit_name.artist_id))
"#
);

// Each artist's other printed names ([`OtherNames`]) and how many they are, as
// the artist's page lists them.
coven::fragment!(
    ArtistOtherNames { name_count: u64 },
    r#"
    SELECT artist.id AS names_artist_id,
           @crate::records::artist_credit_names::OtherNames(parent: artist) AS other_names,
           json_array_length(
               @crate::records::artist_credit_names::OtherNames(parent: artist)) AS name_count
    FROM artists AS artist
"#
);

impl ArtistOtherNames {
    /// The names, and how many they are.
    pub fn into_names(self) -> (Vec<ArtistCreditName>, u64) {
        let names = self
            .other_names
            .names
            .into_iter()
            .map(|name| ArtistCreditName {
                artist_id: name.artist_id,
                credit: CreditName { key: name.key, name: name.name },
            })
            .collect();
        (names, self.name_count)
    }
}

// [`ArtistOtherNames`] of the artist `artist`, which a test reads.
#[cfg(test)]
coven::read!(
    writer OtherNamesOfArtist(artist: String),
    r#"
    SELECT listed.*
    FROM @crate::records::artist_credit_names::ArtistOtherNames AS listed
    WHERE listed.names_artist_id = :artist
"#
);

/// Rename `artist_id`'s credit name `key` to `renamed`, for an artist whose
/// own name's key is `own`, as [`change_credit_names_on`] renames it.
fn rename_credit_name_beside(
    conn: &WriteContext<'_>,
    artist_id: &str,
    own: &str,
    key: &str,
    renamed: &CreditName,
    now: &str,
) -> Result<(), DbError> {
    change_credit_names_on(conn, artist_id, own, &BTreeMap::from([(key, Some(renamed))]), now)
}

/// Remove `artist_id`'s credit name `key`: its links print the artist's own
/// name from then on.
fn remove_credit_name_on(
    conn: &WriteContext<'_>,
    artist_id: &str,
    key: &str,
) -> Result<(), DbError> {
    relink_credit_names(conn, artist_id, &BTreeMap::from([(key, None)]))?;
    conn.run(&DeleteCreditNameParams { artist_id, name_key: key })?;
    Ok(())
}

impl Records {
    /// Give `artist_id` the other printed name `name`. A name that folds to
    /// the artist's own, or to one it already goes by, adds nothing: the
    /// artist already goes by it. An artist the library no longer holds is
    /// refused.
    pub async fn add_artist_credit_name(
        &self,
        artist_id: &str,
        name: &bae_store::EnteredName,
    ) -> Result<(), CreditNameError> {
        let (artist, name) = (artist_id.to_string(), name.as_str().to_string());
        let now = self.store.now_utc().to_rfc3339();
        let held = self
            .store
            .call_sql(move |sql| {
                let Some(own) = own_name_key_on(&sql, &artist)? else {
                    return Ok(false);
                };
                settle_credit_name_beside(&sql, &artist, &own, &CreditName::of(&name), &now)?;
                Ok(true)
            })
            .await?;
        match held {
            true => Ok(()),
            false => Err(CreditNameError::ArtistMissing(artist_id.to_string())),
        }
    }

    /// Rename `artist_id`'s credit name `key` to `name`, in one write: its
    /// links follow it. A new spelling of the same folded name rewrites the
    /// name; a name another of the artist's names already is joins that one;
    /// the artist's own name leaves the links printing it, and the credit name
    /// goes. An artist the library no longer holds is refused.
    pub async fn rename_artist_credit_name(
        &self,
        artist_id: &str,
        key: &str,
        name: &bae_store::EnteredName,
    ) -> Result<(), CreditNameError> {
        let (artist, key, name) =
            (artist_id.to_string(), key.to_string(), name.as_str().to_string());
        let now = self.store.now_utc().to_rfc3339();
        let held = self
            .store
            .call_sql(move |sql| {
                let Some(own) = own_name_key_on(&sql, &artist)? else {
                    return Ok(false);
                };
                rename_credit_name_beside(&sql, &artist, &own, &key, &CreditName::of(&name), &now)?;
                Ok(true)
            })
            .await?;
        match held {
            true => Ok(()),
            false => Err(CreditNameError::ArtistMissing(artist_id.to_string())),
        }
    }

    /// Remove `artist_id`'s credit name `key`, in one write: its links print
    /// the artist's own name from then on.
    pub async fn remove_artist_credit_name(
        &self,
        artist_id: &str,
        key: &str,
    ) -> Result<(), DbError> {
        let (artist_id, key) = (artist_id.to_string(), key.to_string());
        self.store.call_sql(move |sql| remove_credit_name_on(&sql, &artist_id, &key)).await
    }
}

// How many printed names the artists hold.
#[cfg(test)]
coven::read!(
    writer CreditNameCount { names: i64 },
    "SELECT COUNT(*) AS names FROM artist_credits AS credit_name"
);

// The printed name each work, release role and track role credit names.
#[cfg(test)]
coven::read!(
    writer RoleCreditKeys { place: i64, credit_key: Option<String> },
    r#"
    SELECT 1 AS place, credit.credit_key FROM work_artists AS credit
    UNION ALL
    SELECT 2 AS place, credit.credit_key FROM release_artist_roles AS credit
    UNION ALL
    SELECT 3 AS place, credit.credit_key FROM track_artist_roles AS credit
    ORDER BY place
"#
);

#[cfg(test)]
#[path = "artist_credit_names_tests.rs"]
mod tests;
