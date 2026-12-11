//! The page each name a list of credits shows opens, which the artist and
//! composer lists decide.

// The page each name the lists show opens: the artist's page for an artist the
// artist list shows, else the composer's for one the composer list shows. A
// name in neither list opens the artist's page.
coven::fragment!(
    PersonPages { person_id: sql, page: sql, picture: sql },
    r#"
    SELECT listing.person_id AS person_id, 'artist' AS page, image.version AS picture
    FROM artist_listing AS listing
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = listing.person_id
    UNION ALL
    SELECT composer.person_id, 'composer', image.version
    FROM composer_listing AS composer
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = composer.person_id
    WHERE composer.person_id NOT IN (SELECT person_id FROM artist_listing)
"#
);
