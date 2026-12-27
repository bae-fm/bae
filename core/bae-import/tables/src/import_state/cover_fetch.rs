//! The covers fetched for a candidate's release link on this device, and the
//! catalog covers each candidate offers.

use super::*;
use bae_catalogs::remote_image::RemoteCover;
use bae_store::{statement_optional, WriteStatements};

// Each candidate's link as one JSON value, by the content hash it is the link
// of: its kind, catalog and release, its partners and its albums. A fetch of a
// candidate's covers stores it beside them, and the candidate offers them while
// its link is still that value.
coven::fragment!(
    CandidateCoverLink { cover_link: String },
    r#"
    SELECT listed.*,
           json_array(listed.link_kind, listed.link_source, listed.link_release_id,
                      json(listed.link_partners), json(listed.link_albums)) AS cover_link
    FROM @crate::import_state::listed_fragments::ListedLink AS listed
"#
);

// [`CandidateCoverLink`] of the content `:content_hash`.
coven::read!(
    CoverLinkOf(content_hash: String),
    r#"
    SELECT link.*
    FROM @crate::import_state::cover_fetch::CandidateCoverLink AS link
    WHERE link.link_hash = :content_hash
"#
);

// The fetch of each candidate that still has the link the fetch used.
coven::fragment!(
    CurrentCandidateCoverFetch complete,
    r#"
    SELECT fetch.content_hash, fetch.linked
    FROM candidate_cover_fetch AS fetch
    LEFT JOIN @crate::import_state::cover_fetch::CandidateCoverLink AS link
      ON link.link_hash = fetch.content_hash
    WHERE fetch.link IS link.cover_link
"#
);

// The catalog covers each fetch returned, each at its position.
coven::fragment!(
    CandidateCoverEntries complete,
    r#"
    SELECT entry.content_hash, entry.position, entry.source, entry.cover
    FROM candidate_cover_entry AS entry
"#
);

// The catalog covers each candidate of `keys` offers, under its key, each as
// `RemoteCover` JSON at its position: the covers the last fetch stored for the
// link the candidate still has; with no such fetch, the covers its linked
// pressing offered, while its state is the one its scanned files hold.
coven::fragment!(
    CandidateCatalogCovers with keys(candidate_key BLOB) {
        candidate_key: sql,
        position: sql,
        cover: sql
    },
    r#"
    WITH scanned AS (
        SELECT keys.candidate_key,
               (SELECT scan.content_hash
                FROM @crate::folder_scans::row_fragments::ScanContent AS scan
                WHERE scan.candidate_key = keys.candidate_key
                LIMIT 1) AS content_hash
        FROM keys
    ),
    fetched AS (
        SELECT scanned.candidate_key, fetch.content_hash
        FROM scanned
        JOIN @crate::import_state::cover_fetch::CurrentCandidateCoverFetch AS fetch
          ON fetch.content_hash = scanned.content_hash
    )
    SELECT fetched.candidate_key, entry.position, entry.cover
    FROM fetched
    JOIN @crate::import_state::cover_fetch::CandidateCoverEntries AS entry
      ON entry.content_hash = fetched.content_hash
    UNION ALL
    SELECT scanned.candidate_key, offered.position, offered.cover
    FROM scanned
    JOIN @crate::import_state::row_fragments::OfferedCovers AS offered
      ON offered.offered_hash = scanned.content_hash
    WHERE NOT EXISTS (SELECT 1 FROM fetched
                      WHERE fetched.candidate_key = scanned.candidate_key)
      AND EXISTS (SELECT 1
                  FROM @crate::import_state::current_owner::CurrentOwner(
                      keys: (SELECT candidate_key FROM keys)) AS owner
                  WHERE owner.owner_key = scanned.candidate_key)
"#
);

// What the last cover fetch of each candidate of `keys` found, under its key,
// while the candidate still has the link the fetch used: whether the
// candidate was linked to a catalog release. A candidate with no such fetch
// has no row.
coven::fragment!(
    CandidateCoverFetchStanding with keys(candidate_key BLOB) {
        candidate_key: sql,
        linked: sql
    },
    r#"
    SELECT keys.candidate_key, fetch.linked
    FROM keys
    CROSS JOIN @crate::import_state::cover_fetch::CurrentCandidateCoverFetch AS fetch
      ON fetch.content_hash = (
          SELECT scan.content_hash
          FROM @crate::folder_scans::row_fragments::ScanContent AS scan
          WHERE scan.candidate_key = keys.candidate_key
          LIMIT 1)
"#
);

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    CatalogCoversOf(key: bae_import_base::CandidateKey) { cover: String },
    r#"
    SELECT offered.cover
    FROM @crate::import_state::cover_fetch::CandidateCatalogCovers(
        keys: (SELECT :key AS candidate_key)) AS offered
    ORDER BY offered.position
"#
);

#[cfg(any(test, feature = "test-utils"))]
coven::read!(
    CoverFetchStandingOf(key: bae_import_base::CandidateKey) { linked: bool },
    r#"
    SELECT standing.linked
    FROM @crate::import_state::cover_fetch::CandidateCoverFetchStanding(
        keys: (SELECT :key AS candidate_key)) AS standing
"#
);

coven::write!(
    DeleteCandidateCoverFetch(content_hash: &'p str),
    r#"DELETE FROM candidate_cover_fetch WHERE content_hash = :content_hash"#
);

coven::write!(
    InsertCandidateCoverFetch(content_hash: &'p str, link: Option<&'p str>, linked: bool),
    r#"
    INSERT INTO candidate_cover_fetch (content_hash, link, linked)
    VALUES (:content_hash, :link, :linked)
"#
);

coven::write!(
    InsertCandidateCoverEntry(
        content_hash: &'p str,
        position: i64,
        source: &'static str,
        cover: &'p str,
    ),
    r#"
    INSERT INTO candidate_cover_entry (content_hash, position, source, cover)
    VALUES (:content_hash, :position, :source, :cover)
"#
);

/// A fetch's release link and the identity the gallery stores for it, read together.
pub struct CandidateCoverLinkSnapshot {
    identity: String,
    pub release: bae_import_base::ReleaseLink,
}

impl ImportTables {
    /// The link of the candidate `content_hash` as a fetch of its covers
    /// stores it beside them ([`CandidateCoverLink`]); `None` when it is
    /// linked to nothing.
    pub async fn candidate_cover_link(
        &self,
        content_hash: &str,
    ) -> Result<Option<CandidateCoverLinkSnapshot>, DbError> {
        let content_hash = content_hash.to_string();
        self.store
            .read(move |sql| {
                let row = statement_optional(&sql, &CoverLinkOfParams { content_hash })?;
                row.map(|row| {
                    let (stored, _) = row.link.listed.into_stored();
                    Ok(CandidateCoverLinkSnapshot {
                        identity: row.link.cover_link,
                        release: stored.link()?,
                    })
                })
                .transpose()
            })
            .await
    }

    /// Store what the catalogs offered the picker of the candidate
    /// `content_hash`, alongside the link used for the fetch,
    /// in the order offered, in place of what the last fetch stored; `None`
    /// when the candidate is linked to nothing.
    pub async fn replace_candidate_covers(
        &self,
        content_hash: &str,
        fetched: Option<(CandidateCoverLinkSnapshot, Vec<RemoteCover>)>,
    ) -> Result<(), DbError> {
        let content_hash = content_hash.to_string();
        self.store
            .write(move |sql| {
                sql.run(&DeleteCandidateCoverFetchParams { content_hash: &content_hash })?;
                sql.run(&InsertCandidateCoverFetchParams {
                    content_hash: &content_hash,
                    link: fetched.as_ref().map(|(snapshot, _)| snapshot.identity.as_str()),
                    linked: fetched.is_some(),
                })?;
                let covers = fetched.into_iter().flat_map(|(_, covers)| covers);
                for (position, cover) in covers.enumerate() {
                    sql.run(&InsertCandidateCoverEntryParams {
                        content_hash: &content_hash,
                        position: position as i64,
                        source: cover.source.catalog().as_str(),
                        cover: &serde_json::to_string(&cover)
                            .map_err(|error| DbError::encode("a gallery cover", error))?,
                    })?;
                }
                Ok(())
            })
            .await
    }
}

/// What the tests of this crate read of the catalog covers a candidate offers.
#[cfg(any(test, feature = "test-utils"))]
impl ImportTables {
    /// The catalog covers the candidate at `key` offers, in order.
    pub async fn catalog_covers_of(
        &self,
        key: &bae_import_base::CandidateKey,
    ) -> Result<Vec<RemoteCover>, DbError> {
        let key = key.clone();
        self.store
            .read(move |sql| {
                bae_store::statement_rows(&sql, &CatalogCoversOfParams { key })?
                    .into_iter()
                    .map(|row| {
                        serde_json::from_str(&row.cover).map_err(|error| {
                            DbError::unreadable_json("an offered cover", &row.cover, error)
                        })
                    })
                    .collect()
            })
            .await
    }

    /// Whether the last fetch of the covers of the candidate at `key` found it
    /// linked, or `None` with no fetch for its link.
    pub async fn cover_fetch_linked(
        &self,
        key: &bae_import_base::CandidateKey,
    ) -> Result<Option<bool>, DbError> {
        let key = key.clone();
        self.store
            .read(move |sql| {
                let row = statement_optional(&sql, &CoverFetchStandingOfParams { key })?;
                Ok(row.map(|row| row.linked))
            })
            .await
    }
}
