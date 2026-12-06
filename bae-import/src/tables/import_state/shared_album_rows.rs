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
        SELECT 'shared' AS owner_row, found.card, found.pressing, found.source,
               found.source_group_id, found.release_id, found.record_order, found.section,
               found.row_order
        FROM import_candidate_verdict AS verdict
        JOIN import_candidate_match AS found ON found.verdict_id = verdict.verdict_id
        WHERE verdict.content_hash = :content_hash AND verdict.identify_run IS NULL
            AND verdict.kind IN ('running', 'found', 'failed') AND found.listing = 'offered'
    ), shared AS (
        SELECT offer.offers_shared_album
        FROM @crate::tables::import_state::card_fragments::SharedAlbumOffer(
            offered: (SELECT offered.owner_row, offered.card, offered.pressing,
                offered.source, offered.source_group_id FROM offered)) AS offer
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
    WHERE EXISTS (SELECT 1 FROM shared WHERE shared.offers_shared_album)
    ORDER BY part_order, section, row_order, pressing
"#
);

/// The shared album the rows of a [`SharedAlbumOf`] read hold; `None` for no
/// rows.
pub(super) fn shared_album_of(rows: Vec<SharedAlbumOfRow>) -> Result<Option<SharedAlbum>, DbError> {
    // The statement returns no row unless the offered rows share an album, so
    // the first row starts the album.
    let mut shared: Option<(Vec<LookupRef>, Vec<_>)> = None;
    for row in rows {
        let (Some(catalog), Some(key)) = (row.catalog, row.key) else {
            return Err(DbError::unreadable("a shared album row", row.part));
        };
        let (leads, albums) = shared.get_or_insert_with(Default::default);
        match row.part.as_str() {
            "lead" => leads.push(LookupRef::new(super::match_rows::source_of(&catalog)?, key)),
            "album" => albums.push(AlbumLinkRow { catalog, key }.album()?),
            other => return Err(DbError::unreadable("a shared album row's part", other)),
        }
    }
    let Some((leads, albums)) = shared else {
        return Ok(None);
    };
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
