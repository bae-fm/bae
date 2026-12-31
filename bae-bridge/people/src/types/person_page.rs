//! A person's page: its header, the rows of its *Works* section, and the
//! pages that Discogs' data notices under its members open.

use super::BridgePersonHead;

/// A record a person links in a catalog.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeLinkedRecord {
    pub catalog: bae_bridge_shared::BridgeLookupCatalog,
    pub record_id: String,
    /// The address of the record's catalog page.
    pub url: String,
}

#[uniffi::export]
impl BridgePersonHead {
    /// Whether the round picture of the person's page opens their pictures:
    /// the library keeps one, or a linked record gives a source to ask.
    pub fn opens_pictures(&self) -> bool {
        self.picture.is_some() || !self.linked.is_empty()
    }
}

/// One row of a person's *Works* section: a work, or a part listed beneath
/// the work it is part of.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgePersonWork {
    /// What a screen tells the row apart by.
    pub id: i64,
    pub work: crate::types::BridgeWorkSummary,
    /// Whether the row is a part, which the section draws beneath its work.
    pub part: bool,
    /// The work whose page the row opens: the work itself, and for a part the
    /// work it is listed beneath.
    pub page_work_id: String,
}

/// The pages a section's Discogs data notices open, one for each view of the
/// section: the page of the person's Discogs record, absent where the view
/// shows no membership, or no album the library lacks, that Discogs named.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeMembershipDiscogsPages {
    /// For the rows the person's page shows.
    pub person_page: Option<url::Url>,
    /// For the section's whole list, which See all shows.
    pub see_all: Option<url::Url>,
}
