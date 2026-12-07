//! The cards of a verdict, as the candidate pane and the runtime read them.
//!
//! A verdict's facts are one row for each owner ([`VerdictFacts`]); its cards
//! are one row for each pressing row ([`VerdictCardRows`], laid out by
//! [`CardRows`](super::cards_fragment::CardRows)). [`KeyOwnerCards`] returns
//! both for the owners of keys, one row for each card row of each owner, for
//! the reads that carry a verdict whole.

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
    SELECT card_list.list AS list, found.position AS ord, found.card, found.pressing,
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
    JOIN import_candidate_card_list AS card_list ON card_list.verdict_id = verdict.verdict_id
        AND card_list.step IS NULL
    JOIN import_candidate_match AS found ON found.verdict_id = verdict.verdict_id
        AND found.listing IN ('offered', 'narrowed_out')
"#);

// The records of the matches [`VerdictMembers`] lists.
coven::fragment!(
    VerdictRecords with verdicts(verdict_id INTEGER) { record: String },
    r#"
    SELECT card_list.list AS list, found.position AS ord,
        json(@crate::tables::import_state::match_record::MatchRecord(parent: found)) AS record
    FROM verdicts AS verdict
    JOIN import_candidate_card_list AS card_list ON card_list.verdict_id = verdict.verdict_id
        AND card_list.step IS NULL
    JOIN import_candidate_match AS found ON found.verdict_id = verdict.verdict_id
        AND found.listing IN ('offered', 'narrowed_out')
"#);

// The cards of each owner's verdict, one row for each pressing row, in the
// order the pane draws them, the owners one after another, each row naming its
// owner's row.
coven::fragment!(
    VerdictCardRows with owner(content_hash TEXT, identify_run INTEGER) {
        card_owner_row: String
    },
    r#"
    SELECT of_list.owner_row AS card_owner_row, rows.*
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
                    owner: (SELECT * FROM owner)) AS of_verdict)))) AS rows
    JOIN import_candidate_card_list AS card_list ON card_list.list = rows.card_list
    JOIN @crate::tables::import_state::card_fragments::OwnerVerdict(
        owner: (SELECT * FROM owner)) AS of_list ON of_list.verdict_id = card_list.verdict_id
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
    )), 'catalogs', json((
    SELECT json_group_array(json_object('catalog', line.catalog, 'failure',
        line.failure, 'status', line.status) ORDER BY line.first)
        FROM (
        SELECT COALESCE(failure.catalog, 'musicbrainz') AS catalog, failure.failure,
            failure.failure_status AS status, MIN(failure.position) AS first
        FROM import_candidate_verdict_failure AS failure
            WHERE failure.verdict_id = verdict.verdict_id AND NOT EXISTS (
            SELECT 1
            FROM import_candidate_lookup AS cell
            WHERE cell.verdict_id = failure.verdict_id AND cell.step =
                failure.lookup AND cell.catalog IS failure.catalog AND cell.answer =
                'failed' AND cell.failure = failure.failure AND cell.failure_status
                IS failure.failure_status
        )
        GROUP BY COALESCE(failure.catalog, 'musicbrainz'), failure.failure
    ) AS line
    )), 'pick_catalogs', json(NULLIF((
    SELECT json_group_array(json_object('catalog', line.catalog, 'failure',
        line.failure, 'status', line.status) ORDER BY line.first)
        FROM (
        SELECT COALESCE(failure.catalog, 'musicbrainz') AS catalog, failure.failure,
            failure.failure_status AS status, MIN(failure.position) AS first
        FROM import_candidate_verdict_failure AS failure
            WHERE failure.verdict_id = verdict.verdict_id AND NOT EXISTS (
            SELECT 1
            FROM import_candidate_lookup AS cell
            WHERE cell.verdict_id = failure.verdict_id AND cell.step =
                failure.lookup AND cell.catalog IS failure.catalog AND cell.answer =
                'failed' AND cell.failure = failure.failure AND cell.failure_status
                IS failure.failure_status
        ) AND failure.lookup = 'cover'
        GROUP BY COALESCE(failure.catalog, 'musicbrainz'), failure.failure
    ) AS line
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

// The verdict of each owner of the keys of `keys`: the owner the key's current
// state is stored under (`stored`) and the run the key shows (`run`), each with
// its facts and one row for each pressing row of its cards, in the order the
// pane draws them; one row, with no card, for an owner whose verdict lists
// none. No row for an owner with no running, found or failed verdict.
coven::fragment!(
    KeyOwnerCards with keys(candidate_key BLOB) {
        cards_key: crate::CandidateKey,
        owner_kind: String
    },
    r#"
    WITH owners AS (
        SELECT stored.owner_key AS candidate_key, 'stored' AS owner_kind,
            stored.content_hash AS content_hash, stored.identify_run AS identify_run
        FROM @crate::tables::import_state::current_owner::CurrentOwner(
            keys: (SELECT * FROM keys)) AS stored
        UNION ALL
        SELECT chosen.chosen_key, 'run', NULL, chosen.identify_run
        FROM @crate::tables::import_state::run_rows::ChosenRun(keys: (SELECT * FROM keys))
            AS chosen
        WHERE chosen.identify_run IS NOT NULL
    ), distinct_owners AS (
        SELECT DISTINCT owners.content_hash, owners.identify_run FROM owners
    )
    SELECT owners.candidate_key AS cards_key, owners.owner_kind, facts.*, cards.*
    FROM owners
    JOIN @crate::tables::import_state::card_fragments::VerdictFacts(
        owner: (SELECT * FROM distinct_owners)) AS facts
        ON facts.facts_row = COALESCE(owners.content_hash, 'run ' || owners.identify_run)
    LEFT JOIN @crate::tables::import_state::card_fragments::VerdictCardRows(
        owner: (SELECT * FROM distinct_owners)) AS cards
        ON cards.card_owner_row = facts.facts_row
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
