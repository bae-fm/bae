//! The page each credit opens, including people credited outside the lists.

coven::fragment!(
    PersonPages { person_id: sql, page: sql, picture: sql },
    r#"
    SELECT person.person_id,
           CASE WHEN artist.person_id IS NULL AND composer.person_id IS NOT NULL
                THEN 'composer' ELSE 'artist' END AS page,
           image.version AS picture
    FROM @bae_records::records::browse_fragments::PersonRecord AS person
    LEFT JOIN artist_listing AS artist ON artist.person_id = person.person_id
    LEFT JOIN composer_listing AS composer ON composer.person_id = person.person_id
    LEFT JOIN @bae_records::records::files::PersonImageVersion AS image
           ON image.id = person.person_id
"#
);
