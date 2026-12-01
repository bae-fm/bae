//! The credit resolutions' rows that other domains' fragments spread to reach
//! them.

coven::fragment!(
    StoredCreditAnswers { artist: Option<String> },
    r#"
    SELECT resolution.name_key, resolution.musicbrainz_artist_id, resolution.discogs_artist_id,(
        SELECT json_object('artist_id', named.artist_id, 'name', named.name,
            'sort_name', named.sort_name, 'musicbrainz_artist_id', named.musicbrainz_artist_id,
            'discogs_artist_id', named.discogs_artist_id)
        FROM import_credit_resolution_artist AS named
        WHERE named.resolution = resolution.id
    ) AS artist
    FROM import_credit_resolution AS resolution
"#
);
