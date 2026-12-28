//! The source releases' rows that other domains' statements spread to reach
//! them.

coven::fragment!(
    LinkedAlbumGroup on import_candidate_release_link {
        source_group_id: sql
    },
    r#"
    SELECT release.source_group_id
    FROM source_release AS release
    WHERE release.catalog = @parent.source AND release.release_id = @parent.release_id
"#);

coven::fragment!(
    MatchAlbumFirstYear on import_candidate_match {
        album_first_year: sql
    },
    r#"
    SELECT release.album_first_year
    FROM source_release AS release
    WHERE release.catalog = @parent.source AND release.release_id = @parent.release_id
"#);

// The page on Discogs that has the values each stored release took from
// Discogs, NULL where it took none.
coven::fragment!(
    ReleaseDiscogsPage complete { discogs_page: Option<String> },
    r#"
    SELECT release.catalog AS page_catalog, release.release_id AS page_release_id,
           release.discogs_page
    FROM source_release AS release
"#
);

// The own albums of each stored release `listed` names, in the order
// surfaces list them by `ord`: the one its catalog files it under, then those
// its records name, in their catalogs' order. The read starts from `listed`, so
// it reads none of the other stored releases.
coven::fragment!(
    OwnAlbums with listed(at INTEGER, catalog TEXT, release_id TEXT) {
        at: sql,
        catalog: sql,
        release_id: sql,
        ord: sql,
        album_catalog: sql,
        album_key: sql
    },
    r#"
    SELECT listed.at, release.catalog, release.release_id, 0 AS ord,
           release.catalog AS album_catalog, release.source_group_id AS album_key
    FROM listed
    CROSS JOIN source_release AS release
        ON release.catalog = listed.catalog AND release.release_id = listed.release_id
    WHERE release.source_group_id IS NOT NULL
    UNION ALL
    SELECT listed.at, record.catalog, record.release_id,
           1 + bae_catalog_rank(record.record_catalog) AS ord,
           record.record_catalog AS album_catalog,
           record.own_album_key AS album_key
    FROM listed
    CROSS JOIN source_release_record AS record
        ON record.catalog = listed.catalog AND record.release_id = listed.release_id
    WHERE record.own_album_key IS NOT NULL
"#
);

// The stored releases that have one of `albums` among their own albums, as
// [`OwnAlbums`] lists them. The read starts from the albums, so it reads none
// of the other stored releases.
coven::fragment!(
    ReleasesOfAlbums with albums(catalog TEXT, key TEXT) { catalog: sql, release_id: sql },
    r#"
    SELECT release.catalog, release.release_id
    FROM albums
    CROSS JOIN source_release AS release
        ON release.catalog = albums.catalog AND release.source_group_id = albums.key
    UNION
    SELECT record.catalog, record.release_id
    FROM albums
    CROSS JOIN source_release_record AS record
        ON record.record_catalog = albums.catalog AND record.own_album_key = albums.key
"#
);
