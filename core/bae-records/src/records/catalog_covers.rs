//! The covers of albums the library lacks, which a person's page shows (§2.3,
//! "A person's page"). A cover is fetched the first time a tile asks for it
//! and kept in the library for good, so it syncs and shows offline.

use super::*;
use crate::synced::CATALOG_COVERS_NAMESPACE;
use bae_catalogs::person_fill::PictureImages;
use bae_diagnostics::{
    error_kind, CategorizedError, Diagnostics, ErrorFields, ResizeError, TypedError,
    UiErrorCategory,
};
use bae_store::WriteStatements as _;
use bae_util::turns::KeyedTurns;
use std::sync::Arc;

/// Why a catalog's cover could not be had.
#[derive(Debug, thiserror::Error)]
pub enum CatalogCoverError {
    #[error(transparent)]
    Database(#[from] DbError),
    #[error("a catalog's cover could not be fetched: {0}")]
    Fetch(#[source] CategorizedError),
    #[error("a catalog's cover could not be read as a picture: {0}")]
    Resize(#[from] ResizeError),
    #[error(transparent)]
    Read(#[from] super::ImageReadError),
    #[error("a catalog's cover could not be kept: {0}")]
    Keep(#[source] WriteError<KeptAlready>),
}

impl CatalogCoverError {
    /// The class the person is shown.
    pub fn category(&self) -> UiErrorCategory {
        match self {
            Self::Database(error) => bae_diagnostics::database_category(error),
            Self::Fetch(error) => error.category.clone(),
            Self::Resize(error) => error.category(),
            Self::Read(error) => error.category(),
            Self::Keep(WriteError::Database(error)) => bae_diagnostics::database_category(error),
            Self::Keep(_) => UiErrorCategory::Internal,
        }
    }
}

impl TypedError for CatalogCoverError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(self, CatalogCoverError { Database, Fetch, Resize, Read, Keep }));
        match self {
            Self::Database(error) => error.record(fields),
            Self::Fetch(error) => error.record(fields),
            Self::Resize(error) => error.record(fields),
            Self::Read(error) => error.record(fields),
            Self::Keep(error) => error.record(fields),
        }
    }
}

/// Why a cover was not stored: the library keeps one for the address.
#[derive(Debug, thiserror::Error)]
#[error("the library keeps a cover for this address")]
pub struct KeptAlready;

bae_diagnostics::kind_only_error!(name KeptAlready);

// The file of the cover kept for `url`.
coven::read!(
    KeptCatalogCover(url: String) { file: coven::FileId },
    r#"
    SELECT kept.file FROM catalog_covers AS kept WHERE kept.url = :url
"#
);

coven::write!(
    KeepCatalogCover(url: &'p str, file: &'p coven::FileId),
    r#"
    INSERT INTO catalog_covers (url, file) VALUES (:url, :file)
"#
);

/// The covers the library keeps, and where the others are fetched.
#[derive(Clone)]
pub(super) struct CatalogCovers {
    records: Records,
    images: Arc<dyn PictureImages>,
    diagnostics: Diagnostics,
    /// One fetch of each address at a time, so that two tiles of one cover
    /// fetch it once.
    fetching: Arc<KeyedTurns<String>>,
}

impl CatalogCovers {
    pub(super) fn new(
        records: Records,
        images: Arc<dyn PictureImages>,
        diagnostics: Diagnostics,
    ) -> Self {
        Self { records, images, diagnostics, fetching: Arc::new(KeyedTurns::new("catalog covers")) }
    }

    /// The cover at `url`: the one kept, else the one its catalog serves,
    /// which is kept. `None` when the address serves no image.
    pub(super) async fn cover(
        &self,
        url: &str,
        files: &coven::FileBudget,
    ) -> Result<Option<Vec<u8>>, CatalogCoverError> {
        let _turn = self.fetching.take(url.to_string()).await;
        if let Some(bytes) = self.records.kept_catalog_cover(url, files).await? {
            return Ok(Some(bytes));
        }
        let Some(image) = self.images.fetch(url).await.map_err(CatalogCoverError::Fetch)? else {
            return Ok(None);
        };
        let jpeg = self.diagnostics.stored_jpeg("resize a catalog cover", image.bytes).await?;
        self.records.keep_catalog_cover(url, jpeg.clone()).await?;
        Ok(Some(jpeg))
    }
}

impl Records {
    /// The cover kept for `url`, `None` when none is.
    async fn kept_catalog_cover(
        &self,
        url: &str,
        files: &coven::FileBudget,
    ) -> Result<Option<Vec<u8>>, CatalogCoverError> {
        let statement = KeptCatalogCoverParams { url: url.to_string() };
        let rows = self.store.read_rows(statement).await?;
        let Some(row) = rows.into_iter().next() else {
            return Ok(None);
        };
        let file = self.store.file_ref(row.file).await?;
        Ok(Some(self.read_image_file("a catalog's cover", &file, files).await?))
    }

    /// Keep `jpeg` as the cover of `url`, unless one is kept already, as a
    /// cover another device kept can be by now.
    async fn keep_catalog_cover(&self, url: &str, jpeg: Vec<u8>) -> Result<(), CatalogCoverError> {
        let url = url.to_string();
        let written = self
            .store
            .write_staged(
                move |batch| {
                    Ok(batch.put_file(CATALOG_COVERS_NAMESPACE, jpeg.clone(), coven::Place::Cloud))
                },
                move |sql, file| -> Result<(), WriteError<KeptAlready>> {
                    let statement = KeptCatalogCoverParams { url: url.clone() };
                    if bae_store::statement_optional(&sql, &statement)?.is_some() {
                        return Err(WriteError::Refused(KeptAlready));
                    }
                    sql.run(&KeepCatalogCoverParams { url: &url, file: &file })?;
                    Ok(())
                },
            )
            .await;
        match written {
            Ok(()) | Err(WriteError::Refused(KeptAlready)) => Ok(()),
            Err(error) => Err(CatalogCoverError::Keep(error)),
        }
    }
}

#[cfg(any(test, feature = "test-utils"))]
impl Records {
    /// Keep `jpeg` as the cover of `url`.
    pub async fn keep_catalog_cover_for_test(
        &self,
        url: &str,
        jpeg: Vec<u8>,
    ) -> Result<(), CatalogCoverError> {
        self.keep_catalog_cover(url, jpeg).await
    }
}

#[cfg(test)]
#[path = "catalog_covers_tests.rs"]
mod tests;
