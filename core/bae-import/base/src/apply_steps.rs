//! The network read that an apply of a catalog release waits on. The apply
//! writes the read to its row in `import_catalog_apply_step` while it waits,
//! and the screen that started the apply reads the row.

#[cfg(any(test, feature = "test-utils"))]
use std::sync::Arc;

use bae_catalogs::catalog::Catalog;

/// A network read an apply of a catalog release waits on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CatalogApplyStep {
    /// Reading a release's documents from its catalog.
    ReadingRelease(Catalog),
    /// Fetching the cover the release is read with from the catalog that
    /// offers it.
    FetchingCover(Catalog),
    /// Reading a release while MusicBrainz turns everyone away and keeps one
    /// of the read's calls waiting.
    MusicBrainzBusy,
}

/// The id of one apply of a catalog release that a screen shows: the key of
/// the apply's row. Each apply gets a new one as it starts.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct CatalogApplyId(String);

impl CatalogApplyId {
    /// A new id from `ids`, which no other apply has.
    pub fn new(ids: &dyn coven::IdSource) -> Self {
        Self(ids.new_id().to_string())
    }

    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// Where an apply of a catalog release writes the step it waits on: the
/// apply's row, which holds each step from its start to its end. The apply
/// reads a release or cover the library already holds without a step.
#[derive(Clone)]
pub struct CatalogApplySteps {
    pub written: StepsWritten,
}

/// Where an apply's steps go.
#[derive(Clone)]
pub enum StepsWritten {
    /// Nowhere: nothing reads the apply's steps.
    Unread,
    /// The apply's row, which a screen reads.
    Row(CatalogApplyId),
    /// A test's record of each step as it starts, and `None` as it ends, for
    /// a test of which steps an apply runs.
    #[cfg(any(test, feature = "test-utils"))]
    Recorded(Arc<dyn Fn(Option<CatalogApplyStep>) + Send + Sync>),
}

impl CatalogApplySteps {
    /// The steps of the apply `id` names, which import writes to the apply's
    /// row.
    pub fn shown(id: CatalogApplyId) -> Self {
        Self { written: StepsWritten::Row(id) }
    }

    /// The steps of an apply that nothing reads, so the apply writes none.
    pub fn unread() -> Self {
        Self { written: StepsWritten::Unread }
    }

    /// Steps told to `record` as each starts, and `None` as each ends, for a
    /// test of which steps an apply runs and in what order.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn recorded(record: impl Fn(Option<CatalogApplyStep>) + Send + Sync + 'static) -> Self {
        Self { written: StepsWritten::Recorded(Arc::new(record)) }
    }
}
