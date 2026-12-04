//! What library search finds of albums and artists (§2.3), as fragments that
//! read the search tables' indexes.

// The ids of the artists library search finds (§2.3) for the search pattern
// `pattern` (see [`bae_util::search_text::search_pattern`]), none for no
// pattern: those whose name or sort name holds it, and the artist each other
// printed name holding it shows as. Each part reads its search table's index;
// the artist picker finds by these too.
coven::fragment!(
    ArtistsFound(pattern: Option<String>) { person_id: Option<String> },
    r#"
    SELECT named.person_id FROM artist_search AS named WHERE named.name GLOB :pattern
    UNION
    SELECT sorted.person_id FROM artist_search AS sorted WHERE sorted.sort_name GLOB :pattern
    UNION
    SELECT other.matched_person_id
    FROM @crate::album_search::MatchedOtherName(pattern: :pattern) AS other
"#
);

// For each shown artist the search pattern `pattern` finds by one of its other
// printed names, the first such name by its printed form (an artist merged
// into it contributes its names too): the name that explains why the artist
// was found. `ArtistsFound` finds an artist by its other names through this,
// so the picker's "Also credited as" names the match that found it.
coven::fragment!(
    MatchedOtherName(pattern: Option<String>) {
        matched_person_id: String,
        matched_name: String
    },
    r#"
    SELECT shown.shown_person_id AS matched_person_id, MIN(printed.name) AS matched_name
    FROM artist_credit_search AS matched
    JOIN @bae_records::records::browse_fragments::ShownPerson AS shown
      ON shown.person_id = matched.person_id
    JOIN @bae_records::records::spread_fragments::PersonCreditName AS printed
      ON printed.person_id = matched.person_id AND printed.name_key = matched.name_key
    WHERE matched.name GLOB :pattern
    GROUP BY shown.shown_person_id
"#
);

// The ids of the albums library search finds (§2.3) for the search pattern
// `pattern` (see [`bae_util::search_text::search_pattern`]), none for no
// pattern: those whose title, or the name of an artist one of whose credits
// shows or the other name a credit prints, holds it. Each part reads its search
// table's index, so the read costs what the search finds. An album two parts
// find is listed twice, so the list is only read through `IN` or `DISTINCT`.
coven::fragment!(
    AlbumsFound(pattern: Option<String>) { album_id: Option<String> },
    r#"
    SELECT titled.album_id FROM album_search AS titled WHERE titled.title GLOB :pattern
    UNION ALL
    SELECT credit.album_id
    FROM artist_search AS matched_person
    JOIN @bae_records::records::browse_fragments::ShownPerson AS shown
      ON shown.shown_person_id = matched_person.person_id
    JOIN @bae_records::records::spread_fragments::AlbumPersonRow AS credit
      ON credit.person_id = shown.person_id
    WHERE matched_person.name GLOB :pattern
    UNION ALL
    SELECT credit.album_id
    FROM artist_credit_search AS matched_credit
    JOIN @bae_records::records::spread_fragments::AlbumPersonRow AS credit
      ON credit.person_id = matched_credit.person_id
     AND credit.credit_key = matched_credit.name_key
    WHERE matched_credit.name GLOB :pattern
"#
);
