//! The reads that find albums in the grid's order, flat or grouped by artist:
//! where an album's card is, the albums between two cards, and chosen albums'
//! tracks in the grid's order. Each starts from the rows of the albums it is
//! asked about and compares the grid's rows with theirs, so it numbers no card
//! it doesn't return. The first term, a parameter too, is a choice where the
//! read uses that term's index.

// Where the card of `cards`, a JSON array of one card, is in the flat grid. No
// row when the grid shows no card of its album.
coven::read!(
    FlatAlbumPlaceRead(
        sort: crate::reads::album_grid::order::SortCode,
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
    SELECT (SELECT COUNT(*) FROM @crate::reads::album_grid::order_fragments::FlatAlbumOrder(
                     first: :first, second: :second, third: :third, fourth: :fourth) AS entry
            WHERE entry.{sort} < at.{sort})
         + (SELECT COUNT(*) FROM @crate::reads::album_grid::order_fragments::FlatAlbumOrder(
                     first: :first, second: :second, third: :third, fourth: :fourth) AS entry
            WHERE entry.{sort} = at.{sort}
              AND (entry.second, entry.second_back, entry.third,
                   entry.third_back, entry.fourth, entry.fourth_back,
                   entry.album_id)
                  < (at.second, at.second_back, at.third,
                     at.third_back, at.fourth, at.fourth_back,
                     at.album_id)) AS position,
           NULL AS section_id
    FROM @crate::reads::album_grid::order_fragments::RequestedCards(cards: :cards) AS requested
    CROSS JOIN @crate::reads::album_grid::order_fragments::FlatAlbumOrder(
             first: :first, second: :second, third: :third, fourth: :fourth) AS at
            ON at.album_id = requested.album_id
"#
);

// The albums of the cards of the flat grid from the first card of `cards`, a
// JSON array of two cards, to the second, both included, in the grid's order,
// each album once. With no card of the first end's album the albums are the
// second end's alone, and with no card of the second end's there are none.
coven::read!(
    FlatAlbumsBetween(
        sort: crate::reads::album_grid::order::SortCode,
        first: String,
        second: String,
        third: String,
        fourth: String,
        cards: String,
    ),
    r#"
    WITH ends AS MATERIALIZED (
        SELECT at.{sort} AS lead, at.second, at.second_back, at.third,
               at.third_back, at.fourth, at.fourth_back,
               at.album_id,
               ROW_NUMBER() OVER (
                   ORDER BY at.{sort}, at.second, at.second_back,
                            at.third, at.third_back, at.fourth,
                            at.fourth_back, at.album_id) AS place,
               COUNT(*) OVER () AS ends,
               MAX(requested.place) OVER () AS last_named
        FROM @crate::reads::album_grid::order_fragments::RequestedCards(cards: :cards) AS requested
        CROSS JOIN @crate::reads::album_grid::order_fragments::FlatAlbumOrder(
                 first: :first, second: :second, third: :third, fourth: :fourth) AS at
                ON at.album_id = requested.album_id)
    SELECT entry.album_id
    FROM ends AS low
    CROSS JOIN ends AS high
    CROSS JOIN @crate::reads::album_grid::order_fragments::FlatAlbumOrder(
             first: :first, second: :second, third: :third, fourth: :fourth) AS entry
    WHERE low.place = 1 AND low.last_named = 1 AND high.place = high.ends
      AND entry.{sort} >= low.lead AND entry.{sort} <= high.lead
      AND (entry.{sort}, entry.second, entry.second_back,
           entry.third, entry.third_back, entry.fourth,
           entry.fourth_back, entry.album_id)
          >= (low.lead, low.second, low.second_back,
              low.third, low.third_back, low.fourth,
              low.fourth_back, low.album_id)
      AND (entry.{sort}, entry.second, entry.second_back,
           entry.third, entry.third_back, entry.fourth,
           entry.fourth_back, entry.album_id)
          <= (high.lead, high.second, high.second_back,
              high.third, high.third_back, high.fourth,
              high.fourth_back, high.album_id)
    ORDER BY entry.{sort}, entry.second, entry.second_back,
             entry.third, entry.third_back, entry.fourth,
             entry.fourth_back, entry.album_id
"#
);

// The primary release of each album of `albums`, a JSON array of ids, that the
// flat grid lists, and its tracks: each album once at its first card, in the
// grid's order, its tracks in playing order. An album whose release has no
// track is one row with no track.
coven::read!(
    FlatAlbumTracksInOrder(
        first: String,
        second: String,
        third: String,
        fourth: String,
        albums: String
    ) {
        album_id: String,
        release_id: String,
        track_id: Option<String>,
    },
    r#"
    SELECT entry.album_id AS album_id, chosen.primary_release_id AS release_id,
           place.track_id AS track_id
    FROM @crate::reads::album_grid::order_fragments::FlatAlbumOrder(
             first: :first, second: :second, third: :third, fourth: :fourth) AS entry
    CROSS JOIN @bae_records::records::fragments::PrimaryReleaseOfAlbum AS chosen
            ON chosen.primary_of_album_id = entry.album_id
    LEFT JOIN @bae_records::records::fragments::ReleaseTrackPlaces AS place
           ON place.place_release_id = chosen.primary_release_id
    WHERE entry.album_id IN (SELECT picked.value FROM json_each(:albums) AS picked)
    ORDER BY entry.first, entry.first_back, entry.second,
             entry.second_back, entry.third, entry.third_back,
             entry.fourth, entry.fourth_back, entry.album_id,
             place.place_position, place.track_id
"#
);

// Where the card of `cards`, a JSON array of one card, is in the grid grouped
// by artist. No row when the grid shows no card of its album.
coven::read!(
    GroupedAlbumPlaceRead(
        sort: crate::reads::album_grid::order::GroupedSort,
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
    SELECT (SELECT COUNT(*) FROM @crate::reads::album_grid::order_fragments::GroupedAlbumOrder(
                     first: :first, second: :second, third: :third, fourth: :fourth) AS entry
            WHERE entry.{sort} < at.{sort})
         + (SELECT COUNT(*) FROM @crate::reads::album_grid::order_fragments::GroupedAlbumOrder(
                     first: :first, second: :second, third: :third, fourth: :fourth) AS entry
            WHERE entry.{sort} = at.{sort}
              AND (entry.second, entry.second_back, entry.third,
                   entry.third_back, entry.fourth, entry.fourth_back,
                   entry.album_id)
                  < (at.second, at.second_back, at.third,
                     at.third_back, at.fourth, at.fourth_back,
                     at.album_id)) AS position,
           at.person_id AS section_id
    FROM @crate::reads::album_grid::order_fragments::RequestedGroupedCards(
             cards: :cards, first: :first, second: :second, third: :third,
             fourth: :fourth) AS requested
    CROSS JOIN @crate::reads::album_grid::order_fragments::GroupedAlbumOrder(
             first: :first, second: :second, third: :third, fourth: :fourth) AS at
            ON at.album_id = requested.album_id
           AND at.person_id = requested.section_id
"#
);

// As `FlatAlbumsBetween`, for the grid grouped by artist.
coven::read!(
    GroupedAlbumsBetween(
        sort: crate::reads::album_grid::order::GroupedSort,
        first: String,
        second: String,
        third: String,
        fourth: String,
        cards: String,
    ),
    r#"
    WITH ends AS MATERIALIZED (
        SELECT at.{sort} AS lead, at.second, at.second_back, at.third,
               at.third_back, at.fourth, at.fourth_back,
               at.album_id,
               ROW_NUMBER() OVER (
                   ORDER BY at.{sort}, at.second, at.second_back,
                            at.third, at.third_back, at.fourth,
                            at.fourth_back, at.album_id) AS place,
               COUNT(*) OVER () AS ends,
               MAX(requested.place) OVER () AS last_named
        FROM @crate::reads::album_grid::order_fragments::RequestedGroupedCards(
                 cards: :cards, first: :first, second: :second, third: :third,
                 fourth: :fourth) AS requested
        CROSS JOIN @crate::reads::album_grid::order_fragments::GroupedAlbumOrder(
                 first: :first, second: :second, third: :third, fourth: :fourth) AS at
                ON at.album_id = requested.album_id
               AND at.person_id = requested.section_id), card AS (
        SELECT entry.album_id,
               ROW_NUMBER() OVER (
                   ORDER BY entry.{sort}, entry.second, entry.second_back,
                            entry.third, entry.third_back, entry.fourth,
                            entry.fourth_back, entry.album_id) AS position
        FROM ends AS low
        CROSS JOIN ends AS high
        CROSS JOIN @crate::reads::album_grid::order_fragments::GroupedAlbumOrder(
                 first: :first, second: :second, third: :third, fourth: :fourth) AS entry
        WHERE low.place = 1 AND low.last_named = 1 AND high.place = high.ends
          AND entry.{sort} >= low.lead AND entry.{sort} <= high.lead
          AND (entry.{sort}, entry.second, entry.second_back,
               entry.third, entry.third_back, entry.fourth,
               entry.fourth_back, entry.album_id)
              >= (low.lead, low.second, low.second_back,
                  low.third, low.third_back, low.fourth,
                  low.fourth_back, low.album_id)
          AND (entry.{sort}, entry.second, entry.second_back,
               entry.third, entry.third_back, entry.fourth,
               entry.fourth_back, entry.album_id)
              <= (high.lead, high.second, high.second_back,
                  high.third, high.third_back, high.fourth,
                  high.fourth_back, high.album_id))
    SELECT card.album_id
    FROM card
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
        albums: String
    ) {
        album_id: String,
        release_id: String,
        track_id: Option<String>,
    },
    r#"
    SELECT entry.album_id AS album_id, chosen.primary_release_id AS release_id,
           place.track_id AS track_id
    FROM @crate::reads::album_grid::order_fragments::GroupedAlbumOrder(
             first: :first, second: :second, third: :third, fourth: :fourth) AS entry
    CROSS JOIN @bae_records::records::fragments::PrimaryReleaseOfAlbum AS chosen
            ON chosen.primary_of_album_id = entry.album_id
    LEFT JOIN @bae_records::records::fragments::ReleaseTrackPlaces AS place
           ON place.place_release_id = chosen.primary_release_id
    WHERE entry.album_id IN (SELECT picked.value FROM json_each(:albums) AS picked)
      AND entry.person_id = (
          SELECT card.person_id
          FROM @crate::reads::album_grid::order_fragments::GroupedAlbumOrder(
                   first: :first, second: :second, third: :third, fourth: :fourth) AS card
          WHERE card.album_id = entry.album_id
          ORDER BY card.first, card.first_back, card.second,
                   card.second_back, card.third, card.third_back,
                   card.fourth, card.fourth_back
          LIMIT 1)
    ORDER BY entry.first, entry.first_back, entry.second,
             entry.second_back, entry.third, entry.third_back,
             entry.fourth, entry.fourth_back, entry.album_id,
             place.place_position, place.track_id
"#
);
