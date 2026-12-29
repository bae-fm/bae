//! What the reads of the lacked albums' pages spread (§2.3, "A lacked album's page"): what
//! the lists say of an album, what bae keeps of it, and whether this device's last read of it
//! failed.

// What the catalogs' lists say of the album `item_key`, in MusicBrainz's words where it has
// any.
coven::fragment!(
    ListedAlbumHead complete(item_key: String) {
        listed_title: String,
        listed_year: Option<u32>,
        listed_credit: Option<String>,
        listed_cover: Option<String>
    },
    r#"
    SELECT item.title AS listed_title, item.year AS listed_year, item.credit AS listed_credit,
           item.cover_url AS listed_cover
    FROM artist_list_items AS item
    WHERE item.release_group = :item_key
       OR (item.release_group IS NULL AND item.item_key = :item_key)
    ORDER BY item.list_key = 'discogs', item.list_key, item.artist_key, item.item_key
    LIMIT 1
"#
);

// The page bae keeps of the lacked album `item_key`; no row while it keeps none.
coven::fragment!(
    KeptLackedAlbum complete(item_key: String) {
        kept_title: String,
        kept_year: Option<i32>,
        discogs_page: Option<String>
    },
    r#"
    SELECT kept.title AS kept_title, kept.year AS kept_year, kept.discogs_page
    FROM lacked_albums AS kept
    WHERE kept.item_key = :item_key
"#
);

// Each credit of the lacked album `item_key`, with the artist it shows after merges, the
// name it prints and, for a role, the section of Details that lists it.
coven::fragment!(
    KeptLackedAlbumCredit complete(item_key: String) {
        credit_ordinal: i64,
        credit_track: Option<i64>,
        credit_person_id: String,
        credit_person_name: String,
        credit_name: Option<String>,
        credit_join: Option<String>,
        credit_role: Option<String>,
        credit_role_words: Option<String>,
        credit_qualifiers: Option<String>,
        credit_section: Option<String>
    },
    r#"
    SELECT credit.ordinal AS credit_ordinal, credit.track AS credit_track,
           person.id AS credit_person_id, person.name AS credit_person_name,
           credit.name AS credit_name, credit.join_phrase AS credit_join,
           credit.role AS credit_role, credit.role_words AS credit_role_words,
           credit.qualifiers AS credit_qualifiers,
           CASE WHEN credit.role IS NOT NULL THEN
               COALESCE((SELECT part.section FROM credit_role_sections AS part
                         WHERE part.role = credit.role), 'other')
           END AS credit_section
    FROM lacked_album_credits AS credit
    JOIN person_shown_as AS shown ON shown.person_id = credit.person_id
    JOIN people AS person ON person.id = shown.shown_person_id
    WHERE credit.item_key = :item_key
"#
);

// Each track of the lacked album `item_key`.
coven::fragment!(
    KeptLackedAlbumTrack complete(item_key: String) {
        kept_track: i64,
        kept_medium: i64,
        kept_position: Option<String>,
        kept_track_title: String,
        kept_duration_ms: Option<i64>
    },
    r#"
    SELECT track.track AS kept_track, track.medium AS kept_medium,
           track.position AS kept_position, track.title AS kept_track_title,
           track.duration_ms AS kept_duration_ms
    FROM lacked_album_tracks AS track
    WHERE track.item_key = :item_key
"#
);

// Each work that a track of the lacked album `item_key` performs, with each of its writers
// as the artist they show after merges; one row for a work with no writer. `work_held` is the
// work the library holds of it.
coven::fragment!(
    KeptLackedAlbumWork complete(item_key: String) {
        work_track: i64,
        work_position: i64,
        work_key: String,
        work_title: String,
        writer_position: Option<i64>,
        writer_id: Option<String>,
        writer_name: Option<String>,
        work_held: Option<String>
    },
    r#"
    SELECT performed.track AS work_track, performed.position AS work_position,
           performed.work_key, performed.title AS work_title,
           wrote.position AS writer_position, person.id AS writer_id,
           person.name AS writer_name,
           (SELECT MIN(held.id) FROM works AS held
            WHERE held.musicbrainz_work_id = performed.work_key) AS work_held
    FROM lacked_album_works AS performed
    LEFT JOIN lacked_album_work_people AS wrote
           ON wrote.item_key = performed.item_key AND wrote.work_key = performed.work_key
    LEFT JOIN person_shown_as AS shown ON shown.person_id = wrote.person_id
    LEFT JOIN people AS person ON person.id = shown.shown_person_id
    WHERE performed.item_key = :item_key
"#
);

// Each catalog record of the lacked album `item_key`.
coven::fragment!(
    KeptLackedAlbumRecord complete(item_key: String) {
        record_catalog: String,
        record_key: String,
        record_album_key: Option<String>,
        record_kind: String
    },
    r#"
    SELECT record.catalog AS record_catalog, record.key AS record_key,
           record.album_key AS record_album_key, record.kind AS record_kind
    FROM lacked_album_records AS record
    WHERE record.item_key = :item_key
"#
);

// The album the library holds of the lacked album `item_key`, as a person's listing
// matches it; null while the library lacks it.
coven::fragment!(
    LackedAlbumHeld complete(item_key: String) { held_album: Option<String> },
    r#"
    SELECT (SELECT MIN(held.held_album) FROM artist_list_items AS item
            CROSS JOIN artist_list_item_held AS held
                    ON held.list_key = item.list_key AND held.artist_key = item.artist_key
                       AND held.item_key = item.item_key
            WHERE item.release_group = :item_key
               OR (item.release_group IS NULL AND item.item_key = :item_key)) AS held_album
"#
);

// Why this device's last read of the lacked album `item_key` did not keep it, and the
// catalog that failed; both null where it did not fail.
coven::fragment!(
    LackedAlbumReadFailure complete(item_key: String) {
        failure: Option<String>,
        failed_catalog: Option<String>
    },
    r#"
    SELECT (SELECT failure FROM lacked_album_failures WHERE item_key = :item_key) AS failure,
           (SELECT catalog FROM lacked_album_failures WHERE item_key = :item_key)
           AS failed_catalog
"#
);
