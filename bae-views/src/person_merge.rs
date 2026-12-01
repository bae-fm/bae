//! A person's merge (§2.3, "Editing a person"): the finder over everyone bae
//! knows, whose rows show the sections their page has, and the preview of
//! the one page two people become.

use super::*;
use crate::person_page::{section_kind_of, PersonHead, PersonSectionKind, SectionEntry};

/// A person the merge's finder found: who they are and the sections their
/// page has, in page order. A count belongs on no row of the finder.
#[derive(Debug, Clone, PartialEq)]
pub struct MergeCandidate {
    pub artist: DbArtist,
    pub image: Option<bae_records::ImageRef>,
    /// The other names the person's credits print, in name order.
    pub credit_names: Vec<bae_records::credits::ArtistCreditName>,
    pub sections: Vec<PersonSectionKind>,
}

impl MergeCandidate {
    /// The candidate a finder's row shows. A section the page cannot read
    /// was never written by bae and is skipped.
    pub fn of(row: DbArtistSearchRow) -> Self {
        let sections =
            row.sections.iter().filter_map(|entry| section_kind_of(entry).ok()).collect();
        Self {
            image: bae_records::artist_image_ref(&row.artist.id, row.image_version),
            credit_names: row.credit_names,
            artist: row.artist,
            sections,
        }
    }
}

/// One delivery of the merge finder's window: the people it holds, each with
/// the sections of their page.
pub fn resolve_person_merge_window(
    read: bae_store::list_windows::WindowRead<DbArtistSearchRow>,
) -> crate::ListWindowValue {
    crate::ListWindowValue::of(read, |rows| {
        crate::ListRows::PersonMerge(rows.into_iter().map(MergeCandidate::of).collect())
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

// The heads of the people `first` and `second`, each with its other printed
// names and the version of its picture, as the page's head reads one; a
// person the library doesn't hold is no row.
coven::read!(
    writer MergeHeads(first: String, second: String),
    r#"
    SELECT artist.*, names.*, image.*
    FROM @bae_records::records::browse_fragments::ShownArtist AS asked
    JOIN @bae_records::records::browse_fragments::ArtistRecord AS artist
      ON artist.artist_id = asked.shown_artist_id
    JOIN @bae_records::records::artist_credit_names::ArtistOtherNames AS names
      ON names.names_artist_id = asked.shown_artist_id
    LEFT JOIN @bae_records::records::files::ArtistImageVersion AS image
           ON image.id = asked.shown_artist_id
    WHERE asked.artist_id IN (:first, :second)
"#
);

// The sections of the pages of the people `first` and `second`, each beside
// the person it belongs to.
coven::read!(
    writer MergeSections(first: String, second: String),
    r#"
    SELECT section.*
    FROM @crate::person_page::PersonSectionRow AS section
    WHERE section.section_holder IN (:first, :second)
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
            MergeHeadsParams { first: first_id.clone(), second: second_id.clone() },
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
            let entries = sections
                .into_iter()
                .map(|row| crate::person_page::entry_of_section(row.section))
                .collect();
            Ok(Some(MergePreview { sections: merged_sections(entries)?, first, second }))
        })
    }
}

/// The sections of the page two people become: every section of either,
/// once, in page order.
fn merged_sections(entries: Vec<(i64, SectionEntry)>) -> Result<Vec<PersonSectionKind>, DbError> {
    let mut all: Vec<(i64, PersonSectionKind)> = Vec::new();
    for (rank, entry) in entries {
        let kind = section_kind_of(&entry)?;
        if !all.iter().any(|(_, held)| *held == kind) {
            all.push((rank, kind));
        }
    }
    all.sort_by_key(|(rank, _)| *rank);
    Ok(all.into_iter().map(|(_, kind)| kind).collect())
}
