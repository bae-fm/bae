//! What the reads of the lists bae saves of catalog artists give the rest of
//! bae (§2.3, "A person's page"): what the catalogs list for a person, which
//! of it the library holds, and whether each list is saved whole.

use bae_catalogs::artist_lists::{ArtistList, ListEntries};
use bae_store::DbError;

/// What a catalog lists for a person that bae tells the state of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListedKind {
    /// The albums the person made.
    Albums,
    /// The works the person wrote.
    Works,
    /// The person's roles on albums.
    Roles,
}

impl ListedKind {
    /// The lists that answer this kind.
    fn lists(self) -> &'static [ArtistList] {
        match self {
            Self::Albums => &[ArtistList::MusicBrainzAlbums, ArtistList::Discogs],
            Self::Works => &[ArtistList::MusicBrainzWorks],
            Self::Roles => &[ArtistList::MusicBrainzRoles, ArtistList::Discogs],
        }
    }
}

/// Whether what the catalogs list for a person is saved whole, and if not,
/// why.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ListState {
    /// Each list of the kind that bae can ask for is saved, or is of an artist
    /// that the mirror picked doesn't have.
    Whole,
    /// A list of the kind has not been answered whole yet.
    NotAnswered,
    /// A catalog could not be reached, or asks for a key bae has none of.
    Unreachable,
    /// The person links no record of a catalog that lists the kind.
    NoRecord,
}

/// Where one of a person's lists stands, as [`PersonArtistListStates`] gives
/// it.
#[derive(Debug, Clone, Copy)]
pub struct ListStanding<'a> {
    pub list_key: &'a str,
    /// Whether the list is saved whole.
    pub saved: bool,
    /// Why this device's last call of it failed.
    pub failure: Option<&'a str>,
    /// Whether the person's batch covers it: this device is reading it, or
    /// counts it.
    pub covered: bool,
    /// What the batch counts of it, once a call of it has answered.
    pub entries: Option<ListEntries>,
}

/// How much of a person's batch is fetched, from the standing of each of their
/// lists: the entries fetched of the entries in all the lists of the batch.
/// None until each of them has answered once, and while they have no entry.
/// A list held for a key, or because the mirror has no such artist, is left
/// out, and so is a saved list whose new read failed before it answered, so
/// the share waits for the answer of none of them.
pub fn fetched_share<'a>(lists: impl Iterator<Item = ListStanding<'a>>) -> Option<f64> {
    let needs_key = super::artist_lists::ListFailure::NeedsKey.key();
    let no_record = super::artist_lists::ListFailure::NoRecord.key();
    let (mut total, mut fetched) = (0, 0);
    for list in lists {
        let unanswered_again = list.saved && list.entries.is_none() && list.failure.is_some();
        let left_out =
            list.failure == Some(needs_key) || list.failure == Some(no_record) || unanswered_again;
        if !list.covered || left_out {
            continue;
        }
        let entries = list.entries?;
        total += u64::from(entries.total);
        // A later page may answer a smaller count than the calls before it
        // answered entries.
        fetched += u64::from(entries.fetched.min(entries.total));
    }
    (total > 0).then(|| fetched as f64 / total as f64)
}

/// The state of `kind` from the standing of a person's lists. A list whose
/// catalog asks for a key that bae has none of counts only when the kind has no
/// other list. A list of an artist that the mirror doesn't have lacks nothing
/// that bae can tell of, so it counts as answered. While `network_usable` says the device has no usable network, a
/// list not saved is unreachable.
pub fn list_state<'a>(
    kind: ListedKind,
    lists: impl Iterator<Item = ListStanding<'a>>,
    network_usable: Option<bool>,
) -> Result<ListState, DbError> {
    let needs_key = super::artist_lists::ListFailure::NeedsKey.key();
    let no_record = super::artist_lists::ListFailure::NoRecord.key();
    let (mut wanted, mut askable, mut saved, mut failed) = (false, false, true, false);
    for ListStanding { list_key: key, saved: kept, failure, .. } in lists {
        let list = ArtistList::from_key(key)
            .ok_or_else(|| DbError::unreadable("a saved list", key.to_owned()))?;
        if !kind.lists().contains(&list) {
            continue;
        }
        wanted = true;
        if !kept && failure == Some(needs_key) {
            continue;
        }
        askable = true;
        if failure == Some(no_record) {
            continue;
        }
        saved &= kept;
        failed |= !kept && (failure.is_some() || network_usable == Some(false));
    }
    Ok(match (wanted, askable) {
        (false, _) => ListState::NoRecord,
        (true, false) => ListState::Unreachable,
        (true, true) if saved => ListState::Whole,
        (true, true) if failed => ListState::Unreachable,
        (true, true) => ListState::NotAnswered,
    })
}

// The lists of the catalog artists that each person of `keys` links, each a
// person as they show after merges.
coven::fragment!(
    PersonArtistLists with keys(person_id TEXT) {
        lists_holder: sql,
        list_key: sql,
        artist_key: sql,
        list_order: sql
    },
    r#"
    SELECT person.id AS lists_holder, kind.list_key,
           CASE kind.catalog WHEN 'musicbrainz' THEN person.musicbrainz_artist_id
                ELSE person.discogs_artist_id END AS artist_key,
           kind.list_order
    FROM keys
    CROSS JOIN people AS person ON person.id = keys.person_id
    CROSS JOIN artist_list_kinds AS kind
    WHERE CASE kind.catalog WHEN 'musicbrainz' THEN person.musicbrainz_artist_id
               ELSE person.discogs_artist_id END IS NOT NULL
"#
);

// Each of those lists, with whether it is saved whole, why this device's last
// call of it failed, whether the batch covers it, and what the batch counts of
// it.
coven::fragment!(
    PersonArtistListStates with keys(person_id TEXT) {
        state_list: sql,
        saved: sql,
        failure: sql,
        covered: sql,
        total: sql,
        fetched: sql
    },
    r#"
    SELECT wanted.list_key AS state_list,
           EXISTS (SELECT 1 FROM artist_lists_saved AS kept
                   WHERE kept.list_key = wanted.list_key
                     AND kept.artist_key = wanted.artist_key) AS saved,
           queued.failure,
           queued.list_key IS NOT NULL OR counted.list_key IS NOT NULL AS covered,
           counted.total, counted.fetched
    FROM @crate::records::artist_list_fragments::PersonArtistLists(keys: (SELECT * FROM keys)) AS wanted
    LEFT JOIN artist_list_queue AS queued
           ON queued.list_key = wanted.list_key AND queued.artist_key = wanted.artist_key
    LEFT JOIN artist_list_batch AS counted
           ON counted.list_key = wanted.list_key AND counted.artist_key = wanted.artist_key
"#
);

// Each library work with the MusicBrainz id a list names it by.
coven::fragment!(
    LibraryWorkByCatalogId { held_work: sql, held_key: sql },
    r#"
    SELECT work.id AS held_work, work.musicbrainz_work_id AS held_key FROM works AS work
"#
);

// Each work that the lists give each person of `keys`, one row for each, with
// the item's list row and the work the library holds under its MusicBrainz id.
// `identity` is that id. `parent_lacked` says that the work is a part of
// another work of the same list that the library lacks. Only the list of works
// has works, so these rows need no list's sections. CROSS JOIN keeps the
// person's records the outer loop.
coven::fragment!(
    PersonListedWork with keys(person_id TEXT) {
        entry_holder: sql,
        entry_list: sql,
        entry_artist: sql,
        identity: sql,
        entry_title: sql,
        entry_year: sql,
        entry_credit: sql,
        entry_held_work: sql,
        parent_lacked: sql
    },
    r#"
    SELECT wanted.lists_holder AS entry_holder, item.list_key AS entry_list,
           item.artist_key AS entry_artist, item.item_key AS identity,
           item.title AS entry_title, item.year AS entry_year, item.credit AS entry_credit,
           (SELECT MIN(work.id) FROM works AS work
            WHERE work.musicbrainz_work_id = item.item_key) AS entry_held_work,
           item.part_of IS NOT NULL AND EXISTS (
               SELECT 1 FROM artist_list_items AS parent
               WHERE parent.list_key = item.list_key AND parent.artist_key = item.artist_key
                 AND parent.item_key = item.part_of)
               AND NOT EXISTS (
                   SELECT 1 FROM works AS held
                   WHERE held.musicbrainz_work_id = item.part_of) AS parent_lacked
    FROM @crate::records::artist_list_fragments::PersonArtistLists(keys: (SELECT * FROM keys)) AS wanted
    CROSS JOIN artist_list_items AS item
            ON item.list_key = wanted.list_key AND item.artist_key = wanted.artist_key
    WHERE wanted.list_key = 'musicbrainz_works'
"#
);

// Each section of albums that each catalog's list gives each person of `keys`
// an item in, one row for each, with the item's list row and the album the
// library holds of it. `entry_role` and `entry_role_words` are empty outside
// role sections. `identity` tells one album from another across the lists: two
// catalogs' rows of one release group are one.
//
// Only the list of works has works, so these rows pass none of it. Each `IN`
// of the rank is one list that SQLite makes once, where a subquery
// for a row's role would scan the roles for each row. CROSS JOIN keeps the
// person's records the outer loop.
coven::fragment!(
    PersonListedAlbum with keys(person_id TEXT) {
        entry_holder: sql,
        entry_list: sql,
        entry_artist: sql,
        entry_item: sql,
        entry_section: sql,
        entry_role: sql,
        entry_role_words: sql,
        entry_rank: sql,
        identity: sql,
        entry_catalog: sql,
        entry_title: sql,
        entry_year: sql,
        entry_credit: sql,
        entry_cover: sql,
        entry_held_album: sql
    },
    r#"
    SELECT wanted.lists_holder AS entry_holder, item.list_key AS entry_list,
           item.artist_key AS entry_artist, item.item_key AS entry_item,
           listed.section AS entry_section, listed.role AS entry_role,
           listed.role_words AS entry_role_words,
           CASE
               WHEN listed.section = 'albums' THEN 0
               WHEN listed.role IN (SELECT part.role FROM credit_role_sections AS part
                                    WHERE part.section = 'musicians') THEN 4
               WHEN listed.role IN (SELECT part.role FROM credit_role_sections AS part
                                    WHERE part.section = 'production') THEN 5
               ELSE 6
           END AS entry_rank,
           COALESCE(item.release_group, item.item_key) AS identity,
           CASE item.list_key WHEN 'discogs' THEN 'discogs' ELSE 'musicbrainz' END AS entry_catalog,
           item.title AS entry_title, item.year AS entry_year, item.credit AS entry_credit,
           item.cover_url AS entry_cover,
           held.held_album AS entry_held_album
    FROM @crate::records::artist_list_fragments::PersonArtistLists(keys: (SELECT * FROM keys)) AS wanted
    CROSS JOIN artist_list_items AS item
            ON item.list_key = wanted.list_key AND item.artist_key = wanted.artist_key
    LEFT JOIN artist_list_item_held AS held
           ON held.list_key = item.list_key AND held.artist_key = item.artist_key
              AND held.item_key = item.item_key
    CROSS JOIN artist_list_sections AS listed
            ON listed.list_key = item.list_key AND listed.artist_key = item.artist_key
               AND listed.item_key = item.item_key
    WHERE wanted.list_key <> 'musicbrainz_works'
"#
);
