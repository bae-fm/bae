//! A person's merge: the finder's rows, which show the sections a person's
//! page has in place of a count, and the preview of the page two people
//! become, which counts each section.

/// A person the merge's finder found.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeMergeCandidate {
    pub found: crate::types::BridgeArtistSearchResult,
    /// The sections the person's page has, in page order.
    pub sections: Vec<bae_bridge_shared::BridgePersonSectionKind>,
}

/// A section of a page as the merge preview shows it.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeMergeSection {
    pub kind: bae_bridge_shared::BridgePersonSectionKind,
    /// How many albums or rows the section lists.
    pub count: u64,
}

/// One of the two people a merge shows, with the sections their page has.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeMergePerson {
    pub head: crate::types::BridgePersonHead,
    /// The sections of their page, in page order.
    pub sections: Vec<BridgeMergeSection>,
}

/// The one page two people become.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeMergedPage {
    /// The main picture the page shows: the survivor's, else the other's;
    /// none when neither has one.
    pub picture: Option<bae_bridge_shared::BridgeImageRef>,
    /// Every section either person's page has, each once, in page order, with
    /// the albums or rows of both counted once.
    pub sections: Vec<BridgeMergeSection>,
}

/// What a merge shows before anything merges: both people with their
/// sections, and the page they become.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeMergePreview {
    pub first: BridgeMergePerson,
    pub second: BridgeMergePerson,
    pub merged: BridgeMergedPage,
}
