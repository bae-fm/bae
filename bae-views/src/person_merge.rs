//! A person's merge (§2.3, "Editing a person"): the people the finder over
//! everyone bae knows finds, whose rows show the sections their page has.

use crate::person_page::PersonSectionKind;

/// A person the merge's finder found: how a picker shows them, and the
/// sections their page has, in page order. A count belongs on no row of the
/// finder.
#[derive(Debug, Clone, PartialEq)]
pub struct MergeCandidate {
    pub found: crate::album_detail::ArtistSearchResult,
    pub sections: Vec<PersonSectionKind>,
}
