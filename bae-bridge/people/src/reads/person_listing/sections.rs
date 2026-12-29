//! The sections a person's page lists, with what the catalogs list beyond the
//! library's counted in, and whether each list is saved whole.

use crate::reads::person_page::{albums_shown_at_most, ROWS_SHOWN};
use crate::reads::person_text::discogs_page_beside;
use crate::types::{
    BridgeAlbumLayout, BridgeListedSection, BridgeListsNotice, BridgePersonListing,
};
use bae_catalogs::artist_lists::ListEntries;
use bae_records::records::artist_list_fragments::{
    fetched_share, list_state, ListStanding, ListState, ListedKind,
};
use bae_store::query::to_u64;
use bae_store::{DbError, Store};
use std::collections::BTreeMap;

// Each section of the library's lists of the page of the artist `artist` shows
// as: how many albums, works or people it has, where it comes in the page's
// order, and how many rows of the *Works* list cover its first `rows` works.
coven::read!(
    LibrarySectionsOf(artist: String, rows: i64) {
        section_kind: String,
        section_role: Option<String>,
        section_role_words: Option<String>,
        section_entries: i64,
        section_rank: i64,
        works_rows: i64,
    },
    r#"
    SELECT section.section_kind, section.section_role, section.section_role_words,
           section.section_entries, section.section_rank, works.entries AS works_rows
    FROM @bae_views::person_page::PersonSectionRow(keys: (
             SELECT shown.shown_person_id AS person_id
             FROM @bae_records::records::browse_fragments::ShownPerson AS shown
             WHERE shown.person_id = :artist)) AS section
    JOIN @crate::reads::person_page::ShownWorksRows(artist: :artist, works: :rows) AS works ON 1
"#
);

// How many works the catalogs list beyond the library's for the artist
// `artist` shows as, and how many of them the library holds; no row for none.
coven::read!(
    CatalogWorksCount(artist: String) { listed: i64, listed_held: i64 },
    r#"
    SELECT COUNT(*) AS listed, COUNT(work.catalog_work) AS listed_held
    FROM @crate::reads::person_listing::catalog::CatalogWork(keys: (
             SELECT shown.shown_person_id AS person_id
             FROM @bae_records::records::browse_fragments::ShownPerson AS shown
             WHERE shown.person_id = :artist)) AS work
    HAVING COUNT(*) > 0
"#
);

// Each section of albums of the page of the artist `artist` shows as that the
// catalogs list albums for beyond the library's: how many, how many of those
// the library holds, and where it comes in the page's order.
coven::read!(
    CatalogAlbumCounts(artist: String) {
        section_kind: String,
        section_role: Option<String>,
        section_role_words: Option<String>,
        listed: i64,
        listed_held: i64,
        section_rank: i64,
    },
    r#"
    SELECT listed.entry_section AS section_kind,
           NULLIF(listed.entry_role, '') AS section_role,
           NULLIF(listed.entry_role_words, '') AS section_role_words,
           COUNT(DISTINCT listed.entry_item) AS listed,
           COUNT(DISTINCT listed.entry_album) AS listed_held,
           MIN(listed.entry_rank) AS section_rank
    FROM @crate::reads::person_listing::catalog::CatalogAlbumEntry(keys: (
             SELECT shown.shown_person_id AS person_id
             FROM @bae_records::records::browse_fragments::ShownPerson AS shown
             WHERE shown.person_id = :artist)) AS listed
    GROUP BY listed.entry_holder, listed.entry_section, listed.entry_role,
             listed.entry_role_words
"#
);

// For each section of albums of the page of the artist `artist` shows as with
// albums the library lacks: the place among those, in their order, of the
// first that Discogs named, and the Discogs record of the page's person. Two
// catalogs' rows of one album are one, with MusicBrainz's year and title where
// it has any, as in `CatalogAlbum`. A section's albums in their order make one
// text, a `1` for each that Discogs named and a `0` for each other, so the
// first `1` is at the place; one sort of each section finds it, and each album's
// title is looked up once. It gives no section's place in the page's order:
// `CatalogAlbumCounts` gives that of each section with an album the library
// lacks, and working it out again for each row costs as much as a lookup.
coven::read!(
    LackedDiscogsPlaces(artist: String) {
        section_role: Option<String>,
        section_role_words: Option<String>,
        first_discogs: Option<i64>,
        discogs_artist_id: Option<String>,
    },
    r#"
    SELECT NULLIF(album.entry_role, '') AS section_role,
           NULLIF(album.entry_role_words, '') AS section_role_words,
           NULLIF(INSTR(GROUP_CONCAT(album.discogs_named, ''
                            ORDER BY COALESCE(album.entry_year, 4294967296),
                                     title.title_sort_key, album.identity), '1'), 0)
               AS first_discogs,
           (SELECT person.discogs_artist_id
            FROM @bae_records::records::browse_fragments::PersonRecord AS person
            WHERE person.person_id = album.entry_holder) AS discogs_artist_id
    FROM (SELECT listed.entry_holder, listed.entry_section, listed.entry_role,
                 listed.entry_role_words, listed.identity,
                 listed.entry_list, listed.entry_artist, listed.entry_item, listed.entry_year,
                 SUM(listed.entry_catalog = 'discogs') > 0 AS discogs_named,
                 MIN(listed.entry_catalog = 'discogs') AS preferred
          FROM @bae_records::records::artist_list_fragments::PersonListedAlbum(keys: (
                   SELECT shown.shown_person_id AS person_id
                   FROM @bae_records::records::browse_fragments::ShownPerson AS shown
                   WHERE shown.person_id = :artist)) AS listed
          WHERE listed.entry_held_album IS NULL
          GROUP BY listed.entry_holder, listed.entry_section, listed.entry_role,
                   listed.entry_role_words, listed.identity) AS album
    CROSS JOIN @bae_views::artist_list_titles::ArtistListTitle AS title
            ON title.title_list = album.entry_list AND title.title_artist = album.entry_artist
               AND title.title_item = album.entry_item
    GROUP BY album.entry_holder, album.entry_section, album.entry_role, album.entry_role_words
"#
);

// The lists of the catalog artists the artist `artist` shows as links, with
// where each stands, and whether the device has a usable network.
coven::read!(
    PersonListStatesOf(artist: String) {
        state_list: String,
        saved: bool,
        failure: Option<String>,
        covered: bool,
        total: Option<u32>,
        fetched: Option<u32>,
        network_usable: Option<bool>,
    },
    r#"
    SELECT state.state_list, state.saved, state.failure, state.covered, state.total,
           state.fetched, network.network_usable
    FROM @bae_records::records::artist_list_fragments::PersonArtistListStates(keys: (
             SELECT shown.shown_person_id AS person_id
             FROM @bae_records::records::browse_fragments::ShownPerson AS shown
             WHERE shown.person_id = :artist)) AS state
    JOIN @bae_store::network::NetworkUsable AS network ON 1
"#
);

/// One section with albums the library lacks, as [`LackedDiscogsPlaces`] gives
/// it: its role, whether Discogs named one of them, and the Discogs record of
/// the page's person.
pub(super) struct LackedDiscogsPlace {
    role: Option<String>,
    role_words: Option<String>,
    named: bool,
    discogs_artist_id: Option<String>,
}

/// The read of the sections of the page of `artist` with albums the library
/// lacks.
pub(super) fn lacked_discogs_read(artist: &str) -> coven::ReadAs<LackedDiscogsPlace> {
    let statement = LackedDiscogsPlacesParams { artist: artist.to_string() };
    coven::ReadAs::new(statement, |row| LackedDiscogsPlace {
        role: row.section_role,
        role_words: row.section_role_words,
        named: row.first_discogs.is_some(),
        discogs_artist_id: row.discogs_artist_id,
    })
}

/// Where the Discogs data notice under the whole list of the section of the role
/// `role` and `role_words`, or of the *Albums* section where both are none,
/// opens; none where Discogs named no album in it that the library lacks.
pub(super) fn whole_list_discogs_page(
    places: Vec<LackedDiscogsPlace>,
    role: &Option<String>,
    role_words: &Option<String>,
) -> Result<Option<url::Url>, DbError> {
    let place =
        places.into_iter().find(|place| place.role == *role && place.role_words == *role_words);
    match place {
        Some(place) => discogs_page_beside(place.named, place.discogs_artist_id),
        None => Ok(None),
    }
}

/// Follow the listing of the page of `artist`, for a page that lays its albums
/// out as `layout`.
pub(crate) fn subscribe_person_listing(
    store: &Store,
    artist: &str,
    layout: BridgeAlbumLayout,
) -> coven::LiveQuery<BridgePersonListing, DbError> {
    let library = LibrarySectionsOfParams { artist: artist.to_string(), rows: ROWS_SHOWN };
    let works = CatalogWorksCountParams { artist: artist.to_string() };
    let albums = CatalogAlbumCountsParams { artist: artist.to_string() };
    let places = LackedDiscogsPlacesParams { artist: artist.to_string() };
    let states = PersonListStatesOfParams { artist: artist.to_string() };
    let catalog = coven::Both(works, coven::Both(albums, places));
    let reads = coven::Both(coven::Both(library, catalog), states);
    store.subscribe(reads).process(move |((library, (works, (albums, places))), states)| {
        let sections = listed_sections(library, works, albums, places, layout)?;
        let lists = || {
            states.iter().map(|row| ListStanding {
                list_key: &row.state_list,
                saved: row.saved,
                failure: row.failure.as_deref(),
                covered: row.covered,
                // A list with no counts has neither column.
                entries: row
                    .total
                    .zip(row.fetched)
                    .map(|(total, fetched)| ListEntries { total, fetched }),
            })
        };
        let network = states.first().and_then(|row| row.network_usable);
        let state = |kind| list_state(kind, lists(), network);
        let kinds =
            [state(ListedKind::Albums)?, state(ListedKind::Works)?, state(ListedKind::Roles)?];
        let notice = lists_notice(kinds, fetched_share(lists()));
        Ok(BridgePersonListing { sections, notice })
    })
}

/// What one section of a page lists, from the library and from the catalogs.
#[derive(Default)]
struct SectionTally {
    kind: String,
    library: i64,
    /// The rows of the *Works* list that cover the library's first works.
    works_rows: i64,
    listed: i64,
    listed_held: i64,
    /// The place among the catalogs' albums the library lacks of the first
    /// that Discogs named, with the Discogs record of the page's person.
    first_discogs: Option<i64>,
    discogs_artist_id: Option<String>,
}

/// The sections of the page, in its order (albums, works, members, member of,
/// then each role, musicians before production before the rest), with how much
/// of each a page shows that lays its albums out as `layout`.
fn listed_sections(
    library: Vec<LibrarySectionsOfRow>,
    works: Vec<CatalogWorksCountRow>,
    albums: Vec<CatalogAlbumCountsRow>,
    places: Vec<LackedDiscogsPlacesRow>,
    layout: BridgeAlbumLayout,
) -> Result<Vec<BridgeListedSection>, DbError> {
    let mut sections = BTreeMap::<(i64, Option<String>, Option<String>), SectionTally>::new();
    for row in library {
        let at = (row.section_rank, row.section_role, row.section_role_words);
        let tally = sections.entry(at).or_default();
        tally.kind = row.section_kind;
        tally.library = row.section_entries;
        tally.works_rows = row.works_rows;
    }
    // The *Works* section comes second in the page's order, after *Albums*.
    for row in works {
        let tally = sections.entry((1, None, None)).or_default();
        tally.kind = "works".to_string();
        tally.listed = row.listed;
        tally.listed_held = row.listed_held;
    }
    for row in albums {
        let at = (row.section_rank, row.section_role, row.section_role_words);
        let tally = sections.entry(at).or_default();
        tally.kind = row.section_kind;
        tally.listed = row.listed;
        tally.listed_held = row.listed_held;
    }
    sections
        .into_iter()
        .map(|((_, role, role_words), mut tally)| {
            // A place is of a section of albums, which its role names.
            if matches!(tally.kind.as_str(), "albums" | "role") {
                let place = places.iter().find(|place| {
                    place.section_role == role && place.section_role_words == role_words
                });
                if let Some(place) = place {
                    tally.first_discogs = place.first_discogs;
                    tally.discogs_artist_id = place.discogs_artist_id.clone();
                }
            }
            listed_section(tally, role, role_words, layout)
        })
        .collect()
}

/// One section of the listing.
fn listed_section(
    tally: SectionTally,
    role: Option<String>,
    role_words: Option<String>,
    layout: BridgeAlbumLayout,
) -> Result<BridgeListedSection, DbError> {
    let is_works = tally.kind == "works";
    let shows_rows = matches!(tally.kind.as_str(), "works" | "members" | "member_of");
    let kind = crate::reads::person_page::section_kind(tally.kind, role, role_words)?;
    let library = to_u64(tally.library, "a count")?;
    let listed = to_u64(tally.listed, "a count")?;
    let count = library + listed;
    let held = library + to_u64(tally.listed_held, "a count")?;
    let most =
        if shows_rows { to_u64(ROWS_SHOWN, "a count")? } else { albums_shown_at_most(layout) };
    let shown = if is_works {
        works_rows_shown(to_u64(tally.works_rows, "a count")?, library, listed)?
    } else {
        count.min(most)
    };
    let first_discogs = tally.first_discogs.map(|place| to_u64(place, "a place")).transpose()?;
    // The catalogs' albums the library lacks follow the library's and the
    // held ones, so the first of Discogs' is shown when its place after those
    // is.
    let shows_discogs = first_discogs.is_some_and(|place| held + place <= shown);
    let discogs_page = discogs_page_beside(shows_discogs, tally.discogs_artist_id)?;
    Ok(BridgeListedSection {
        kind,
        count,
        held,
        shown,
        most,
        shows_see_all: count > most,
        discogs_page,
    })
}

/// How many rows of the *Works* list a person's page shows: `works_rows`, the
/// rows of the library's first works with their parts, then as many of the
/// `listed` works the catalogs add as the `library` ones leave room for.
pub(super) fn works_rows_shown(works_rows: u64, library: u64, listed: u64) -> Result<u64, DbError> {
    let most = to_u64(ROWS_SHOWN, "a count")?;
    Ok(works_rows + most.saturating_sub(library).min(listed))
}

/// What a page says of the states of its lists: that one could not be read
/// first, as the lists then may stay short, then that one is still being read.
/// A person with a record for some lists has no notice for the others, so only
/// a person with no record for any has the last one. `share` is how much of
/// the lists is fetched, which the page shows while one is being read.
fn lists_notice(states: [ListState; 3], share: Option<f64>) -> Option<BridgeListsNotice> {
    if states.contains(&ListState::Unreachable) {
        Some(BridgeListsNotice::Unreachable)
    } else if states.contains(&ListState::NotAnswered) {
        Some(BridgeListsNotice::Fetching { share })
    } else {
        states
            .iter()
            .all(|state| *state == ListState::NoRecord)
            .then_some(BridgeListsNotice::NoRecord)
    }
}

#[cfg(test)]
#[path = "sections_tests.rs"]
mod tests;
