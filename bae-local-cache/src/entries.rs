//! The cache's rows and the folder each kind keeps its entries in: what the
//! two kinds share. A kind's own files, and what its rows say beyond a name,
//! a size and a place in the order, are in `tiles.rs` and `images.rs`.

use std::path::{Path, PathBuf};

use bae_diagnostics::Diagnostics;
use bae_pictures::tiles::Pyramid;
use bae_pictures::CopyFormat;
use bae_store::query::to_i64;
use bae_store::WriteContext;
use bae_store::{DbError, ReadStatements, Store, WriteStatements};
use tracing::warn;

/// A kind of entry in the cache.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// The tiles of one picture, in a folder.
    Tiles,
    /// The answer for one catalog image address, in a file.
    Image,
}

impl Kind {
    /// The name the rows state the kind as.
    pub(crate) const fn stored_name(self) -> &'static str {
        match self {
            Self::Tiles => "tiles",
            Self::Image => "image",
        }
    }

    /// Whether the budget keeps the most recently used entry even when it
    /// alone is past the budget: the picture a viewer opened last stays.
    const fn keeps_newest(self) -> bool {
        matches!(self, Self::Tiles)
    }
}

/// The entries of one kind in one folder on this device, with the kind's
/// budget. The cache writes a file or folder before its row, and deletes a
/// row before its file or folder, so every row names a file or folder that is
/// there. A crash between the two steps leaves one that no row names: it takes
/// space, no read finds it, and a later write of its name or Clear cache
/// replaces or removes it.
pub(crate) struct Entries {
    dir: PathBuf,
    kind: Kind,
    budget: u64,
    store: Store,
    /// Where a panic in the cache's file work is reported.
    diagnostics: Diagnostics,
    /// Held by each change to the files and their rows (a keep, a discard, a
    /// clear) from its first step to its last, so no change runs between
    /// another's file step and its row step.
    changing: tokio::sync::Mutex<()>,
}

coven::write!(
    MarkEntryUsed(kind: &'static str, name: &'p str),
    r#"
    UPDATE cached_entry
    SET used = (SELECT MAX(entry.used) + 1 FROM cached_entry AS entry WHERE entry.kind = :kind)
    WHERE kind = :kind AND name = :name
"#
);

coven::write!(
    KeepEntry(
        kind: &'static str,
        name: &'p str,
        bytes: i64,
        width: Option<u32>,
        height: Option<u32>,
        format: Option<&'static str>,
    ),
    r#"
    INSERT INTO cached_entry (kind, name, bytes, used, width, height, format)
    VALUES (:kind, :name, :bytes,
        (SELECT COALESCE(MAX(entry.used), 0) + 1 FROM cached_entry AS entry
         WHERE entry.kind = :kind),
        :width, :height, :format)
    ON CONFLICT (kind, name) DO UPDATE SET bytes = excluded.bytes, used = excluded.used,
        width = excluded.width, height = excluded.height, format = excluded.format
"#
);

// The least recently used rows of `kind` that don't fit `budget` with the more
// recently used ones, never the most recently used row when `keeps_newest`.
coven::write!(
    DeleteEntriesOverBudget(kind: &'static str, budget: i64, keeps_newest: bool),
    r#"
    DELETE FROM cached_entry WHERE kind = :kind AND name IN (
        SELECT name FROM (
            SELECT entry.name, SUM(entry.bytes) OVER (ORDER BY entry.used DESC) AS held
            FROM cached_entry AS entry WHERE entry.kind = :kind
        ) WHERE held > :budget
    ) AND (NOT :keeps_newest OR used < (
        SELECT MAX(entry.used) FROM cached_entry AS entry WHERE entry.kind = :kind))
    RETURNING name
"#
);

coven::write!(
    DeleteEntry(kind: &'static str, name: &'p str),
    r#"DELETE FROM cached_entry WHERE kind = :kind AND name = :name"#
);

coven::write!(
    DeleteEntriesOfKind(kind: &'static str),
    r#"DELETE FROM cached_entry WHERE kind = :kind"#
);

// The pyramid of a tile folder's picture, from its row.
coven::read!(
    TilePyramid(name: String) { width: Option<u32>, height: Option<u32>, format: Option<String> },
    r#"
    SELECT entry.width, entry.height, entry.format
    FROM cached_entry AS entry
    WHERE entry.kind = 'tiles' AND entry.name = :name
"#
);

/// The pyramid the tile folder `name`'s row states, read in `sql`; none when
/// there is no row.
fn tile_pyramid(sql: &impl ReadStatements, name: String) -> Result<Option<Pyramid>, DbError> {
    bae_store::statement_optional(sql, &TilePyramidParams { name })?
        .map(|row| match (row.width, row.height, row.format) {
            (Some(width), Some(height), Some(format)) => {
                let format = CopyFormat::from_stored_name(&format)
                    .ok_or_else(|| DbError::unreadable("a tile format", &format))?;
                Ok(Pyramid { width, height, format })
            }
            // The table's CHECK refuses a tiles row without them.
            _ => Err(DbError::unreadable("a tile folder's shape", "a row without one")),
        })
        .transpose()
}

/// Whether a lookup of a kept entry marks it as the most recently used.
#[derive(Clone, Copy)]
pub(crate) enum Mark {
    Used,
    Unused,
}

/// An entry the cache keeps, with what its row states beyond its name, size
/// and place in its kind's order.
pub(crate) enum Kept {
    /// A tile folder, with its picture's pyramid: the picture's size upright
    /// and how its tiles are encoded.
    Tiles(Pyramid),
    /// A catalog image's file, whose row states nothing more.
    Image,
}

impl Kept {
    const fn kind(&self) -> Kind {
        match self {
            Self::Tiles(_) => Kind::Tiles,
            Self::Image => Kind::Image,
        }
    }
}

/// Mark the row of `kind`'s `name` as the most recently used; whether there
/// is one.
fn mark_used(sql: &WriteContext<'_>, kind: Kind, name: &str) -> Result<bool, DbError> {
    Ok(sql.run(&MarkEntryUsedParams { kind: kind.stored_name(), name })? > 0)
}

/// Record `kept`, named `name` and of `bytes`, as the most recently used of
/// its kind, then delete the kind's least recently used rows until the rest
/// fit its `budget`, and return the names whose rows it deleted.
fn keep(
    sql: &WriteContext<'_>,
    budget: u64,
    name: &str,
    bytes: u64,
    kept: &Kept,
) -> Result<Vec<String>, DbError> {
    let kind = kept.kind();
    let (width, height, format) = match *kept {
        Kept::Tiles(pyramid) => {
            (Some(pyramid.width), Some(pyramid.height), Some(pyramid.format.stored_name()))
        }
        Kept::Image => (None, None, None),
    };
    sql.run(&KeepEntryParams {
        kind: kind.stored_name(),
        name,
        bytes: to_i64(bytes, "a cached entry's size")?,
        width,
        height,
        format,
    })?;
    let budget = to_i64(budget, "the local cache's budget")?;
    let deleted = sql.returning(&DeleteEntriesOverBudgetParams {
        kind: kind.stored_name(),
        budget,
        keeps_newest: kind.keeps_newest(),
    })?;
    Ok(deleted.into_iter().map(|row| row.name).collect())
}

/// Delete the row of `kind`'s `name`.
fn forget(sql: &WriteContext<'_>, kind: Kind, name: &str) -> Result<(), DbError> {
    sql.run(&DeleteEntryParams { kind: kind.stored_name(), name })?;
    Ok(())
}

impl Entries {
    pub(crate) fn new(
        dir: PathBuf,
        kind: Kind,
        budget: u64,
        store: Store,
        diagnostics: Diagnostics,
    ) -> Self {
        Self { dir, kind, budget, store, diagnostics, changing: tokio::sync::Mutex::new(()) }
    }

    pub(crate) const fn budget(&self) -> u64 {
        self.budget
    }

    /// The kind's folder, for a test to look in.
    #[cfg(test)]
    pub(crate) fn dir(&self) -> &Path {
        &self.dir
    }

    /// Run `work` over the kind's folder on the blocking pool, and report a
    /// panic in it as a failure of `operation`.
    pub(crate) async fn on_disk<T: Send + 'static>(
        &self,
        operation: &'static str,
        work: impl FnOnce(&Path) -> T + Send + 'static,
    ) -> Result<T, coven::task::TaskFailed> {
        let dir = self.dir.clone();
        self.diagnostics.blocking(operation, move || work(&dir)).await
    }

    /// Mark the row of `name` as the most recently used; whether there is
    /// one.
    pub(crate) async fn mark_used(&self, name: &str) -> Result<bool, DbError> {
        let (kind, name) = (self.kind, name.to_string());
        self.store.call(move |sql| mark_used(sql, kind, &name)).await
    }

    /// The pyramid the tile folder `name`'s row states, marked as the most
    /// recently used when `mark` says so; none when there is no row.
    pub(crate) async fn tile_pyramid(
        &self,
        name: &str,
        mark: Mark,
    ) -> Result<Option<Pyramid>, DbError> {
        let name = name.to_string();
        match mark {
            Mark::Used => {
                self.store
                    .call(move |sql| {
                        mark_used(sql, Kind::Tiles, &name)?;
                        tile_pyramid(sql, name)
                    })
                    .await
            }
            Mark::Unused => self.store.read(move |sql| tile_pyramid(&sql, name)).await,
        }
    }

    /// Record `kept`, named `name` and of `bytes`, as the most recently used
    /// of its kind, then delete the kind's least recently used rows until the
    /// rest fit the budget, and return the names whose rows it deleted.
    pub(crate) async fn keep(
        &self,
        name: &str,
        bytes: u64,
        kept: Kept,
    ) -> Result<Vec<String>, DbError> {
        debug_assert_eq!(kept.kind(), self.kind, "an entry kept as another kind");
        let (budget, name) = (self.budget, name.to_string());
        self.store.call(move |sql| keep(sql, budget, &name, bytes, &kept)).await
    }

    /// Delete the row of `name`.
    pub(crate) async fn forget(&self, name: &str) -> Result<(), DbError> {
        let (kind, name) = (self.kind, name.to_string());
        self.store.call(move |sql| forget(sql, kind, &name)).await
    }

    /// Wait for the other changes of this kind to end, and hold the others off
    /// until the guard drops.
    pub(crate) async fn changing(&self) -> tokio::sync::MutexGuard<'_, ()> {
        self.changing.lock().await
    }

    /// Delete every row of the kind, then the folder with every entry in it,
    /// those no row names among them.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: the local cache's own folders, files bae keeps itself, which coven does not own"
    )]
    pub(crate) async fn clear(&self) -> Result<(), DbError> {
        let _changing = self.changing().await;
        let kind = self.kind.stored_name();
        self.store
            .call(move |sql| {
                sql.run(&DeleteEntriesOfKindParams { kind })?;
                Ok(())
            })
            .await?;
        let dir = self.dir.clone();
        self.diagnostics
            .blocking("clear the local cache", move || match std::fs::remove_dir_all(&dir) {
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
                removed => removed,
            })
            .await
            .map_err(std::io::Error::other)??;
        Ok(())
    }

    /// Remove the files or folders of `names`, whose rows are gone. One that
    /// stays only takes space, so the failure is logged.
    #[expect(
        clippy::disallowed_methods,
        reason = "file system: the local cache's own folders, files bae keeps itself, which coven does not own"
    )]
    pub(crate) async fn remove(&self, names: Vec<String>) -> Result<(), coven::task::TaskFailed> {
        let dir = self.dir.clone();
        let kind = self.kind;
        self.diagnostics
            .blocking("remove the local cache's entries", move || {
                for name in names {
                    let path = dir.join(&name);
                    let removed = match kind {
                        Kind::Tiles => std::fs::remove_dir_all(&path),
                        Kind::Image => std::fs::remove_file(&path),
                    };
                    match removed {
                        Ok(()) => {}
                        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                        Err(error) => warn!("Could not remove the cached {name}: {error}"),
                    }
                }
            })
            .await
    }
}

// How many rows the cache holds of `kind`, and the sum of their bytes.
#[cfg(test)]
coven::read!(
    HeldEntries(kind: &'static str) { rows: u64, bytes: u64 },
    r#"
    SELECT COUNT(*) AS rows, COALESCE(SUM(entry.bytes), 0) AS bytes
    FROM cached_entry AS entry WHERE entry.kind = :kind
"#
);

/// How many rows the cache holds of `kind`, and the sum of their bytes.
#[cfg(test)]
pub(crate) async fn held(store: &Store, kind: Kind) -> (u64, u64) {
    let held = store.read_row(HeldEntriesParams { kind: kind.stored_name() }).await.unwrap();
    (held.rows, held.bytes)
}

/// Make the test store refuse to remove a cached image's row.
#[cfg(test)]
pub(crate) async fn refuse_image_removal_for_test(directory: &Path) {
    let directory = directory.to_path_buf();
    bae_util::test_spawn::on_blocking_pool(move || {
        bae_store::test_fixtures::planted_damage::plant_in_library_file(
            &directory,
            "cached_entry",
            "CREATE TRIGGER refuse_image_removal BEFORE DELETE ON cached_entry
             WHEN OLD.kind = 'image'
             BEGIN SELECT RAISE(ABORT, 'the cache cannot remove this row'); END;",
        )
    })
    .await;
}

#[cfg(test)]
#[path = "entries_tests.rs"]
mod tests;
