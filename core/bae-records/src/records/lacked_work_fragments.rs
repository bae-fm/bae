//! What the reads of the lacked works' pages spread (§2.3, "A lacked work's page"): the
//! title the lists, another work's page or a lacked album's page give the work, what bae keeps of it, and whether
//! this device's last read of it failed.

// The title the catalogs' lists give the work `work_key`.
coven::fragment!(
    ListedWorkTitle complete(work_key: String) { listed_title: String },
    r#"
    SELECT item.title AS listed_title
    FROM artist_list_items AS item
    WHERE item.list_key = 'musicbrainz_works' AND item.item_key = :work_key
    ORDER BY item.artist_key
    LIMIT 1
"#
);

// The title that the page of a work gives its part `work_key`.
coven::fragment!(
    LackedPartTitle complete(work_key: String) { part_title: String },
    r#"
    SELECT part.title AS part_title
    FROM lacked_work_parts AS part
    WHERE part.part_key = :work_key
    ORDER BY part.work_key
    LIMIT 1
"#
);

// The title that the page of a lacked album gives the work `work_key` one of its tracks
// performs.
coven::fragment!(
    LackedAlbumWorkTitle complete(work_key: String) { album_work_title: String },
    r#"
    SELECT performed.title AS album_work_title
    FROM lacked_album_works AS performed
    WHERE performed.work_key = :work_key
    ORDER BY performed.item_key, performed.track, performed.position
    LIMIT 1
"#
);

// The page bae keeps of the lacked work `work_key`; no row while it keeps none.
coven::fragment!(
    KeptLackedWork complete(work_key: String) {
        kept_title: String,
        work_type: Option<String>
    },
    r#"
    SELECT kept.title AS kept_title, kept.work_type
    FROM lacked_works AS kept
    WHERE kept.work_key = :work_key
"#
);

// Each writer's credit on the lacked work `work_key`, with the artist it shows after merges
// and the name it prints.
coven::fragment!(
    KeptLackedWorkPerson complete(work_key: String) {
        writer_position: i64,
        writer_id: String,
        writer_person_name: String,
        writer_name: Option<String>,
        writer_role: String,
        writer_role_words: Option<String>,
        writer_qualifiers: String
    },
    r#"
    SELECT wrote.position AS writer_position, person.id AS writer_id,
           person.name AS writer_person_name, wrote.name AS writer_name,
           wrote.role AS writer_role, wrote.role_words AS writer_role_words,
           wrote.qualifiers AS writer_qualifiers
    FROM lacked_work_people AS wrote
    JOIN person_shown_as AS shown ON shown.person_id = wrote.person_id
    JOIN people AS person ON person.id = shown.shown_person_id
    WHERE wrote.work_key = :work_key
"#
);

// Each part of the lacked work `work_key`, with the writers the lists print for it and the
// work the library holds of it.
coven::fragment!(
    KeptLackedWorkPart complete(work_key: String) {
        part_position: i64,
        part_key: String,
        part_title: String,
        part_credit: Option<String>,
        part_held_work: Option<String>
    },
    r#"
    SELECT part.position AS part_position, part.part_key, part.title AS part_title,
           (SELECT item.credit FROM artist_list_items AS item
            WHERE item.list_key = 'musicbrainz_works' AND item.item_key = part.part_key
            ORDER BY item.artist_key LIMIT 1) AS part_credit,
           (SELECT MIN(held.id) FROM works AS held
            WHERE held.musicbrainz_work_id = part.part_key) AS part_held_work
    FROM lacked_work_parts AS part
    WHERE part.work_key = :work_key
"#
);

// The work the library holds of the lacked work `work_key`; null while the library lacks
// it.
coven::fragment!(
    LackedWorkHeld complete(work_key: String) { held_work: Option<String> },
    r#"
    SELECT (SELECT MIN(work.id) FROM works AS work
            WHERE work.musicbrainz_work_id = :work_key) AS held_work
"#
);

// Why this device's last read of the lacked work `work_key` did not keep it; null where it
// did not fail.
coven::fragment!(
    LackedWorkReadFailure complete(work_key: String) { failure: Option<String> },
    r#"
    SELECT (SELECT failure FROM lacked_work_failures WHERE work_key = :work_key) AS failure
"#
);
