//! Where tracks sit on mediums, as fragments over rows the caller gives: the
//! library's mediums and tracks ([`StoredMediums`] and [`StoredPlaces`]), one
//! release's of them as the library's
//! [`super::track_fragments::Medium`] and [`super::track_fragments::Track`]
//! give them, the rows a release editor's form lays out, or an import's
//! draft. [`super::release_tracks::track_position_of`] reads a placed track's
//! kind, ordinal and number, and [`crate::DbSheetSideColumns`] a side choice.

// The library's mediums, in the columns that the placing fragments take as
// `mediums`, which a caller narrows to the releases it places.
coven::fragment!(
    StoredMediums { id: sql, release_id: sql, position: sql, medium: sql, side_count: sql },
    r#"
    SELECT release_medium.id, release_medium.release_id, release_medium.position,
           release_medium.medium, release_medium.side_count
    FROM release_mediums AS release_medium
"#
);

// The library's tracks, in the columns that the placing fragments take as
// `places`, which a caller narrows to the releases it places.
coven::fragment!(
    StoredPlaces {
        id: sql,
        release_id: sql,
        medium_id: sql,
        side: sql,
        track_number: sql,
        stated_length_ms: sql,
        position: sql
    },
    r#"
    SELECT release_track.id, release_track.release_id, release_track.medium_id,
           release_track.side, release_track.track_number,
           release_track.stated_length_ms, release_track.position
    FROM tracks AS release_track
"#
);

// The carriers played side by side, as `release_mediums.medium` holds them:
// a record, a cassette and every other carrier
// `bae_types::pressing::Medium::is_sided` names.
coven::fragment!(
    SidedCarriers { carrier: sql },
    r#"
    SELECT 'vinyl' AS carrier
    UNION ALL SELECT 'shellac'
    UNION ALL SELECT 'acetate'
    UNION ALL SELECT 'cassette'
    UNION ALL SELECT 'dcc'
    UNION ALL SELECT 'edison_disc'
    UNION ALL SELECT 'pathe_disc'
"#
);

// Each of the mediums the caller gives, with whether it is played side by
// side ([`SidedCarriers`]), how many sided sides come before it on its
// release, and how many mediums its release holds.
coven::fragment!(
    PlacedMediums
    with mediums(
        id TEXT, release_id TEXT, position INTEGER, medium TEXT, side_count INTEGER
    ) {
        medium_id: sql,
        release_id: sql,
        position: sql,
        medium: sql,
        side_count: sql,
        sided: sql,
        sides_before: sql,
        medium_count: sql
    },
    r#"
    SELECT m.id AS medium_id, m.release_id, m.position, m.medium, m.side_count,
           COALESCE(m.medium IN (
                        SELECT sided.carrier
                        FROM @crate::records::place_fragments::SidedCarriers AS sided), 0)
               AS sided,
           COALESCE(SUM(CASE WHEN COALESCE(m.medium IN (
                                  SELECT sided.carrier
                                  FROM @crate::records::place_fragments::SidedCarriers
                                       AS sided), 0)
                             THEN m.side_count ELSE 0 END)
                    OVER (PARTITION BY m.release_id ORDER BY m.position
                          ROWS BETWEEN UNBOUNDED PRECEDING AND 1 PRECEDING), 0)
               AS sides_before,
           COUNT(*) OVER (PARTITION BY m.release_id) AS medium_count
    FROM mediums AS m
"#
);

// Each of the tracks the caller gives on the mediums it gives, a track on none
// of them left out. A track on a medium played side by side is on a lettered
// side, the letters counting the sides of its release's sided mediums in
// order (`side_kind` `sided`); a track on another medium is on a numbered
// disc where its release holds more than one medium (`disc`), and only a
// number otherwise (`flat`). `side_ordinal` is the side's number among the
// sided sides, the disc's number, or zero. `position` is the track's playing
// order, `side` its side on its medium, counted from one, `number` its number
// on that side, `carrier` its medium's carrier key where the source states
// one, and `medium_count` how many mediums its release holds
// ([`PlacedMediums`]).
coven::fragment!(
    TrackPlaces complete
    with mediums(
        id TEXT, release_id TEXT, position INTEGER, medium TEXT, side_count INTEGER
    ), places(
        id TEXT, release_id TEXT, medium_id TEXT, side INTEGER, track_number INTEGER,
        stated_length_ms INTEGER, position INTEGER
    ) {
        track_id: String,
        release_id: String,
        position: i64,
        medium_id: String,
        side: i64,
        number: i64,
        stated_length_ms: Option<i64>,
        medium_position: i64,
        carrier: Option<String>,
        side_kind: String,
        side_ordinal: i64,
        medium_count: sql
    },
    r#"
    WITH medium AS MATERIALIZED (
        SELECT placed.*
        FROM @crate::records::place_fragments::PlacedMediums(
            mediums: (SELECT * FROM mediums)) AS placed)
    SELECT p.id AS track_id, p.release_id, p.position, p.medium_id, p.side,
           p.track_number AS number, p.stated_length_ms, m.position AS medium_position,
           m.medium AS carrier,
           CASE WHEN m.sided THEN 'sided'
                WHEN m.medium_count > 1 THEN 'disc'
                ELSE 'flat' END AS side_kind,
           CASE WHEN m.sided THEN m.sides_before + p.side
                WHEN m.medium_count > 1 THEN m.position
                ELSE 0 END AS side_ordinal,
           m.medium_count
    FROM places AS p
    JOIN medium AS m ON m.medium_id = p.medium_id AND m.release_id = p.release_id
"#
);

// Every side or disc of the mediums of one release the caller gives that a
// CUE sheet can be put on: each side of a medium played side by side,
// lettered as the release's tracks are, and the one side of every other
// medium, numbered as its disc. `medium` is the medium's position, `side` the
// side on it, counted from one, and `kind` and `ordinal` the heading's. A
// join over every count of sides a medium can have gives each medium its
// sides: a recursive count would hide from coven which rows a statement
// reads.
coven::fragment!(
    SheetSideChoices complete
    with mediums(
        id TEXT, release_id TEXT, position INTEGER, medium TEXT, side_count INTEGER
    ) {
        medium: i64,
        side: i64,
        kind: String,
        ordinal: i64
    },
    r#"
    WITH medium AS (
        SELECT placed.*
        FROM @crate::records::place_fragments::PlacedMediums(
            mediums: (SELECT * FROM mediums)) AS placed)
    SELECT m.position AS medium, counted.value AS side,
           CASE WHEN m.sided THEN 'sided' ELSE 'disc' END AS kind,
           CASE WHEN m.sided THEN m.sides_before + counted.value ELSE m.position END AS ordinal
    FROM medium AS m
    JOIN json_each('[1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,18,19,20,21,22,23,24,25,26,27,28,29,30,31,32,33,34,35,36,37,38,39,40,41,42,43,44,45,46,47,48,49,50,51,52,53,54,55,56,57,58,59,60,61,62,63,64,65,66,67,68,69,70,71,72,73,74,75,76,77,78,79,80,81,82,83,84,85,86,87,88,89,90,91,92,93,94,95,96,97,98,99,100,101,102,103,104,105,106,107,108,109,110,111,112,113,114,115,116,117,118,119,120,121,122,123,124,125,126,127,128,129,130,131,132,133,134,135,136,137,138,139,140,141,142,143,144,145,146,147,148,149,150,151,152,153,154,155,156,157,158,159,160,161,162,163,164,165,166,167,168,169,170,171,172,173,174,175,176,177,178,179,180,181,182,183,184,185,186,187,188,189,190,191,192,193,194,195,196,197,198,199,200,201,202,203,204,205,206,207,208,209,210,211,212,213,214,215,216,217,218,219,220,221,222,223,224,225,226,227,228,229,230,231,232,233,234,235,236,237,238,239,240,241,242,243,244,245,246,247,248,249,250,251,252,253,254,255]') AS counted
      ON counted.value = 1 OR (m.sided AND counted.value <= m.side_count)
    WHERE counted.value IS NOT NULL
"#
);

// Each of the placed tracks `placed` ([`TrackPlaces`]' rows), and for a track
// a CUE sheet carves, the sheet and the side its first track in playing order
// is on, as a [`SheetSideChoices`] row names it: that side of a medium played
// side by side, else the medium's first side, since every side of another
// medium shares the disc's heading.
coven::fragment!(
    PlacedWithSheetSides
    with placed(
        track_id TEXT, position INTEGER, medium_position INTEGER, side INTEGER, number INTEGER,
        side_kind TEXT, side_ordinal INTEGER, stated_length_ms INTEGER
    ) {
        track_id: sql,
        position: sql,
        medium_position: sql,
        side: sql,
        number: sql,
        side_kind: sql,
        side_ordinal: sql,
        stated_length_ms: sql,
        sheet_file_id: sql,
        sheet_medium: sql,
        sheet_side: sql,
        sheet_kind: sql,
        sheet_ordinal: sql
    },
    r#"
    SELECT place.track_id, place.position, place.medium_position, place.side, place.number,
           place.side_kind, place.side_ordinal, place.stated_length_ms, cut.sheet_file_id,
           FIRST_VALUE(place.medium_position) OVER on_sheet AS sheet_medium,
           FIRST_VALUE(CASE WHEN place.side_kind = 'sided' THEN place.side ELSE 1 END)
               OVER on_sheet AS sheet_side,
           FIRST_VALUE(CASE WHEN place.side_kind = 'sided' THEN 'sided' ELSE 'disc' END)
               OVER on_sheet AS sheet_kind,
           FIRST_VALUE(CASE WHEN place.side_kind = 'sided' THEN place.side_ordinal
                            ELSE place.medium_position END) OVER on_sheet AS sheet_ordinal
    FROM placed AS place
    LEFT JOIN carved_tracks AS cut ON cut.track_id = place.track_id
    WINDOW on_sheet AS (PARTITION BY cut.sheet_file_id ORDER BY place.position)
"#
);

// The choices of a CUE sheet's caption over the mediums the caller gives
// ([`SheetSideChoices`]), as one JSON array in order.
coven::fragment!(
    SheetSideChoicesJson
    with mediums(
        id TEXT, release_id TEXT, position INTEGER, medium TEXT, side_count INTEGER
    ) { choices: sql },
    r#"
    SELECT json_group_array(json_object(
               'medium', choice.medium, 'side', choice.side, 'kind', choice.kind,
               'ordinal', choice.ordinal) ORDER BY choice.medium, choice.side) AS choices
    FROM @crate::records::place_fragments::SheetSideChoices(
        mediums: (SELECT * FROM mediums)) AS choice
"#
);

// What each `grouping` of `covered` covers among the tracks `placed` holds: a
// row for each grouping. `covered` names a track the grouping covers, or none,
// with where the row that says so comes in the caller's order. `places` is a
// JSON array of the covered tracks in playing order, each once: its side's
// kind and ordinal and its number, which
// [`super::release_tracks::track_position_of`] reads, and its rank among all
// the tracks `placed` holds, so tracks that follow one another have ranks that
// do. `covers_all` says the grouping covers every track `placed` holds,
// `names_none` that a row of it names no track, and `first_order` is its
// earliest row's order.
//
// Every grouping is answered in one pass: each placed track's place reaches
// the rows that name the track through a window over both, not a join, which
// SQLite would run again for each row inside a document's subquery.
coven::fragment!(
    CoveredPlaces
    with placed(
        id TEXT, position INTEGER, number INTEGER, side_kind TEXT, side_ordinal INTEGER
    ), covered(grouping TEXT, id TEXT, covered_order INTEGER)
    {
        grouping: sql,
        places: sql,
        covers_all: sql,
        names_none: sql,
        first_order: sql
    },
    r#"
    WITH ranked AS (
        SELECT placed.*, ROW_NUMBER() OVER (ORDER BY placed.position) AS rank,
               COUNT(*) OVER () AS placed_count
        FROM placed),
    both_rows AS (
        SELECT NULL AS grouping, ranked.id, NULL AS covered_order, ranked.position,
               json_object('kind', ranked.side_kind, 'ordinal', ranked.side_ordinal,
                           'number', ranked.number, 'rank', ranked.rank) AS place,
               ranked.placed_count
        FROM ranked
        UNION ALL
        SELECT covered.grouping, covered.id, covered.covered_order, NULL, NULL, NULL
        FROM covered),
    found AS (
        SELECT both_rows.grouping, both_rows.id, both_rows.covered_order,
               MAX(both_rows.position) OVER (PARTITION BY both_rows.id) AS position,
               MAX(both_rows.place) OVER (PARTITION BY both_rows.id) AS place,
               MAX(both_rows.placed_count) OVER () AS placed_count,
               ROW_NUMBER() OVER (PARTITION BY both_rows.grouping, both_rows.id) AS nth
        FROM both_rows)
    SELECT found.grouping,
           json_group_array(json(found.place) ORDER BY found.position)
               FILTER (WHERE found.nth = 1 AND found.place IS NOT NULL) AS places,
           COUNT(DISTINCT found.id) = COALESCE(MAX(found.placed_count), 0) AS covers_all,
           MAX(found.id IS NULL) AS names_none,
           MIN(found.covered_order) AS first_order
    FROM found
    WHERE found.grouping IS NOT NULL
    GROUP BY found.grouping
"#
);

// [`SidedCarriers`]' rows, which a test compares with the carriers
// `bae_types::pressing::Medium::is_sided` names.
#[cfg(test)]
coven::read!(
    EverySidedCarrier { carrier: String },
    r#"
    SELECT sided.carrier
    FROM @crate::records::place_fragments::SidedCarriers AS sided
"#
);

#[cfg(test)]
#[path = "place_fragments_tests.rs"]
mod tests;
