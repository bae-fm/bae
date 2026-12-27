//! The credit resolutions' rows that other domains' fragments spread to reach
//! them.

// Each stored answer by its credit: `credit` is the credit's folded name and
// catalog ids as the one JSON array the table's unique index is over.
coven::fragment!(
    StoredCreditAnswers {
        credit: sql,
        artist: sql,
        discogs_artist_id: sql,
        musicbrainz_artist_id: sql,
        name_key: sql
    },
    r#"
    SELECT json_array(resolution.name_key, resolution.musicbrainz_artist_id,
            resolution.discogs_artist_id) AS credit, resolution.name_key, resolution.musicbrainz_artist_id, resolution.discogs_artist_id,(
        SELECT json_object('person_id', named.person_id, 'name', named.name,
            'sort_name', named.sort_name, 'musicbrainz_artist_id', named.musicbrainz_artist_id,
            'discogs_artist_id', named.discogs_artist_id)
        FROM import_credit_resolution_person AS named
        WHERE named.resolution = resolution.id
    ) AS artist
    FROM import_credit_resolution AS resolution
"#
);
