//! A person's merge: the finder's rows, which show the sections a person's
//! page has in place of a count, and the preview of the page two people
//! become, which counts each section.

/// A person the merge's finder found.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeMergeCandidate {
    pub found: crate::types::BridgeArtistSearchResult,
    /// The sections the person's page has, in page order.
    pub sections: Vec<crate::types::BridgePersonSectionKind>,
}

impl BridgeMergeCandidate {
    pub(crate) fn from_core(candidate: bae_views::person_merge::MergeCandidate) -> Self {
        Self {
            found: crate::types::BridgeArtistSearchResult::from_core(candidate.found),
            sections: candidate
                .sections
                .into_iter()
                .map(crate::types::BridgePersonSectionKind::from_core)
                .collect(),
        }
    }
}

/// A section of a page as the merge preview shows it.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeMergeSection {
    pub kind: crate::types::BridgePersonSectionKind,
    /// How many albums or rows the section lists.
    pub count: u64,
}

impl BridgeMergeSection {
    fn from_core(section: bae_views::person_merge::MergeSection) -> Self {
        Self {
            kind: crate::types::BridgePersonSectionKind::from_core(section.kind),
            count: section.count,
        }
    }
}

/// One of the two people a merge shows, with the sections their page has.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeMergePerson {
    pub head: crate::types::BridgePersonHead,
    /// The sections of their page, in page order.
    pub sections: Vec<BridgeMergeSection>,
}

/// The one page two people become.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeMergedPage {
    /// The main picture the page shows: the survivor's, else the other's;
    /// none when neither has one.
    pub picture: Option<crate::types::BridgeImageRef>,
    /// Every section either person's page has, each once, in page order, with
    /// the albums or rows of both counted once.
    pub sections: Vec<BridgeMergeSection>,
}

/// What a merge shows before anything merges: both people with their
/// sections, and the page they become.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeMergePreview {
    pub first: BridgeMergePerson,
    pub second: BridgeMergePerson,
    pub merged: BridgeMergedPage,
}

impl BridgeMergePreview {
    pub(crate) fn from_core(preview: bae_views::person_merge::MergePreview) -> Self {
        let person = |person: bae_views::person_merge::MergePerson| BridgeMergePerson {
            head: crate::types::BridgePersonHead::from_core(person.head),
            sections: person.sections.into_iter().map(BridgeMergeSection::from_core).collect(),
        };
        Self {
            first: person(preview.first),
            second: person(preview.second),
            merged: BridgeMergedPage {
                picture: preview.merged.picture.map(crate::types::BridgeImageRef::from_core),
                sections: preview
                    .merged
                    .sections
                    .into_iter()
                    .map(BridgeMergeSection::from_core)
                    .collect(),
            },
        }
    }
}
