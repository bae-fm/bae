//! The person's originals that this computer, which keeps the library, can't
//! read, as `unavailable_original` holds them while the library is open.

use bae_store::DbError;

#[cfg(desktop)]
pub use recorded::UnavailableOriginalRows;

/// A release's files whose originals the computer that keeps the library can't
/// read. Its other devices and its own player get no audio from them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UnavailableOriginals {
    /// What is wrong with the first of them, in the order of their names.
    pub problem: coven::OriginalProblem,
    /// That file's name.
    pub file_name: String,
    /// How many of the release's files have the same problem.
    pub files: u32,
}

// Each release file whose original this computer, which keeps the library,
// can't read.
coven::fragment!(
    UnavailableReleaseFile complete,
    r#"
    SELECT file.release_id, file.file_id, file.original_filename, unavailable.problem
    FROM unavailable_original AS unavailable
    JOIN @crate::records::spread_fragments::ReleaseFileRow AS file
        ON file.stored_file = unavailable.file
"#
);

// Each release with a file whose original this computer can't read: one row
// per release. It starts from the files that can't be read, which are few.
coven::fragment!(
    UnavailableRelease complete,
    r#"
    SELECT DISTINCT file.release_id
    FROM unavailable_original AS unavailable
    CROSS JOIN @crate::records::spread_fragments::ReleaseFileRow AS file
        ON file.stored_file = unavailable.file
"#
);

/// The release's files whose originals this computer can't read, from the
/// `unavailable` text of its storage row
/// ([`ReleaseStorage`](crate::release_storage::ReleaseStorage)).
pub(crate) fn unavailable_of_json(json: &str) -> Result<Option<UnavailableOriginals>, DbError> {
    const COLUMN: &str = "a release's unavailable originals";
    let read: Option<(String, String, u32)> = serde_json::from_str(json)
        .map_err(|error| DbError::unreadable_json(COLUMN, json, error))?;
    read.map(|(problem, file_name, files)| {
        let problem = bae_store::original_problem::named(COLUMN, &problem)?;
        Ok(UnavailableOriginals { problem, file_name, files })
    })
    .transpose()
}

#[cfg(desktop)]
mod recorded {
    use std::collections::BTreeMap;

    use bae_store::{DbError, Store};
    use coven::{FileId, OriginalProblem, UnavailableOriginal};
    use rusqlite::types::Value;

    /// The host table that holds the files.
    const TABLE: &str = "unavailable_original";

    /// Keeps `unavailable_original` at what coven finds. Each open library has
    /// one.
    pub struct UnavailableOriginalRows {
        store: Store,
        /// The rows the table has.
        recorded: BTreeMap<FileId, OriginalProblem>,
    }

    impl UnavailableOriginalRows {
        /// The rows of `store`, whose library just opened.
        pub fn new(store: Store) -> Self {
            Self { store, recorded: BTreeMap::new() }
        }

        /// Make the table's rows say `found`, which coven found last.
        pub async fn record(&mut self, found: &[UnavailableOriginal]) -> Result<(), DbError> {
            let now: BTreeMap<FileId, OriginalProblem> = found
                .iter()
                .flat_map(|original| original.files.iter().map(|file| (*file, original.problem)))
                .collect();
            if now == self.recorded {
                return Ok(());
            }
            let gone: Vec<Value> = self
                .recorded
                .keys()
                .filter(|file| !now.contains_key(file))
                .map(|file| Value::Text(file.to_string()))
                .collect();
            let rows: Vec<Vec<Value>> = now
                .iter()
                .filter(|(file, problem)| self.recorded.get(file) != Some(problem))
                .map(|(file, problem)| {
                    vec![
                        Value::Text(file.to_string()),
                        Value::Text(bae_store::original_problem::name(*problem).to_owned()),
                    ]
                })
                .collect();
            self.store
                .change_host_tables(move |tables| {
                    for file in gone {
                        tables.delete(TABLE, &[file]);
                    }
                    for row in rows {
                        tables.put(TABLE, row);
                    }
                })
                .await?;
            self.recorded = now;
            Ok(())
        }
    }
}
