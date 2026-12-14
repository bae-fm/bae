//! The candidate state's rows that other domains' fragments spread to reach
//! them.

// The album's credits and the tracks' are two fragments. SQLite plans a read
// of a fragment of one table as a read of that table, and runs a union of the
// two as a compound subquery.
coven::fragment!(
    AlbumCreditNames { name_key: sql, discogs_artist_id: sql, musicbrainz_artist_id: sql },
    r#"
    SELECT held.name_key, held.musicbrainz_artist_id,
        held.discogs_artist_id
    FROM import_candidate_album_person_assignment AS held
    WHERE held.assignment_kind = 'credit'
"#
);

coven::fragment!(
    TrackCreditNames { name_key: sql, discogs_artist_id: sql, musicbrainz_artist_id: sql },
    r#"
    SELECT held.name_key, held.musicbrainz_artist_id,
        held.discogs_artist_id
    FROM import_candidate_track_person_assignment AS held
    WHERE held.assignment_kind = 'credit'
"#
);

// The artist credits of each scanned candidate's draft, under its key: the
// album's, then each track's that names its own.
coven::fragment!(
    DraftCreditRows {
        candidate_key: sql,
        part: sql,
        track_id: sql,
        position: sql,
        assignment_kind: sql,
        person_id: sql,
        name: sql,
        sort_name: sql,
        musicbrainz_artist_id: sql,
        discogs_artist_id: sql,
        credit_key: sql,
        credited_as: sql,
        join_phrase: sql
    },
    r#"
    SELECT scan.candidate_key, 0 AS part, NULL AS track_id, a.position AS position,
        a.assignment_kind, a.person_id, a.name, a.sort_name, a.musicbrainz_artist_id,
        a.discogs_artist_id, a.credit_key, a.credited_as, a.join_phrase
    FROM @crate::tables::folder_scans::row_fragments::ScanContent AS scan
    JOIN import_candidate_album_person_assignment AS a ON a.content_hash = scan.content_hash
    UNION ALL SELECT scan.candidate_key, 1, t.track_id, a.position, a.assignment_kind,
        a.person_id, a.name, a.sort_name, a.musicbrainz_artist_id, a.discogs_artist_id,
        a.credit_key, a.credited_as, a.join_phrase
    FROM @crate::tables::folder_scans::row_fragments::ScanContent AS scan
    JOIN import_candidate_track_person_assignment AS a ON a.content_hash = scan.content_hash
    JOIN import_candidate_track AS t ON t.content_hash = a.content_hash AND t.track_id =
        a.track_id
    WHERE t.person_assignment_kind = 'explicit'
"#
);

coven::fragment!(
    DraftTrackRecord on import_candidate_track { record: sql },
    r#"
    SELECT json_object('track_id', @parent.track_id, 'title',
                    @parent.title, 'assignment_kind', @parent.person_assignment_kind, 'medium',
                    @parent.medium, 'side', @parent.side, 'track_number', @parent.track_number,
                    'stated_length_ms', @parent.stated_length_ms, 'file_kind', @parent.file_kind,
                    'file_id', @parent.file_id, 'sheet_id', @parent.sheet_id, 'slice_index',
                    @parent.slice_index, 'assignments', json((
                SELECT json_group_array(json_object('kind', assignment.assignment_kind,
                    'person_id', assignment.person_id, 'name', CASE assignment.assignment_kind
                    WHEN 'picked' THEN picked.name WHEN 'credit' THEN assignment.name END,
                    'sort_name', CASE assignment.assignment_kind WHEN 'picked' THEN
                    picked.sort_name WHEN 'credit' THEN assignment.sort_name END,
                    'musicbrainz_artist_id', CASE assignment.assignment_kind WHEN 'picked' THEN
                    picked.musicbrainz_artist_id WHEN 'credit' THEN
                    assignment.musicbrainz_artist_id END, 'discogs_artist_id', CASE
                    assignment.assignment_kind WHEN 'picked' THEN picked.discogs_artist_id WHEN
                    'credit' THEN assignment.discogs_artist_id END, 'credit_key',
                    picked_credit.name_key, 'credit_name', picked_credit.name, 'credited_as',
                    assignment.credited_as, 'join_phrase', assignment.join_phrase) ORDER BY
                    assignment.position)
                FROM import_candidate_track_person_assignment AS assignment
                LEFT JOIN @bae_records::records::spread_fragments::PersonRow AS picked ON
                    picked.person_id = assignment.person_id
                LEFT JOIN @bae_records::records::spread_fragments::PersonNameRow AS
                    picked_credit ON picked_credit.person_id = assignment.person_id AND
                    picked_credit.name_key = assignment.credit_key
                WHERE assignment.content_hash = @parent.content_hash AND assignment.track_id =
                    @parent.track_id
                )), 'roles', json((
                SELECT json_group_array(json_object('name', role.name, 'sort_name',
                    role.sort_name, 'musicbrainz_artist_id', role.musicbrainz_artist_id,
                    'discogs_artist_id', role.discogs_artist_id, 'credited_as',
                    role.credited_as, 'source', role.source, 'role', role.role, 'role_words',
                    role.role_words, 'qualifiers', role.qualifiers) ORDER BY role.position)
                FROM import_candidate_track_role AS role
                WHERE role.content_hash = @parent.content_hash AND role.track_id = @parent.track_id
                )), 'works', json((
                SELECT json_group_array(performed.musicbrainz_work_id ORDER BY
                    performed.position)
                FROM import_candidate_track_work AS performed
                WHERE performed.content_hash = @parent.content_hash AND performed.track_id =
                    @parent.track_id
            ))) AS record
"#);

// The tracks of each scanned candidate's draft, under its key.
coven::fragment!(
    DraftTrackRows {
        candidate_key: sql,
        content_hash: sql,
        track_id: sql,
        position: sql,
        title: sql,
        medium: sql,
        side: sql,
        track_number: sql,
        stated_length_ms: sql,
        file_kind: sql,
        file_id: sql,
        sheet_id: sql,
        slice_index: sql,
        track_json: sql
    },
    r#"
    SELECT scan.candidate_key, track.content_hash, track.track_id, track.position,
        track.title, track.medium, track.side, track.track_number, track.stated_length_ms,
        track.file_kind, track.file_id, track.sheet_id, track.slice_index,
        @crate::tables::import_state::row_fragments::DraftTrackRecord(parent: track) AS track_json
    FROM @crate::tables::folder_scans::row_fragments::ScanContent AS scan
    JOIN import_candidate_track AS track ON track.content_hash = scan.content_hash
"#
);

// The mediums of each scanned candidate's draft, under its key.
coven::fragment!(
    DraftMediumRows {
        candidate_key: sql,
        content_hash: sql,
        medium: sql,
        position: sql,
        side_count: sql
    },
    r#"
    SELECT scan.candidate_key, medium.position, medium.content_hash, medium.medium,
        medium.side_count
    FROM @crate::tables::folder_scans::row_fragments::ScanContent AS scan
    JOIN import_candidate_medium AS medium ON medium.content_hash = scan.content_hash
"#
);

// The covers each candidate's linked pressing offers its picker, by the
// candidate's content hash, each cover as `RemoteCover` JSON. A candidate has
// them only while its draft is the one bae read from that pressing.
coven::fragment!(
    OfferedCovers { cover: sql, offered_hash: sql, position: sql, source: sql },
    r#"
    SELECT offered.content_hash AS offered_hash, offered.position, offered.source, offered.cover
    FROM import_candidate_offered_cover AS offered
    WHERE EXISTS (SELECT 1 FROM import_candidate_draft_provenance AS provenance
                  JOIN import_candidate_release_link AS link
                      ON link.content_hash = provenance.content_hash
                     AND link.kind = 'pressing'
                     AND (link.source, link.release_id)
                         = (provenance.source, provenance.release_id)
                  WHERE provenance.content_hash = offered.content_hash
                    AND provenance.kind = 'external_release')
"#
);

// Every catalog release a candidate's rows name: a match, the release its
// draft was made from, its link, or a partner of its link. A release that two
// rows name is here twice.
coven::fragment!(
    NamedReleases { source: sql, release_id: sql },
    r#"
    SELECT found.source, found.release_id FROM import_candidate_match AS found
    UNION ALL
    SELECT provenance.source, provenance.release_id
    FROM import_candidate_draft_provenance AS provenance
    UNION ALL
    SELECT link.source, link.release_id FROM import_candidate_release_link AS link
    UNION ALL
    SELECT partner.source, partner.release_id
    FROM import_candidate_release_link_partner AS partner
"#
);

// How far the batch of identifications in flight has got, `identified` ended
// of `admitted`, both 0 with no batch open, which stores no count row; and how
// many candidates an import holds, whatever step it has reached.
coven::fragment!(
    ImportProgress { identified: sql, admitted: sql, imports_in_flight: sql },
    r#"
    SELECT COALESCE(batch.ended, 0) AS identified,
           COALESCE(batch.admitted, 0) AS admitted,
           (SELECT COUNT(*) FROM import_candidate_standing AS standing
            WHERE standing.import_step IS NOT NULL) AS imports_in_flight
    FROM (SELECT 1) AS one
    LEFT JOIN import_identification_count AS batch ON batch.singleton = 1
"#
);
