//! What the reads of the lists bae saves of catalog artists give the rest of
//! bae (§2.3, "A person's page"): what the catalogs list for a person, which
//! of it the library holds, and whether each list is saved whole.

use bae_catalogs::artist_lists::ArtistList;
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
    /// Each list of the kind that bae can ask for is saved.
    Whole,
    /// A list of the kind has not been answered whole yet.
    NotAnswered,
    /// A catalog could not be reached, or asks for a key bae has none of.
    Unreachable,
    /// The person links no record of a catalog that lists the kind.
    NoRecord,
}

/// The state of `kind` from the states of a person's lists
/// ([`PersonArtistListStates`]): each list's key, whether it is saved and why
/// its last call failed. A list whose catalog asks for a key that bae has none
/// of counts only when the kind has no other list. While `network_usable` says
/// the device has no usable network, a list not saved is unreachable.
pub fn list_state<'a>(
    kind: ListedKind,
    states: impl Iterator<Item = (&'a str, bool, Option<&'a str>)>,
    network_usable: Option<bool>,
) -> Result<ListState, DbError> {
    let needs_key = super::artist_lists::ListFailure::NeedsKey.key();
    let (mut wanted, mut askable, mut saved, mut failed) = (false, false, true, false);
    for (key, kept, failure) in states {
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

// Each of those lists, with whether it is saved whole and why this device's
// last call of it failed.
coven::fragment!(
    PersonArtistListStates with keys(person_id TEXT) {
        state_holder: sql,
        state_list: sql,
        saved: sql,
        failure: sql
    },
    r#"
    SELECT wanted.lists_holder AS state_holder, wanted.list_key AS state_list,
           EXISTS (SELECT 1 FROM artist_lists_saved AS kept
                   WHERE kept.list_key = wanted.list_key
                     AND kept.artist_key = wanted.artist_key) AS saved,
           queued.failure
    FROM @crate::records::artist_list_fragments::PersonArtistLists(keys: (SELECT * FROM keys)) AS wanted
    LEFT JOIN artist_list_queue AS queued
           ON queued.list_key = wanted.list_key AND queued.artist_key = wanted.artist_key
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
// The library holds the album by the release records of the release group, or
// of a Discogs page that a listed row of the group names, so that each row of
// one album finds the same one; an item of no group, by its own Discogs page.
// CROSS JOIN keeps the person's records the outer loop. A `+` takes a column's
// affinity away, so that the index of release records by album key answers the
// lookup.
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
           CASE listed.section
               WHEN 'albums' THEN 0
               ELSE 4 + CASE COALESCE((SELECT part.section FROM credit_role_sections AS part
                                       WHERE part.role = listed.role), 'other')
                            WHEN 'musicians' THEN 0 WHEN 'production' THEN 1 ELSE 2 END
           END AS entry_rank,
           COALESCE(item.release_group, item.item_key) AS identity,
           CASE item.list_key WHEN 'discogs' THEN 'discogs' ELSE 'musicbrainz' END AS entry_catalog,
           item.title AS entry_title, item.year AS entry_year, item.credit AS entry_credit,
           item.cover_url AS entry_cover,
           COALESCE(
               (SELECT MIN(release.album_id)
                FROM release_records AS record
                CROSS JOIN releases AS release ON release.id = record.release_id
                WHERE record.catalog = 'musicbrainz'
                  AND (CASE WHEN record.kind = 'album' THEN record.key ELSE record.album_key END)
                      = +item.release_group),
               (SELECT MIN(release.album_id)
                FROM artist_list_items AS linked
                CROSS JOIN release_records AS record
                        ON record.catalog = 'discogs'
                           AND (CASE WHEN record.kind = 'album' THEN record.key
                                     ELSE record.album_key END) = +linked.discogs_master
                CROSS JOIN releases AS release ON release.id = record.release_id
                WHERE linked.release_group = item.release_group),
               (SELECT MIN(release.album_id)
                FROM artist_list_items AS linked
                CROSS JOIN release_records AS record
                        ON record.catalog = 'discogs' AND record.kind = 'pressing'
                           AND record.key = linked.discogs_release
                CROSS JOIN releases AS release ON release.id = record.release_id
                WHERE linked.release_group = item.release_group),
               (SELECT MIN(release.album_id)
                FROM release_records AS record
                CROSS JOIN releases AS release ON release.id = record.release_id
                WHERE record.catalog = 'discogs'
                  AND (CASE WHEN record.kind = 'album' THEN record.key ELSE record.album_key END)
                      = +item.discogs_master),
               (SELECT MIN(release.album_id)
                FROM release_records AS record
                CROSS JOIN releases AS release ON release.id = record.release_id
                WHERE record.catalog = 'discogs' AND record.kind = 'pressing'
                  AND record.key = item.discogs_release)) AS entry_held_album
    FROM @crate::records::artist_list_fragments::PersonArtistLists(keys: (SELECT * FROM keys)) AS wanted
    CROSS JOIN artist_list_items AS item
            ON item.list_key = wanted.list_key AND item.artist_key = wanted.artist_key
    CROSS JOIN artist_list_sections AS listed
            ON listed.list_key = item.list_key AND listed.artist_key = item.artist_key
               AND listed.item_key = item.item_key
    WHERE listed.section <> 'works'
"#
);
