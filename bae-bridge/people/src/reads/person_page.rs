//! A person's page (§2.3): its header, the sections it has, and the preview of
//! the page two people become when they merge ("Editing a person"). Each read
//! answers for the artist the asked one shows as after merges.

use crate::types::BridgeAlbumLayout;
use bae_store::query::to_u64;
use bae_store::{DbError, Store, WindowRead};

/// How many rows of tiles an *Albums* or a role section shows.
const TILE_ROWS_SHOWN: u64 = 2;
/// How many works the *Works* section shows, and how many rows *Members*,
/// *Member of* and a list of albums show.
pub(crate) const ROWS_SHOWN: i64 = 5;

/// How many albums a page that lays them out as `layout` shows of an *Albums*
/// or a role section at most.
pub(crate) fn albums_shown_at_most(layout: BridgeAlbumLayout) -> u64 {
    match layout {
        BridgeAlbumLayout::Tiles { per_row } => TILE_ROWS_SHOWN.saturating_mul(per_row),
        BridgeAlbumLayout::Rows => ROWS_SHOWN.unsigned_abs(),
    }
}

/// One window of an *Albums*, role, *Members* or *Member of* section, with how
/// many rows the section has, both read on one snapshot.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct SectionWindow<R> {
    pub(crate) read: WindowRead<R>,
    pub(crate) count: u64,
}

impl<R> SectionWindow<R> {
    /// The window `read` of a section whose count read `entries` rows.
    pub(crate) fn of(read: WindowRead<R>, entries: i64) -> Result<Self, DbError> {
        Ok(Self { read, count: to_u64(entries, "a count")? })
    }
}

// What a header shows of an artist: the name, the catalog records linked, the
// other names and the main picture's version.
coven::fragment!(
    ListedPersonHead {
        other_names: json<Vec<bae_records::credits::OtherName>>,
        version: Option<String>,
    },
    r#"
    SELECT artist.person_id, artist.name, artist.musicbrainz_artist_id, artist.discogs_artist_id,
           names.other_names, image.version
    FROM @bae_records::records::browse_fragments::PersonRecord AS artist
    JOIN @bae_records::records::person_names::PersonOtherNames AS names
      ON names.names_person_id = artist.person_id
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = artist.person_id
"#
);

// The header of the artist `artist` shows as; no row for an artist the library
// doesn't hold.
coven::read!(
    PersonHeadOf(artist: String)
    record Option<BridgePersonHead> {
        person_id = head.person_id,
        name = head.name,
        picture: Option<bae_bridge_shared::BridgeImageRef> =
            bae_bridge_shared::reads::person_image(head.person_id, head.version),
        also_known_as: Option<Vec<bae_bridge_shared::BridgeOtherName>> =
            crate::reads::person_page::also_known_as(head.other_names),
        linked: Vec<crate::types::BridgeLinkedRecord> =
            crate::reads::person_page::linked(
                head.musicbrainz_artist_id, head.discogs_artist_id
            ),
        unlinked: Vec<bae_bridge_shared::BridgeLookupCatalog> =
            crate::reads::person_page::unlinked(
                head.musicbrainz_artist_id, head.discogs_artist_id
            ),
    },
    r#"
    SELECT head.*
    FROM @bae_records::records::browse_fragments::ShownPerson AS asked
    JOIN @crate::reads::person_page::ListedPersonHead AS head
      ON head.person_id = asked.shown_person_id
    WHERE asked.person_id = :artist
"#
);

// How many rows of the Works list of the artist `artist` shows as cover its
// first `works` works with the parts beneath them, in the list's order.
coven::fragment!(
    ShownWorksRows complete(artist: String, works: i64) { entries: i64 },
    r#"
    SELECT COUNT(*) AS entries
    FROM (SELECT first.person_id, first.group_id
          FROM @bae_records::records::browse_fragments::ShownPerson AS asked
          CROSS JOIN @bae_views::composer_detail::ComposerPageListing AS first
                  ON first.person_id = asked.shown_person_id
          WHERE asked.person_id = :artist AND first.section = 0 AND first.place = 0
          ORDER BY first.group_title_sort_key, first.group_id
          LIMIT :works) AS top
    CROSS JOIN @bae_views::composer_detail::ComposerPageListing AS listing
            ON listing.person_id = top.person_id AND listing.section = 0
                AND listing.group_id = top.group_id
"#
);

// [`ShownWorksRows`] as a statement of its own, which a window of a *Works*
// list reads beside its rows.
coven::read!(
    ShownWorksRowsOf(artist: String, works: i64) { entries: i64 },
    r#"
    SELECT shown.entries
    FROM @crate::reads::person_page::ShownWorksRows(artist: :artist, works: :works) AS shown
"#
);

/// The read of how many rows from the top of the *Works* list of the page of
/// `artist` the page shows: the ones that cover its first five works.
pub(crate) fn shown_works_rows_read(artist: &str) -> ShownWorksRowsOfParams {
    ShownWorksRowsOfParams { artist: artist.to_string(), works: ROWS_SHOWN }
}

// The sections of the page of the artist `artist` shows as, in the page's
// order: how many albums, works or people each lists, how many of its tiles or
// rows the page shows, how many albums, works or people the page shows of it at
// most, and whether it lists more. A section of albums shows `album_limit` at
// most, and a *Works* section the rows that cover its first `rows` works, parts
// among them.
coven::read!(
    PersonSectionsOf(artist: String, album_limit: i64, rows: i64) {
        section_kind: String,
        section_role: Option<String>,
        section_role_words: Option<String>,
        section_entries: i64,
        shown: i64,
        most: i64,
        shows_see_all: bool,
    }
    record Vec<BridgePersonSection> {
        kind: crate::types::BridgePersonSectionKind =
            crate::reads::person_page::section_kind(
                section_kind, section_role, section_role_words
            )?,
        count: u64 = checked section_entries,
        shown: u64 = checked shown,
        most: u64 = checked most,
        shows_see_all,
    },
    r#"
    SELECT listed.section_kind, listed.section_role, listed.section_role_words,
           listed.section_entries,
           CASE WHEN listed.section_kind = 'works' THEN works.entries
                ELSE MIN(listed.section_entries, listed.most) END AS shown,
           listed.most,
           listed.section_entries > listed.most AS shows_see_all
    FROM (SELECT section.*,
                 CASE WHEN section.section_kind IN ('works', 'members', 'member_of') THEN :rows
                      ELSE :album_limit END AS most
          FROM @bae_views::person_page::PersonSectionRow(keys: (
                   SELECT asked.shown_person_id AS person_id
                   FROM @bae_records::records::browse_fragments::ShownPerson AS asked
                   WHERE asked.person_id = :artist)) AS section) AS listed
    JOIN @crate::reads::person_page::ShownWorksRows(artist: :artist, works: :rows) AS works ON 1
    ORDER BY listed.section_rank, listed.section_role, listed.section_role_words
"#
);

// The headers of the artists `first` and `second` show as; no row for one the
// library doesn't hold.
coven::read!(
    PersonHeadsOf(first: String, second: String)
    record Vec<BridgePersonHead> {
        person_id = head.person_id,
        name = head.name,
        picture: Option<bae_bridge_shared::BridgeImageRef> =
            bae_bridge_shared::reads::person_image(head.person_id, head.version),
        also_known_as: Option<Vec<bae_bridge_shared::BridgeOtherName>> =
            crate::reads::person_page::also_known_as(head.other_names),
        linked: Vec<crate::types::BridgeLinkedRecord> =
            crate::reads::person_page::linked(
                head.musicbrainz_artist_id, head.discogs_artist_id
            ),
        unlinked: Vec<bae_bridge_shared::BridgeLookupCatalog> =
            crate::reads::person_page::unlinked(
                head.musicbrainz_artist_id, head.discogs_artist_id
            ),
    },
    r#"
    SELECT head.*
    FROM @bae_records::records::browse_fragments::ShownPerson AS asked
    JOIN @crate::reads::person_page::ListedPersonHead AS head
      ON head.person_id = asked.shown_person_id
    WHERE asked.person_id IN (:first, :second)
"#
);

// The sections of each of two people's pages, and of the page they become (no
// holder): each section either has, once, with what the two list counted once,
// in the page's order. `item` is a step of its own, so that SQLite finds what
// the two list once for both counts.
coven::read!(
    MergeSectionsOf(first: String, second: String) {
        holder: Option<String>,
        kind: String,
        role: Option<String>,
        role_words: Option<String>,
        entries: i64,
        rank: sql
    },
    r#"
    WITH item AS MATERIALIZED (
        SELECT listed.item_holder, listed.item_kind, listed.item_role, listed.item_role_words,
               listed.item_rank, listed.item_id
        FROM @bae_views::person_page::PersonSectionItem(
                 keys: (SELECT :first AS person_id UNION SELECT :second)) AS listed
    )
    SELECT item.item_holder AS holder, item.item_kind AS kind, item.item_role AS role,
           item.item_role_words AS role_words, COUNT(DISTINCT item.item_id) AS entries,
           MIN(item.item_rank) AS rank
    FROM item
    GROUP BY item.item_holder, item.item_kind, item.item_role, item.item_role_words
    UNION ALL
    SELECT NULL, item.item_kind, item.item_role, item.item_role_words,
           COUNT(DISTINCT item.item_id), MIN(item.item_rank)
    FROM item
    GROUP BY item.item_kind, item.item_role, item.item_role_words
    ORDER BY rank, role, role_words
"#
);

/// The names under a person's name ("Also known as"), none when the person has
/// no other name.
pub(crate) fn also_known_as(
    names: Vec<bae_records::credits::OtherName>,
) -> Option<Vec<bae_bridge_shared::BridgeOtherName>> {
    (!names.is_empty())
        .then(|| names.into_iter().map(bae_bridge_shared::BridgeOtherName::from_core).collect())
}

/// The catalog records a person links, one in each catalog.
pub(crate) fn linked(
    musicbrainz: Option<String>,
    discogs: Option<String>,
) -> Vec<crate::types::BridgeLinkedRecord> {
    bae_records::linked_records(musicbrainz.as_deref(), discogs.as_deref())
        .into_iter()
        .map(|record| crate::types::BridgeLinkedRecord {
            catalog: bae_bridge_shared::BridgeLookupCatalog::from_core(record.catalog),
            record_id: record.record_id,
            url: record.url,
        })
        .collect()
}

/// The catalogs a person links no record in.
pub(crate) fn unlinked(
    musicbrainz: Option<String>,
    discogs: Option<String>,
) -> Vec<bae_bridge_shared::BridgeLookupCatalog> {
    let linked = linked(musicbrainz, discogs);
    bae_catalogs::catalog::LookupCatalog::ALL
        .into_iter()
        .map(bae_bridge_shared::BridgeLookupCatalog::from_core)
        .filter(|catalog| linked.iter().all(|record| record.catalog != *catalog))
        .collect()
}

/// The section a section row's columns name.
pub(crate) fn section_kind(
    kind: String,
    role: Option<String>,
    role_words: Option<String>,
) -> Result<crate::types::BridgePersonSectionKind, DbError> {
    let kind =
        bae_views::person_page::section_kind_from(&kind, role.as_deref(), role_words.as_deref())?;
    Ok(crate::types::BridgePersonSectionKind::from_core(kind))
}

/// Follow the header of the page of the artist the request names, from none;
/// the value is none for an artist the library doesn't hold.
pub fn subscribe_person_head(
    store: &Store,
) -> coven::ReconfigurableLiveQuery<Option<String>, Option<crate::types::BridgePersonHead>, DbError>
{
    store
        .subscribe_reconfigurable(None::<String>, |artist| {
            Ok(coven::Maybe::new(artist.clone(), |artist| PersonHeadOfParams {
                artist: artist.clone(),
            }))
        })
        .process(|_, rows| {
            let records = rows.map(|(_, rows)| PersonHeadOfRow::records(rows));
            Ok(records.transpose()?.flatten())
        })
}

/// The catalog records the page of `artist` links, read once; `None` for an
/// artist the library doesn't hold.
pub(crate) async fn person_linked_records(
    store: &Store,
    artist: &str,
) -> Result<Option<Vec<crate::types::BridgeLinkedRecord>>, DbError> {
    let rows = store.read_rows(PersonHeadOfParams { artist: artist.to_string() }).await?;
    Ok(PersonHeadOfRow::records(rows)?.map(|head| head.linked))
}

/// Follow the sections the page of `artist` has, for a page that lays its
/// albums out as `layout`.
pub(crate) fn subscribe_person_sections(
    store: &Store,
    artist: &str,
    layout: BridgeAlbumLayout,
) -> coven::LiveQuery<crate::types::BridgePersonSections, DbError> {
    store
        .subscribe(PersonSectionsOfParams {
            artist: artist.to_string(),
            album_limit: bae_store::list_windows::sql_bound(albums_shown_at_most(layout)),
            rows: ROWS_SHOWN,
        })
        .process(|rows| {
            Ok(crate::types::BridgePersonSections { sections: PersonSectionsOfRow::records(rows)? })
        })
}

/// Follow the preview of merging the people `first` and `second`; `None` when
/// the library lacks either as a person of their own.
pub(crate) fn subscribe_merge_preview(
    store: &Store,
    first: &str,
    second: &str,
) -> coven::LiveQuery<Option<crate::types::BridgeMergePreview>, DbError> {
    let (first, second) = (first.to_string(), second.to_string());
    let reads = coven::Both(
        PersonHeadsOfParams { first: first.clone(), second: second.clone() },
        MergeSectionsOfParams { first: first.clone(), second: second.clone() },
    );
    store.subscribe(reads).process(move |(heads, sections)| {
        let mut heads = PersonHeadsOfRow::records(heads)?;
        // A person merged away shows as the one they merged into, who is no
        // person of their own to merge.
        let mut take = |asked: &str| {
            heads.iter().position(|head| head.person_id == asked).map(|at| heads.swap_remove(at))
        };
        let (Some(first_head), Some(second_head)) = (take(&first), take(&second)) else {
            return Ok(None);
        };
        let sections_of = |holder: Option<&str>| {
            sections
                .iter()
                .filter(|row| row.holder.as_deref() == holder)
                .map(|row| {
                    Ok(crate::types::BridgeMergeSection {
                        kind: section_kind(
                            row.kind.clone(),
                            row.role.clone(),
                            row.role_words.clone(),
                        )?,
                        count: u64::try_from(row.entries).map_err(|_error| {
                            DbError::unreadable("a merge section's count", row.entries)
                        })?,
                    })
                })
                .collect::<Result<Vec<_>, DbError>>()
        };
        // The survivor of the merge keeps its main picture.
        let picture = if bae_records::merge_survivor(&first, &second) == first {
            first_head.picture.clone().or_else(|| second_head.picture.clone())
        } else {
            second_head.picture.clone().or_else(|| first_head.picture.clone())
        };
        let merged = crate::types::BridgeMergedPage { picture, sections: sections_of(None)? };
        let person = |head: crate::types::BridgePersonHead| {
            let sections = sections_of(Some(&head.person_id))?;
            Ok::<_, DbError>(crate::types::BridgeMergePerson { head, sections })
        };
        Ok(Some(crate::types::BridgeMergePreview {
            first: person(first_head)?,
            second: person(second_head)?,
            merged,
        }))
    })
}

#[cfg(test)]
#[path = "person_page_tests.rs"]
pub(super) mod tests;
