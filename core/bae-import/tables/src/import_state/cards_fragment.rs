//! The cards of lists of releases, as the verdict's cards, the typed search
//! and the ledger's cells show them. Each statement that spreads a fragment
//! hands it the releases of each list, their records and the list's id.
//!
//! [`CardRows`] lays each list out as one row for each pressing row, in the
//! order the pane draws them, the lists one after another, and states each
//! row's place in that order as a key that sorts (`drawn_place`), which the
//! statements that spread it order by. [`Cards`] wraps those rows as one nested JSON document, for the
//! reads that carry the cards inside a value of their own.

coven::fragment!(
    CardRows with
        members(list INTEGER, ord INTEGER, card INTEGER, pressing INTEGER, record_order INTEGER,
            section INTEGER, row_order INTEGER, kind TEXT, source TEXT, release_id TEXT,
            a_disc_id INTEGER, a_barcode INTEGER, a_catalog INTEGER, a_label INTEGER,
            a_year INTEGER, a_country INTEGER, a_title INTEGER, a_person INTEGER,
            named_note TEXT, chosen INTEGER, pick_being_read INTEGER),
        records(list INTEGER, ord INTEGER, record TEXT)
    {
        card_list: sql,
        card_number: i64,
        card_order: sql,
        card_id: String,
        card_titles: String,
        card_artists: String,
        card_labels: String,
        card_cover: Option<String>,
        card_sources: String,
        card_headings: Option<String>,
        card_year_min: Option<i32>,
        card_year_max: Option<i32>,
        section_number: i64,
        row_kind: String,
        row_order: sql,
        drawn_place: sql,
        pressing_row: String
    },
    r#"
    WITH pressings AS (
                        SELECT r.list, r.card, r.pressing, r.kind, MIN(r.section) AS section,
                            MIN(r.row_order) AS row_order, MAX(r.chosen) AS chosen,
                            MAX(r.pick_being_read) AS pick_being_read,
                            json_group_array(json(rc.record) ORDER BY r.record_order) AS
                            records, MAX(EXISTS(
                        SELECT 1
                        FROM @bae_records::records::spread_fragments::HeldPressing AS held
                        WHERE held.catalog = r.source AND held.key = r.release_id
                    )) FILTER (WHERE r.record_order = 0) AS in_library,
                        json_object('disc_id', MAX(r.a_disc_id), 'barcode',
                        MAX(r.a_barcode), 'catalog', MAX(r.a_catalog), 'label',
                        MAX(r.a_label), 'year', MAX(r.a_year), 'country', MAX(r.a_country),
                        'title', MAX(r.a_title), 'artist', MAX(r.a_person)) AS agreed
                    FROM members AS r
                        JOIN records AS rc ON rc.list = r.list AND rc.ord = r.ord
                    GROUP BY r.list, r.card, r.pressing, r.kind
                    ), notes AS (
                    SELECT g.list, g.card, g.pressing, g.kind, json_group_array(json_object('note',
                        g.note, 'catalogs', json(CASE WHEN g.noted > 1 THEN g.catalogs ELSE
                        '[]' END)) ORDER BY g.first) AS notes
                        FROM (
                        SELECT h.*, COUNT(*) OVER (PARTITION BY h.list, h.card, h.pressing, h.kind)
                            AS noted
                            FROM (
                            SELECT d.list, d.card, d.pressing, d.kind, d.named_note AS note,
                                MIN(d.first) AS first, json_group_array(d.source ORDER BY
                                bae_catalog_rank(d.source)) AS catalogs
                                FROM (
                                SELECT DISTINCT r.list, r.card, r.pressing, r.kind, r.named_note,
                                    r.source, MIN(r.record_order) OVER (PARTITION BY r.list, r.card,
                                    r.pressing, r.kind, r.named_note) AS first
                                FROM members AS r
                                WHERE r.named_note IS NOT NULL
                            ) AS d
                            GROUP BY d.list, d.card, d.pressing, d.kind, d.named_note
                        ) AS h
                    ) AS g
                    GROUP BY g.list, g.card, g.pressing, g.kind
                    ), rowj AS (
                        SELECT p.*, json_object('records', json(p.records), 'in_library',
                            p.in_library, 'agreed', json(CASE WHEN p.kind IN ('offered',
                            'narrowed_out') THEN p.agreed END), 'chosen', p.chosen,
                            'pick_being_read', p.pick_being_read, 'notes',
                            json(COALESCE(n.notes, '[]')), 'statements', json((
                        SELECT json_group_array(json_object('fact', t.fact, 'line', t.line,
                            'ordinal', t.ordinal, 'value', t.value, 'catalogs',
                            json(t.catalogs)) ORDER BY t.line, t.ordinal)
                        FROM import_candidate_row_statement AS t
                            WHERE t.list = p.list AND t.listing = p.kind AND t.pressing = p.pressing
                    ))) AS row
                    FROM pressings AS p
                    LEFT JOIN notes AS n ON n.list = p.list AND n.card = p.card AND
                        n.pressing = p.pressing AND n.kind = p.kind
                    )
    SELECT c.list AS card_list, c.card AS card_number, c.card_order AS card_order, c.id AS card_id, json((
                    SELECT json_group_array(t.text ORDER BY t.ordinal)
                    FROM import_candidate_card_text AS t
                        WHERE t.list = c.list AND t.card = c.card AND t.kind = 'title'
                    )) AS card_titles, json((
                    SELECT json_group_array(t.text ORDER BY t.ordinal)
                    FROM import_candidate_card_text AS t
                        WHERE t.list = c.list AND t.card = c.card AND t.kind = 'artist'
                    )) AS card_artists, json((
                    SELECT json_group_array(t.text ORDER BY t.ordinal)
                    FROM import_candidate_card_text AS t
                        WHERE t.list = c.list AND t.card = c.card AND t.kind = 'label'
                    )) AS card_labels, (
                    SELECT rc.record
                        FROM records AS rc
                    WHERE rc.list = c.list AND rc.ord = c.cover_ord
                    ) AS card_cover, json(c.sources) AS card_sources, json(c.headings) AS card_headings,
                    c.year_min AS card_year_min, c.year_max AS card_year_max,
                    r.section AS section_number, r.kind AS row_kind, r.row_order AS row_order,
                    -- Each number is as wide as the largest integer, so the
                    -- text sorts as the numbers do, one after another.
                    printf('%019d %019d %019d %d %019d', c.list, c.card_order, r.section,
                        r.kind = 'narrowed_out', r.row_order) AS drawn_place,
                    json(r.row) AS pressing_row
    FROM (
                    SELECT t.*
                    FROM import_candidate_card AS t
                        WHERE t.list IN (SELECT DISTINCT members.list FROM members)
                ) AS c
    JOIN rowj AS r ON r.list = c.list AND r.card = c.card
    ORDER BY drawn_place
"#);

coven::fragment!(
    Cards with
        members(list INTEGER, ord INTEGER, card INTEGER, pressing INTEGER, record_order INTEGER,
            section INTEGER, row_order INTEGER, kind TEXT, source TEXT, release_id TEXT,
            a_disc_id INTEGER, a_barcode INTEGER, a_catalog INTEGER, a_label INTEGER,
            a_year INTEGER, a_country INTEGER, a_title INTEGER, a_person INTEGER,
            named_note TEXT, chosen INTEGER, pick_being_read INTEGER),
        records(list INTEGER, ord INTEGER, record TEXT)
    {
        cards: sql
    },
    r#"
    WITH laid AS (
        SELECT rows.*
        FROM @crate::import_state::cards_fragment::CardRows(
            members: (SELECT * FROM members), records: (SELECT * FROM records)) AS rows
    ), sections AS (
        SELECT laid.card_number, laid.section_number, json_object('pressings',
            json(json_group_array(json(laid.pressing_row) ORDER BY laid.row_order) FILTER
            (WHERE laid.row_kind <> 'narrowed_out')), 'narrowed_out',
            json(json_group_array(json(laid.pressing_row) ORDER BY laid.row_order) FILTER
            (WHERE laid.row_kind = 'narrowed_out'))) AS section_json
        FROM laid
        GROUP BY laid.card_number, laid.section_number
    ), cards AS (
        SELECT laid.card_number, MIN(laid.card_order) AS card_order, MIN(laid.card_id) AS id,
            MIN(laid.card_titles) AS titles, MIN(laid.card_artists) AS artists,
            MIN(laid.card_labels) AS labels, MIN(laid.card_cover) AS cover,
            MIN(laid.card_sources) AS sources, MIN(laid.card_headings) AS headings,
            MIN(laid.card_year_min) AS year_min, MIN(laid.card_year_max) AS year_max, (
                SELECT json_group_array(json(sections.section_json)
                    ORDER BY sections.section_number)
                FROM sections
                WHERE sections.card_number = laid.card_number) AS sections
        FROM laid
        GROUP BY laid.card_number
    )
    SELECT (
        SELECT json_group_array(json_object('id', cards.id, 'titles', json(cards.titles),
            'artists', json(cards.artists), 'labels', json(cards.labels), 'cover',
            json(cards.cover), 'sources', json(cards.sources), 'headings',
            json(cards.headings), 'year_min', cards.year_min, 'year_max', cards.year_max,
            'sections', json(cards.sections)) ORDER BY cards.card_order)
        FROM cards
    ) AS cards
"#);
