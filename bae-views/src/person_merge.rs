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

/// A section of a page as the merge preview shows it: its kind and how many
/// albums or rows it lists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MergeSection {
    pub kind: PersonSectionKind,
    pub count: u64,
}

/// One of the two people a merge shows, with the sections their page has.
#[derive(Debug, Clone, PartialEq)]
pub struct MergePerson {
    pub head: PersonHead,
    /// The sections of their page, in page order.
    pub sections: Vec<MergeSection>,
}

/// The one page two people become.
#[derive(Debug, Clone, PartialEq)]
pub struct MergedPage {
    /// The main picture the page shows: the survivor's, else the other's.
    pub picture: Option<bae_records::ImageRef>,
    /// Every section either person's page has, each once, in page order, with
    /// the albums or rows of both counted once.
    pub sections: Vec<MergeSection>,
}

/// What a merge shows before anything merges: both people with their
/// sections, and the page they become.
#[derive(Debug, Clone, PartialEq)]
pub struct MergePreview {
    pub first: MergePerson,
    pub second: MergePerson,
    pub merged: MergedPage,
}

// The sections of each of two people's pages, and of the page they become
// (no holder): each section either has, once, with what the two list counted
// once, in the page's order.
coven::read!(
    writer MergeSections(first: String, second: String) {
        holder: Option<String>,
        kind: String,
        role: Option<String>,
        role_words: Option<String>,
        entries: i64,
        rank: i64
    },
    r#"
    SELECT section.section_holder AS holder, section.section_kind AS kind,
           section.section_role AS role, section.section_role_words AS role_words,
           section.section_entries AS entries, section.section_rank AS rank
    FROM @crate::person_page::PersonSectionRow AS section
    WHERE section.section_holder IN (:first, :second)
    UNION ALL
    SELECT NULL, item.item_kind, item.item_role, item.item_role_words,
           COUNT(DISTINCT item.item_id), MIN(item.item_rank)
    FROM @crate::person_page::PersonSectionItem AS item
    WHERE item.item_holder IN (:first, :second)
    GROUP BY item.item_kind, item.item_role, item.item_role_words
    ORDER BY rank, role, role_words
"#
);

fn merge_section(
    kind: &str,
    role: Option<&str>,
    role_words: Option<&str>,
    entries: i64,
) -> Result<MergeSection, DbError> {
    Ok(MergeSection {
        kind: section_kind_from(kind, role, role_words)?,
        count: crate::list_count(entries)?,
    })
}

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
            let sections_of = |holder: Option<&str>| {
                sections
                    .iter()
                    .filter(|row| row.holder.as_deref() == holder)
                    .map(|row| {
                        merge_section(
                            &row.kind,
                            row.role.as_deref(),
                            row.role_words.as_deref(),
                            row.entries,
                        )
                    })
                    .collect::<Result<Vec<_>, _>>()
            };
            let first_sections = sections_of(Some(&first.artist.id))?;
            let second_sections = sections_of(Some(&second.artist.id))?;
            let merged_sections = sections_of(None)?;
            // The smaller id survives, and keeps its main picture.
            let survivor_first =
                bae_records::merge_survivor(&first.artist.id, &second.artist.id) == first.artist.id;
            let picture = match survivor_first {
                true => first.picture.clone().or_else(|| second.picture.clone()),
                false => second.picture.clone().or_else(|| first.picture.clone()),
            };
            Ok(Some(MergePreview {
                first: MergePerson { head: first, sections: first_sections },
                second: MergePerson { head: second, sections: second_sections },
                merged: MergedPage { picture, sections: merged_sections },
            }))
        })
    }
}
