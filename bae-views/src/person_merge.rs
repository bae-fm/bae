//! A person's merge (§2.3, "Editing a person"): the finder over everyone bae
//! knows, whose rows show the sections their page has, and the preview of
//! the one page two people become.

use super::*;
use crate::person_page::{section_kind_from, PersonHead, PersonHeadRowParams, PersonSectionKind};

/// A person the merge's finder found: how a picker shows them, and the
/// sections their page has, in page order. A count belongs on no row of the
/// finder.
#[derive(Debug, Clone, PartialEq)]
pub struct MergeCandidate {
    pub found: crate::album_detail::ArtistSearchResult,
    pub sections: Vec<PersonSectionKind>,
}

/// One delivery of the merge finder's window: the people it holds, each with
/// the sections of their page.
pub fn resolve_person_merge_window(
    read: bae_store::list_windows::WindowRead<DbArtistSearchRow>,
) -> crate::ListWindowValue {
    crate::ListWindowValue::of(read, |rows| {
        crate::ListRows::PersonMerge(
            rows.into_iter()
                .map(|row| {
                    let (found, sections) = row.into_result();
                    MergeCandidate { found, sections }
                })
                .collect(),
        )
    })
}

/// What a merge shows before anything merges: both people, and the sections
/// of the page they become.
#[derive(Debug, Clone, PartialEq)]
pub struct MergePreview {
    pub first: PersonHead,
    pub second: PersonHead,
    /// Every section either person's page has, each once, in page order.
    pub sections: Vec<PersonSectionKind>,
}

// The sections of the page two people become: each section either has, once,
// in the page's order.
coven::read!(
    writer MergeSections(first: String, second: String) {
        kind: String,
        role: Option<String>,
        role_words: Option<String>
    },
    r#"
    SELECT section.section_kind AS kind, section.section_role AS role,
           section.section_role_words AS role_words
    FROM @crate::person_page::PersonSectionRow AS section
    WHERE section.section_holder IN (:first, :second)
    GROUP BY section.section_kind, section.section_role, section.section_role_words
    ORDER BY MIN(section.section_rank), section.section_role, section.section_role_words
"#
);

impl LibraryViews {
    /// Follow the preview of merging the people `first` and `second`; `None`
    /// when the library lacks either as a person of their own.
    pub fn subscribe_merge_preview(
        &self,
        first: &str,
        second: &str,
    ) -> coven::LiveQuery<Option<MergePreview>, bae_store::DbError> {
        let (first_id, second_id) = (first.to_string(), second.to_string());
        let reads = coven::Both(
            PersonHeadRowParams { artist: first_id.clone(), also: Some(second_id.clone()) },
            MergeSectionsParams { first: first_id.clone(), second: second_id.clone() },
        );
        self.store.subscribe(reads).process(move |(heads, sections)| {
            let mut heads: Vec<PersonHead> = heads
                .into_iter()
                .map(|row| crate::person_page::person_head_of(row.artist, row.names, row.image))
                .collect::<Result<_, _>>()?;
            // A person merged away shows as the one they merged into, who is
            // no person of their own to merge.
            let mut take = |id: &str| {
                heads.iter().position(|head| head.artist.id == id).map(|at| heads.swap_remove(at))
            };
            let (Some(first), Some(second)) = (take(&first_id), take(&second_id)) else {
                return Ok(None);
            };
            let sections = sections
                .into_iter()
                .map(|row| {
                    section_kind_from(&row.kind, row.role.as_deref(), row.role_words.as_deref())
                })
                .collect::<Result<_, _>>()?;
            Ok(Some(MergePreview { sections, first, second }))
        })
    }
}
