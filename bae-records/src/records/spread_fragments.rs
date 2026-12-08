//! Records' rows that other crates' fragments join to, one row of a table
//! each. The columns are read by the joins' SQL, and no Rust code reads them.

coven::fragment!(
    PersonRow complete,
    r#"
    SELECT artist.id AS person_id, artist.name, artist.sort_name, artist.musicbrainz_artist_id,
           artist.discogs_artist_id
    FROM people AS artist
"#
);

coven::fragment!(
    AlbumPersonRow complete,
    r#"
    SELECT credit.album_id, credit.person_id, credit.credit_key
    FROM album_people AS credit
"#
);

coven::fragment!(
    PersonCreditName complete,
    r#"
    SELECT credit.person_id, credit.name_key, credit.name
    FROM person_credits AS credit
"#
);

coven::fragment!(
    ReleaseFileRow complete,
    r#"
    SELECT file.release_id, file.id AS file_id, file.original_filename, file.content_type,
           file.file AS stored_file
    FROM release_files AS file
"#
);

coven::fragment!(
    HeldPressing complete,
    r#"
    SELECT held.catalog, held.key
    FROM release_records AS held
    WHERE held.kind = 'pressing'
"#
);

coven::fragment!(
    TrackRow complete,
    r#"
    SELECT track.id AS track_id, track.release_id, track.position, track.title,
           track.duration_ms
    FROM tracks AS track
"#
);
