//! The covers fetched for a candidate's release link on this device.

use super::*;
use bae_catalogs::remote_image::RemoteCover;
use bae_store::{statement_optional, WriteStatements};

// Each candidate's link as one JSON value, by the content hash it is the link
// of: its kind, catalog and release, its partners and its albums. A fetch of a
// candidate's covers stores it beside them, and the picker shows them while
// the candidate's link is still that value.
coven::fragment!(
    CandidateCoverLink { cover_link: String },
    r#"
    SELECT listed.*,
           json_array(listed.link_kind, listed.link_source, listed.link_release_id,
                      json(listed.link_partners), json(listed.link_albums)) AS cover_link
    FROM @crate::tables::import_state::listed_fragments::ListedLink AS listed
"#
);

// [`CandidateCoverLink`] of the content `:content_hash`.
coven::read!(
    CoverLinkOf(content_hash: String),
    r#"
    SELECT link.*
    FROM @crate::tables::import_state::cover_fetch::CandidateCoverLink AS link
    WHERE link.link_hash = :content_hash
"#
);

// The fetch of each candidate that still has the link the fetch used.
coven::fragment!(
    CurrentCandidateCoverFetch complete,
    r#"
    SELECT fetch.content_hash, fetch.linked
    FROM candidate_cover_fetch AS fetch
    LEFT JOIN @crate::tables::import_state::cover_fetch::CandidateCoverLink AS link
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
pub(crate) struct CandidateCoverLinkSnapshot {
    identity: String,
    pub(crate) release: crate::ReleaseLink,
}

impl ImportTables {
    /// The link of the candidate `content_hash` as a fetch of its covers
    /// stores it beside them ([`CandidateCoverLink`]); `None` when it is
    /// linked to nothing.
    pub(crate) async fn candidate_cover_link(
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
    pub(crate) async fn replace_candidate_covers(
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
                        source: cover.source.as_str(),
                        cover: &serde_json::to_string(&cover)
                            .map_err(|error| DbError::encode("a gallery cover", error))?,
                    })?;
                }
                Ok(())
            })
            .await
    }
}
