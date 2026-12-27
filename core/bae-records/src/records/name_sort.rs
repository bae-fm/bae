//! The language this device orders names in: the `name_sort` table
//! (`records/name_sort.sql`), its write, and the fragment a read takes the
//! language from to order a name by.
//!
//! The lists that keep a sort key beside each name write those keys again
//! with their own triggers on `name_sort`, in the write that changes it.

use bae_diagnostics::{error_kind, ErrorFields, TypedError};
use bae_store::DbError;
use bae_store::WriteStatements as _;
use bae_util::name_key::{InvalidLanguage, NameKeys, DATA_VERSION};

/// A language bae cannot order the device's names in.
#[derive(Debug, thiserror::Error)]
pub enum SortLanguageError {
    /// The tag is not a language tag.
    #[error(transparent)]
    Invalid(#[from] InvalidLanguage),
    #[error(transparent)]
    Database(#[from] DbError),
}

impl TypedError for SortLanguageError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, SortLanguageError { Invalid, Database }));
        match self {
            Self::Invalid(error) => error.record(fields),
            Self::Database(error) => error.record(fields),
        }
    }
}

// The language this device orders names in, as the one `name_sort` row holds
// it.
coven::fragment!(
    NameSortLanguage complete,
    r#"
    SELECT sort.language
    FROM name_sort AS sort
"#
);

// The version of the collation data this device's name keys were written
// with, which other domains' tests compare their keys' version to.
#[cfg(any(test, feature = "test-utils"))]
coven::fragment!(
    NameSortDataVersion complete,
    r#"
    SELECT sort.data_version
    FROM name_sort AS sort
"#
);

// The language this device orders names in, and the collation data its keys
// were written with.
coven::read!(
    NameSortState { data_version: u32 },
    r#"
    SELECT sort.language, sort.data_version
    FROM name_sort AS sort
"#
);

coven::write!(
    SetNameSort(language: &'p str, data_version: u32),
    "UPDATE name_sort SET language = :language, data_version = :data_version"
);

#[cfg(any(test, feature = "test-utils"))]
coven::write!(AgeNameKeys(data_version: u32), "UPDATE name_sort SET data_version = :data_version");

impl super::Records {
    /// Order this device's names in the language `tag`: the lists that keep
    /// name keys write every key again in it, in one write that commits whole
    /// or not at all. A device already ordering in `tag` with keys of the
    /// current collation data writes nothing, so this is safe to call at
    /// every start, and to call again after it failed.
    pub async fn set_sort_language(&self, tag: &str) -> Result<(), SortLanguageError> {
        let language = NameKeys::for_language(tag)?.tag().to_string();
        self.store
            .call_bulk(move |sql| {
                let stored = bae_store::statement_row(sql, &NameSortStateParams {})?;
                stored.write_language(sql, &language)
            })
            .await?;
        Ok(())
    }

    /// Write every stored name key again, in the language the device already
    /// orders in, when an earlier build wrote them with other collation data
    /// than this build's. bae calls this as a library opens, before anything
    /// reads or writes it, so no row has a key from different data than the
    /// rest.
    pub async fn settle_name_keys(&self) -> Result<(), DbError> {
        self.store
            .call_bulk(|sql| {
                let stored = bae_store::statement_row(sql, &NameSortStateParams {})?;
                stored.write_language(sql, &stored.language)
            })
            .await
    }

    /// Record that an earlier build wrote the stored name keys with other
    /// collation data than this build's.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn age_name_keys_for_test(&self) -> Result<(), DbError> {
        self.store
            .call_bulk(|sql| {
                sql.run(&AgeNameKeysParams { data_version: DATA_VERSION + 1 })?;
                Ok(())
            })
            .await
    }
}

impl NameSortStateRow {
    /// Write the explicit language and this build's data version when either changed.
    fn write_language(
        &self,
        sql: &bae_store::BulkContext<'_>,
        language: &str,
    ) -> Result<(), DbError> {
        if self.language != language || self.data_version != DATA_VERSION {
            sql.run(&SetNameSortParams { language, data_version: DATA_VERSION })?;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "name_sort_tests.rs"]
mod tests;
