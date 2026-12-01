//! A person's merge: the finder's rows, which show the sections a person's
//! page has in place of a count, and the preview of the page two people
//! become.

/// A person the merge's finder found.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeMergeCandidate {
    pub artist_id: String,
    pub name: String,
    pub image: Option<crate::types::BridgeImageRef>,
    /// The other names the person's credits print, in name order.
    pub credit_names: Vec<crate::types::BridgeArtistCreditName>,
    /// The sections the person's page has, in page order.
    pub sections: Vec<crate::types::BridgePersonSectionKind>,
}

impl BridgeMergeCandidate {
    pub(crate) fn from_core(candidate: bae_views::person_merge::MergeCandidate) -> Self {
        Self {
            artist_id: candidate.artist.id,
            name: candidate.artist.name,
            image: candidate.image.map(crate::types::BridgeImageRef::from_core),
            credit_names: candidate
                .credit_names
                .into_iter()
                .map(crate::types::BridgeArtistCreditName::from_core)
                .collect(),
            sections: candidate
                .sections
                .into_iter()
                .map(crate::types::BridgePersonSectionKind::from_core)
                .collect(),
        }
    }
}

/// What a merge shows before anything merges: both people, and the sections
/// of the page they become.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeMergePreview {
    pub first: crate::types::BridgePersonHead,
    pub second: crate::types::BridgePersonHead,
    /// Every section either person's page has, each once, in page order.
    pub sections: Vec<crate::types::BridgePersonSectionKind>,
}

impl BridgeMergePreview {
    pub(crate) fn from_core(preview: bae_views::person_merge::MergePreview) -> Self {
        Self {
            first: crate::types::BridgePersonHead::from_core(preview.first),
            second: crate::types::BridgePersonHead::from_core(preview.second),
            sections: preview
                .sections
                .into_iter()
                .map(crate::types::BridgePersonSectionKind::from_core)
                .collect(),
        }
    }
}
