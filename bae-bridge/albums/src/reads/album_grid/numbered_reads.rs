//! The reads over the album grid's cards numbered in its order, flat or
//! grouped by artist: where an album's card is, the albums between two cards,
//! chosen albums in the grid's order and every album. Each numbers the whole
//! grid, so the sort it sorts by first is a parameter too.

// Where the card of `cards`, a JSON array of one card, is in the flat grid. No
// row when the grid shows no card of its album.
coven::read!(
    FlatAlbumPlaceRead(
        first: String,
        second: String,
        third: String,
        fourth: String,
        cards: String
    ) {
        position: u64,
        section_id: Option<String>
    }
    record Option<BridgeAlbumPlace> { position, section_id },
    r#"
    SELECT numbered.position, numbered.section_id
    FROM @crate::reads::album_grid::order_fragments::RequestedCards(cards: :cards) AS requested
    CROSS JOIN @crate::reads::album_grid::order_fragments::FlatAlbumCards(
             first: :first, second: :second, third: :third, fourth: :fourth) AS numbered
            ON numbered.album_id = requested.album_id
"#
);

// The albums of the cards of the flat grid from the first card of `cards`, a
// JSON array of two cards, to the second, both included, in the grid's order,
// each album once. With no card of the first end's album the albums are the
// second end's alone, and with no card of the second end's there are none.
coven::read!(
    FlatAlbumsBetween(first: String, second: String, third: String, fourth: String, cards: String),
    r#"
    WITH card AS MATERIALIZED (
             SELECT numbered.album_id, numbered.section_id, numbered.position
             FROM @crate::reads::album_grid::order_fragments::FlatAlbumCards(
             first: :first, second: :second, third: :third, fourth: :fourth) AS numbered),
         chosen AS (
             SELECT requested.place, numbered.position
             FROM @crate::reads::album_grid::order_fragments::RequestedCards(cards: :cards)
                  AS requested
             CROSS JOIN card AS numbered ON numbered.album_id = requested.album_id),
         ends (low, high) AS (
             SELECT min(coalesce(f, t), t), max(coalesce(f, t), t)
             FROM (SELECT (SELECT chosen.position FROM chosen WHERE chosen.place = 0) AS f,
                          (SELECT chosen.position FROM chosen WHERE chosen.place = 1) AS t))
    SELECT card.album_id
    FROM card
    JOIN ends ON card.position BETWEEN ends.low AND ends.high
    GROUP BY card.album_id
    ORDER BY min(card.position)
"#
);

// The primary release of each album of `albums`, a JSON array of ids, that the
// flat grid lists, and its tracks: each album once at its first card, in the
// grid's order, its tracks in playing order. An album whose release has no
// track is one row with no track.
coven::read!(
    FlatAlbumTracksInOrder(first: String, second: String, third: String, fourth: String, albums: String) {
        album_id: String,
        release_id: String,
        track_id: Option<String>,
    },
    r#"
    WITH listed AS (
             SELECT numbered.album_id, min(numbered.position) AS position
             FROM @crate::reads::album_grid::order_fragments::FlatAlbumCards(
             first: :first, second: :second, third: :third, fourth: :fourth) AS numbered
             WHERE numbered.album_id IN (SELECT picked.value FROM json_each(:albums) AS picked)
             GROUP BY numbered.album_id)
    SELECT listed.album_id AS album_id, chosen.primary_release_id AS release_id,
           place.track_id AS track_id
    FROM listed
    CROSS JOIN @bae_records::records::fragments::PrimaryReleaseOfAlbum AS chosen
            ON chosen.primary_of_album_id = listed.album_id
    LEFT JOIN @bae_records::records::fragments::ReleaseTrackPlaces AS place
           ON place.place_release_id = chosen.primary_release_id
    ORDER BY listed.position, place.place_position, place.track_id
"#
);

// Where the card of `cards`, a JSON array of one card, is in the grid grouped
// by artist. No row when the grid shows no card of its album.
coven::read!(
    GroupedAlbumPlaceRead(
        first: String,
        second: String,
        third: String,
        fourth: String,
        cards: String
    ) {
        position: u64,
        section_id: Option<String>
    }
    record Option<BridgeAlbumPlace> { position, section_id },
    r#"
    SELECT numbered.position, numbered.section_id
    FROM @crate::reads::album_grid::order_fragments::RequestedGroupedCards(
             cards: :cards, first: :first, second: :second, third: :third,
             fourth: :fourth) AS requested
    CROSS JOIN @crate::reads::album_grid::order_fragments::GroupedAlbumCards(
             first: :first, second: :second, third: :third, fourth: :fourth) AS numbered
            ON numbered.album_id = requested.album_id
           AND numbered.section_id = requested.section_id
"#
);

// As `FlatAlbumsBetween`, for the grid grouped by artist.
coven::read!(
    GroupedAlbumsBetween(
        first: String,
        second: String,
        third: String,
        fourth: String,
        cards: String,
    ),
    r#"
    WITH card AS MATERIALIZED (
             SELECT numbered.album_id, numbered.section_id, numbered.position
             FROM @crate::reads::album_grid::order_fragments::GroupedAlbumCards(
             first: :first, second: :second, third: :third, fourth: :fourth) AS numbered),
         chosen AS (
             SELECT requested.place, numbered.position
             FROM @crate::reads::album_grid::order_fragments::RequestedGroupedCards(
                      cards: :cards, first: :first, second: :second, third: :third,
                      fourth: :fourth) AS requested
             CROSS JOIN card AS numbered
                     ON numbered.album_id = requested.album_id
                    AND numbered.section_id = requested.section_id),
         ends (low, high) AS (
             SELECT min(coalesce(f, t), t), max(coalesce(f, t), t)
             FROM (SELECT (SELECT chosen.position FROM chosen WHERE chosen.place = 0) AS f,
                          (SELECT chosen.position FROM chosen WHERE chosen.place = 1) AS t))
    SELECT card.album_id
    FROM card
    JOIN ends ON card.position BETWEEN ends.low AND ends.high
    GROUP BY card.album_id
    ORDER BY min(card.position)
"#
);

// As `FlatAlbumTracksInOrder`, for the grid grouped by artist.
coven::read!(
    GroupedAlbumTracksInOrder(
        first: String,
        second: String,
        third: String,
        fourth: String,
        albums: String,
    ) {
        album_id: String,
        release_id: String,
        track_id: Option<String>,
    },
    r#"
    WITH listed AS (
             SELECT numbered.album_id, min(numbered.position) AS position
             FROM @crate::reads::album_grid::order_fragments::GroupedAlbumCards(
             first: :first, second: :second, third: :third, fourth: :fourth) AS numbered
             WHERE numbered.album_id IN (SELECT picked.value FROM json_each(:albums) AS picked)
             GROUP BY numbered.album_id)
    SELECT listed.album_id AS album_id, chosen.primary_release_id AS release_id,
           place.track_id AS track_id
    FROM listed
    CROSS JOIN @bae_records::records::fragments::PrimaryReleaseOfAlbum AS chosen
            ON chosen.primary_of_album_id = listed.album_id
    LEFT JOIN @bae_records::records::fragments::ReleaseTrackPlaces AS place
           ON place.place_release_id = chosen.primary_release_id
    ORDER BY listed.position, place.place_position, place.track_id
"#
);
