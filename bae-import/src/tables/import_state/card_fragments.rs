//! The cards of a verdict, as the candidate pane and the runtime read them.
//!
//! A verdict's facts are one row for each owner ([`VerdictFacts`]); its cards
//! are one row for each pressing row ([`VerdictCardRows`], laid out by
//! [`CardRows`](super::cards_fragment::CardRows)); [`VerdictCards`] wraps both
//! as one JSON document for the reads that carry a verdict whole.

// The verdict each owner shows the cards of, which is a running, found or
// failed verdict.
coven::fragment!(
    OwnerVerdict with owner(content_hash TEXT, identify_run INTEGER) {
        owner_row: String,
        verdict_id: i64,
        unattended_pick: Option<String>,
        verdict_kind: String,
        verdict_content_hash: Option<String>,
        verdict_identify_run: Option<i64>
    },
    r#"
    SELECT COALESCE(owner.content_hash, 'run ' || owner.identify_run) AS owner_row,
           verdict.verdict_id, verdict.unattended_pick, verdict.kind AS verdict_kind,
           verdict.content_hash AS verdict_content_hash,
           verdict.identify_run AS verdict_identify_run
    FROM owner
    JOIN import_candidate_verdict AS verdict
        ON verdict.content_hash IS owner.content_hash
        AND verdict.identify_run IS owner.identify_run
        AND verdict.kind IN ('running', 'found', 'failed')
"#);

// The matches of the verdicts of `verdicts` that the cards list, as the
// members of a card layout: each with whether the candidate's link or the
// pick being read chose it.
coven::fragment!(
    VerdictMembers with verdicts(verdict_id INTEGER, unattended_pick TEXT,
            content_hash TEXT, identify_run INTEGER) {
        chosen: bool,
        pick_being_read: bool
    },
    r#"
    SELECT found.position AS ord, found.card, found.pressing,
        found.record_order, found.section, found.row_order,
        found.listing AS kind, found.source, found.release_id,
        found.agrees_disc_id AS a_disc_id, found.agrees_barcode AS
        a_barcode, found.agrees_catalog AS a_catalog,
        found.agrees_label AS a_label, found.agrees_year AS a_year,
        found.agrees_country AS a_country, found.agrees_title AS
        a_title, found.agrees_person AS a_person,
        found.named_note,(EXISTS(
    SELECT 1
    FROM import_candidate_release_link AS release_link
        WHERE release_link.content_hash =
            COALESCE(verdict.content_hash,(
        SELECT run_standing.content_hash
        FROM import_candidate_standing AS run_standing
        WHERE run_standing.identify_run = verdict.identify_run
    )) AND release_link.kind = 'pressing' AND release_link.source =
        found.source AND release_link.release_id = found.release_id
    ) OR ((EXISTS(
    SELECT 1
    FROM import_candidate_standing AS reading
        WHERE reading.content_hash = COALESCE(verdict.content_hash,(
        SELECT run_standing.content_hash
        FROM import_candidate_standing AS run_standing
        WHERE run_standing.identify_run = verdict.identify_run
    )) AND reading.identification = 'reading_pick'
    ) AND found.release_id IS verdict.unattended_pick) AND NOT
        EXISTS (
    SELECT 1
    FROM import_candidate_release_link AS release_link
        WHERE release_link.content_hash =
            COALESCE(verdict.content_hash,(
        SELECT run_standing.content_hash
        FROM import_candidate_standing AS run_standing
        WHERE run_standing.identify_run = verdict.identify_run
    )) AND release_link.kind = 'pressing'
    ))) AS chosen,(EXISTS(
    SELECT 1
    FROM import_candidate_standing AS reading
        WHERE reading.content_hash = COALESCE(verdict.content_hash,(
        SELECT run_standing.content_hash
        FROM import_candidate_standing AS run_standing
        WHERE run_standing.identify_run = verdict.identify_run
    )) AND reading.identification = 'reading_pick'
    ) AND found.release_id IS verdict.unattended_pick) AS
        pick_being_read
    FROM verdicts AS verdict
    JOIN import_candidate_match AS found ON found.verdict_id = verdict.verdict_id
        AND found.listing IN ('offered', 'narrowed_out')
"#);

// The records of the matches [`VerdictMembers`] lists.
coven::fragment!(
    VerdictRecords with verdicts(verdict_id INTEGER) { record: String },
    r#"
    SELECT found.position AS ord,
        json(@crate::tables::import_state::match_record::MatchRecord(parent: found)) AS record
    FROM verdicts AS verdict
    JOIN import_candidate_match AS found ON found.verdict_id = verdict.verdict_id
        AND found.listing IN ('offered', 'narrowed_out')
"#);

// The id of the card list the verdicts of `verdicts` lay their cards out in.
coven::fragment!(
    VerdictCardList with verdicts(verdict_id INTEGER),
    r#"
    SELECT l.list
    FROM verdicts AS verdict
    JOIN import_candidate_card_list AS l ON l.verdict_id = verdict.verdict_id AND l.step IS NULL
"#);

// The cards of each owner's verdict, one row for each pressing row, in the
// order the pane draws them. Run for one owner: each statement that spreads it
// names the owner's key.
coven::fragment!(
    VerdictCardRows with owner(content_hash TEXT, identify_run INTEGER),
    r#"
    SELECT rows.*
    FROM @crate::tables::import_state::cards_fragment::CardRows(
        members: (SELECT * FROM @crate::tables::import_state::card_fragments::VerdictMembers(
            verdicts: (SELECT of_verdict.verdict_id, of_verdict.unattended_pick,
                of_verdict.verdict_content_hash AS content_hash,
                of_verdict.verdict_identify_run AS identify_run
                FROM @crate::tables::import_state::card_fragments::OwnerVerdict(
                    owner: (SELECT * FROM owner)) AS of_verdict))),
        records: (SELECT * FROM @crate::tables::import_state::card_fragments::VerdictRecords(
            verdicts: (SELECT of_verdict.verdict_id
                FROM @crate::tables::import_state::card_fragments::OwnerVerdict(
                    owner: (SELECT * FROM owner)) AS of_verdict))),
        card_list: (SELECT * FROM @crate::tables::import_state::card_fragments::VerdictCardList(
            verdicts: (SELECT of_verdict.verdict_id
                FROM @crate::tables::import_state::card_fragments::OwnerVerdict(
                    owner: (SELECT * FROM owner)) AS of_verdict)))) AS rows
"#);

// Whether the offered rows of each owner are several pressings of one album:
// one card, at least two pressings, and under each catalog at most one album,
// with at least one album known. The one place the rule is written: the pane's
// facts and the command that links the album read it here. One row for each
// owner that has offered rows.
coven::fragment!(
    SharedAlbumOffer with offered(owner_row TEXT, card INTEGER, pressing INTEGER,
        source TEXT, source_group_id TEXT) {
        offer_row: String,
        offers_shared_album: bool
    },
    r#"
    SELECT owners.owner_row AS offer_row, (
        (SELECT COUNT(DISTINCT offered.card) FROM offered
            WHERE offered.owner_row = owners.owner_row) = 1
        AND (SELECT COUNT(DISTINCT offered.pressing) FROM offered
            WHERE offered.owner_row = owners.owner_row) >= 2
        AND NOT EXISTS (
            SELECT 1
            FROM offered
            WHERE offered.owner_row = owners.owner_row
                AND offered.source_group_id IS NOT NULL
            GROUP BY offered.source
            HAVING COUNT(DISTINCT offered.source_group_id) > 1)
        AND EXISTS (
            SELECT 1
            FROM offered
            WHERE offered.owner_row = owners.owner_row
                AND offered.source_group_id IS NOT NULL)) AS offers_shared_album
    FROM (SELECT DISTINCT offered.owner_row FROM offered) AS owners
"#);

// What each owner's verdict states beside its cards: what a found verdict
// decides, the failures no cell of its ledger shows, how many rows the
// agreement check set aside, and whether the offered rows are several pressings
// of one album. No row for an owner with no running, found or failed verdict.
coven::fragment!(
    VerdictFacts with owner(content_hash TEXT, identify_run INTEGER) {
        facts_row: String,
        decision_present: bool,
        decision_unattended_pick: Option<String>,
        decision_declined: Option<String>,
        decision_medium_conflict: Option<String>,
        failure_lines: Option<String>,
        narrowed_out_count: i64,
        offers_shared_album: bool,
        has_cards: bool
    },
    r#"
    WITH offered AS (
        SELECT of_verdict.owner_row, found.card, found.pressing, found.source,
               found.source_group_id
        FROM @crate::tables::import_state::card_fragments::OwnerVerdict(
            owner: (SELECT * FROM owner)) AS of_verdict
        JOIN import_candidate_match AS found ON found.verdict_id = of_verdict.verdict_id
            AND found.listing = 'offered'
    )
    SELECT of_verdict.owner_row AS facts_row, verdict.kind = 'found' AS decision_present,
        CASE WHEN verdict.kind = 'found' THEN verdict.unattended_pick END
            AS decision_unattended_pick,
        CASE WHEN verdict.kind = 'found' THEN verdict.declined END AS decision_declined,
        CASE WHEN verdict.kind = 'found' THEN verdict.medium_conflict END
            AS decision_medium_conflict,
        CASE WHEN EXISTS (
    SELECT 1
    FROM import_candidate_verdict_failure AS failure
        WHERE failure.verdict_id = verdict.verdict_id AND NOT EXISTS (
        SELECT 1
        FROM import_candidate_lookup AS cell
        WHERE cell.verdict_id = failure.verdict_id AND cell.step = failure.lookup
            AND cell.catalog IS failure.catalog AND cell.answer = 'failed' AND
            cell.failure = failure.failure AND cell.failure_status IS
            failure.failure_status
    )
    ) THEN json_object('all', json((
    SELECT json_group_array(json_object('lookup', failure.lookup, 'catalog',
        failure.catalog, 'failure', failure.failure, 'status',
        failure.failure_status) ORDER BY failure.position)
    FROM import_candidate_verdict_failure AS failure
        WHERE failure.verdict_id = verdict.verdict_id AND (NOT EXISTS (
        SELECT 1
        FROM import_candidate_lookup AS cell
        WHERE cell.verdict_id = failure.verdict_id AND cell.step = failure.lookup
            AND cell.catalog IS failure.catalog AND cell.answer = 'failed' AND
            cell.failure = failure.failure AND cell.failure_status IS
            failure.failure_status
    ))
    )), 'pick_failures', json(NULLIF((
    SELECT json_group_array(json_object('lookup', failure.lookup, 'catalog',
        failure.catalog, 'failure', failure.failure, 'status',
        failure.failure_status) ORDER BY failure.position)
    FROM import_candidate_verdict_failure AS failure
        WHERE failure.verdict_id = verdict.verdict_id AND (NOT EXISTS (
        SELECT 1
        FROM import_candidate_lookup AS cell
        WHERE cell.verdict_id = failure.verdict_id AND cell.step = failure.lookup
            AND cell.catalog IS failure.catalog AND cell.answer = 'failed' AND
            cell.failure = failure.failure AND cell.failure_status IS
            failure.failure_status
    ) AND failure.lookup = 'cover')
    ), '[]')), 'missing_searches', json((
    SELECT json_group_array(json_object('lookup', missing.lookup, 'catalog',
        missing.catalog) ORDER BY missing.first)
        FROM (
        SELECT failure.lookup, COALESCE(failure.catalog, 'musicbrainz') AS catalog,
            MIN(failure.position) AS first
        FROM import_candidate_verdict_failure AS failure
            WHERE failure.verdict_id = verdict.verdict_id AND NOT EXISTS (
            SELECT 1
            FROM import_candidate_lookup AS cell
            WHERE cell.verdict_id = failure.verdict_id AND cell.step =
                failure.lookup AND cell.catalog IS failure.catalog AND cell.answer =
                'failed' AND cell.failure = failure.failure AND cell.failure_status
                IS failure.failure_status
        ) AND failure.lookup <> 'cover'
        GROUP BY failure.lookup, COALESCE(failure.catalog, 'musicbrainz')
    ) AS missing
    ))) END AS failure_lines, (
    SELECT COUNT(DISTINCT found.pressing)
    FROM import_candidate_match AS found
    WHERE found.verdict_id = verdict.verdict_id AND found.listing = 'narrowed_out'
    ) AS narrowed_out_count,
    COALESCE(shared.offers_shared_album, 0) AS offers_shared_album, EXISTS (
        SELECT 1
        FROM import_candidate_match AS listed
        WHERE listed.verdict_id = verdict.verdict_id
            AND listed.listing IN ('offered', 'narrowed_out')) AS has_cards
    FROM @crate::tables::import_state::card_fragments::OwnerVerdict(
        owner: (SELECT * FROM owner)) AS of_verdict
    JOIN import_candidate_verdict AS verdict ON verdict.verdict_id = of_verdict.verdict_id
    LEFT JOIN @crate::tables::import_state::card_fragments::SharedAlbumOffer(
        offered: (SELECT offered.owner_row, offered.card, offered.pressing, offered.source,
            offered.source_group_id FROM offered)) AS shared ON shared.offer_row = of_verdict.owner_row
"#);

// Each owner's verdict as one JSON document: its facts and its cards laid out
// by [`VerdictCardRows`]' layout, for the reads that carry a verdict whole.
coven::fragment!(
    VerdictCards with owner(content_hash TEXT, identify_run INTEGER) {
        owner_row: String,
        verdict_cards: Option<String>
    },
    r#"
    SELECT COALESCE(owner.content_hash, 'run ' || owner.identify_run) AS owner_row,
        CASE WHEN facts.facts_row IS NOT NULL THEN json_object('cards', json((
            SELECT cards.cards
            FROM @crate::tables::import_state::cards_fragment::Cards(
                members: (SELECT * FROM @crate::tables::import_state::card_fragments::VerdictMembers(
                    verdicts: (SELECT of_verdict.verdict_id, of_verdict.unattended_pick,
                        of_verdict.verdict_content_hash AS content_hash,
                        of_verdict.verdict_identify_run AS identify_run
                        FROM @crate::tables::import_state::card_fragments::OwnerVerdict(
                            owner: (SELECT owner.content_hash AS content_hash,
                                owner.identify_run AS identify_run)) AS of_verdict))),
                records: (SELECT * FROM @crate::tables::import_state::card_fragments::VerdictRecords(
                    verdicts: (SELECT of_verdict.verdict_id
                        FROM @crate::tables::import_state::card_fragments::OwnerVerdict(
                            owner: (SELECT owner.content_hash AS content_hash,
                                owner.identify_run AS identify_run)) AS of_verdict))),
                card_list: (SELECT * FROM @crate::tables::import_state::card_fragments::VerdictCardList(
                    verdicts: (SELECT of_verdict.verdict_id
                        FROM @crate::tables::import_state::card_fragments::OwnerVerdict(
                            owner: (SELECT owner.content_hash AS content_hash,
                                owner.identify_run AS identify_run)) AS of_verdict))))
                AS cards)),
            'decision', json(CASE WHEN facts.decision_present THEN json_object(
                'unattended_pick', facts.decision_unattended_pick, 'declined',
                facts.decision_declined, 'medium_conflict', facts.decision_medium_conflict)
                END),
            'failure_lines', json(facts.failure_lines),
            'narrowed_out_count', facts.narrowed_out_count,
            'offers_shared_album', json(CASE WHEN facts.offers_shared_album THEN 'true'
                ELSE 'false' END)) END AS verdict_cards
    FROM owner
    LEFT JOIN @crate::tables::import_state::card_fragments::VerdictFacts(
        owner: (SELECT * FROM owner)) AS facts ON facts.facts_row =
            COALESCE(owner.content_hash, 'run ' || owner.identify_run)
"#);

// The library statuses of the releases each owner's verdict offers or sets
// aside, as one document under the owner's row: for each such release, its
// catalog, its id there and the albums [`LibraryStatusRows`] finds for it.
//
// [`LibraryStatusRows`]: bae_records::records::fragments::LibraryStatusRows
coven::fragment!(
    VerdictLibraryStatuses with owner(content_hash TEXT, identify_run INTEGER) {
        statuses_row: String,
        library_statuses: String
    },
    r#"
    WITH checked AS (
        SELECT COALESCE(owner.content_hash, 'run ' || owner.identify_run) AS owner_row,
               found.match_id AS position, found.release_id, found.source,
               found.source_group_id
        FROM owner
        JOIN import_candidate_verdict AS verdict
            ON verdict.content_hash IS owner.content_hash
            AND verdict.identify_run IS owner.identify_run
        JOIN import_candidate_match AS found
            ON found.verdict_id = verdict.verdict_id
            AND found.listing IN ('offered', 'narrowed_out')
    ), statuses AS MATERIALIZED (
        SELECT checked.owner_row, checked.source, status.release_id, status.albums
        FROM checked
        JOIN @bae_records::records::fragments::LibraryStatusRows(checks: (
            SELECT checked.position, checked.release_id, checked.source,
                   checked.source_group_id
            FROM checked)) AS status
            ON status.position = checked.position
    )
    SELECT COALESCE(owner.content_hash, 'run ' || owner.identify_run) AS statuses_row,
           COALESCE((
               SELECT json_group_array(json_object(
                   'source', statuses.source, 'release_id', statuses.release_id,
                   'albums', json(statuses.albums)))
               FROM statuses
               WHERE statuses.owner_row = COALESCE(owner.content_hash,
                   'run ' || owner.identify_run)), '[]') AS library_statuses
    FROM owner
"#);
