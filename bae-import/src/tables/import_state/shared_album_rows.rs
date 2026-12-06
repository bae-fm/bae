//! The album a candidate's stored verdict offers several pressings of, read
//! as rows: each offered row's lead release in card order, and the album each
//! catalog files them under.

use super::*;
use crate::tables::album_link_rows::AlbumLinkRow;
use bae_catalogs::records::LookupRef;
use bae_identify::{AlbumLink, SharedAlbum};

// The rows of the shared album of the verdict stored under `content_hash`:
// one `lead` row for each offered pressing in the cards' order, then one
// `album` row for each catalog that files the pressings under an album, in
// catalog order. No row unless the offered rows are at least two pressings on
// one card, and each catalog that files them files them under one album.
coven::read!(
    writer SharedAlbumOf(content_hash: String) {
        part: String,
        catalog: Option<String>,
        key: Option<String>
    },
    r#"
    WITH offered AS (
        SELECT found.card, found.pressing, found.source, found.source_group_id,
               found.release_id, found.record_order, found.section, found.row_order
        FROM import_candidate_verdict AS verdict
        JOIN import_candidate_match AS found ON found.verdict_id = verdict.verdict_id
        WHERE verdict.content_hash = :content_hash AND verdict.identify_run IS NULL
            AND verdict.kind IN ('running', 'found', 'failed') AND found.listing = 'offered'
    ), shared AS (
        SELECT 1
        WHERE (SELECT COUNT(DISTINCT offered.card) FROM offered) = 1
            AND (SELECT COUNT(DISTINCT offered.pressing) FROM offered) >= 2
            AND NOT EXISTS (
                SELECT 1
                FROM offered
                WHERE offered.source_group_id IS NOT NULL
                GROUP BY offered.source
                HAVING COUNT(DISTINCT offered.source_group_id) > 1)
            AND EXISTS (SELECT 1 FROM offered WHERE offered.source_group_id IS NOT NULL)
    ), leads AS (
        SELECT 0 AS part_order, 'lead' AS part,
               MAX(offered.source) FILTER (WHERE offered.record_order = 0) AS catalog,
               MAX(offered.release_id) FILTER (WHERE offered.record_order = 0) AS key,
               MIN(offered.section) AS section, MIN(offered.row_order) AS row_order,
               offered.pressing AS pressing
        FROM offered
        GROUP BY offered.card, offered.pressing
    ), albums AS (
        SELECT 1 AS part_order, 'album' AS part, offered.source AS catalog,
               MIN(offered.source_group_id) AS key, 0 AS section, bae_catalog_rank(offered.source)
               AS row_order, 0 AS pressing
        FROM offered
        WHERE offered.source_group_id IS NOT NULL
        GROUP BY offered.source
    )
    SELECT part, catalog, key
    FROM (SELECT * FROM leads UNION ALL SELECT * FROM albums)
    WHERE EXISTS (SELECT 1 FROM shared)
    ORDER BY part_order, section, row_order, pressing
"#
);

/// The shared album the rows of a [`SharedAlbumOf`] read hold; `None` for no
/// rows.
pub(super) fn shared_album_of(rows: Vec<SharedAlbumOfRow>) -> Result<Option<SharedAlbum>, DbError> {
    if rows.is_empty() {
        return Ok(None);
    }
    let mut leads = Vec::new();
    let mut albums = Vec::new();
    for row in rows {
        let (Some(catalog), Some(key)) = (row.catalog, row.key) else {
            return Err(DbError::unreadable("a shared album row", row.part));
        };
        match row.part.as_str() {
            "lead" => leads.push(LookupRef::new(super::match_rows::source_of(&catalog)?, key)),
            "album" => albums.push(AlbumLinkRow { catalog, key }.album()?),
            other => return Err(DbError::unreadable("a shared album row's part", other)),
        }
    }
    let link = AlbumLink::new(albums).ok_or_else(|| {
        DbError::unreadable("a shared album's albums", "none, or two of one catalog")
    })?;
    Ok(Some(SharedAlbum { leads, link }))
}

#[cfg(test)]
impl crate::tables::ImportTables {
    /// The shared album of the verdict stored under `content_hash`.
    pub(crate) async fn load_shared_album_for_test(
        &self,
        content_hash: &str,
    ) -> Result<Option<SharedAlbum>, DbError> {
        let rows = self
            .store
            .read_rows(SharedAlbumOfParams { content_hash: content_hash.to_string() })
            .await?;
        shared_album_of(rows)
    }
}
