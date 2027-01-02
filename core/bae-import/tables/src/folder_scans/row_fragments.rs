//! The folder scans' rows that other domains' fragments spread to reach them.

// Every candidate the scans hold: the key its rows are under, the files it
// reads, and its name.
coven::fragment!(
    HeldCandidates { content_hash: sql, name: sql, path: sql, watched_folder_path: sql },
    r#"
    SELECT scan.watched_folder_path, scan.path, scan.content_hash, scan.name
    FROM scan_candidate AS scan
"#
);

// Every release the scans read from one folder, not a grouping's: the folder
// it was read from and the grouping that takes it in, if one does.
coven::fragment!(
    HeldFolderReleases { folder: sql, grouping_key: sql, path: sql, watched_folder_path: sql },
    r#"
    SELECT scan.watched_folder_path, scan.path, scan.folder, scan.grouping_key
    FROM scan_candidate AS scan
    WHERE scan.source_kind = 'folder'
"#
);

// Every image file a scanned candidate holds, at the version the scan read,
// with the volume of the candidate's watched folder.
coven::fragment!(
    HeldArtworkFiles {
        absolute_path: sql,
        candidate_path: sql,
        modified_at_ns: sql,
        size: sql,
        volume: sql,
        watched_folder_path: sql
    },
    r#"
    SELECT file.watched_folder_path, file.candidate_path, file.absolute_path, file.size,
           file.modified_at_ns, root.volume
    FROM scan_candidate_file AS file
    JOIN folder_scan_roots AS root ON root.watched_folder_path = file.watched_folder_path
    WHERE file.role = 'artwork'
"#
);

// Every candidate the scans hold, under its key, with the volume of its
// watched folder.
coven::fragment!(
    HeldCandidateVolumes { path: sql, volume: sql, watched_folder_path: sql },
    r#"
    SELECT scan.watched_folder_path, scan.path, root.volume
    FROM scan_candidate AS scan
    JOIN folder_scan_roots AS root ON root.watched_folder_path = scan.watched_folder_path
"#
);

// Each candidate's content hash, the revision of its file decisions and
// whether the scan settled on it, under its key.
coven::fragment!(
    ScanContent { content_hash: sql, file_edit_revision: sql, candidate_key: sql, settled: sql },
    r#"
    SELECT scan.path AS candidate_key, scan.content_hash, scan.file_edit_revision,
        scan.kind = 'valid' AS settled
    FROM scan_candidate AS scan
"#
);

// Each candidate's grouping, under its key.
coven::fragment!(
    ScanGrouping { grouping_key: sql, candidate_key: sql },
    r#"
    SELECT scan.path AS candidate_key, scan.grouping_key
    FROM scan_candidate AS scan
"#
);

// Each candidate's parts, under its key.
coven::fragment!(
    CandidatePartRows { candidate_key: sql },
    r#"
    SELECT candidate.path AS candidate_key
    FROM scan_candidate AS candidate
    JOIN scan_candidate_part AS part ON part.watched_folder_path =
        candidate.watched_folder_path AND part.candidate_path = candidate.path
"#
);

// Each candidate's files, under its key.
coven::fragment!(
    CandidateFiles complete {
        candidate_key: sql,
        position: sql,
        role: sql,
        sheet_binding: sql,
        sheet_binding_codec: sql,
        sheet_place: sql,
        sheet_medium: sql,
        sheet_side: sql,
        audio_content_type: sql,
        audio_sample_rate_hz: sql,
        audio_bits_per_sample: sql,
        audio_bitrate_kbps: sql,
        audio_channels: sql,
        audio_duration_ms: sql
    },
    r#"
    SELECT candidate.path AS candidate_key, file.position, file.relative_path, file.file_name,
        file.absolute_path, file.size, file.modified_at_ns, file.role, file.sheet_binding,
        file.sheet_binding_codec, file.sheet_place, file.sheet_medium, file.sheet_side,
        file.audio_content_type, file.audio_sample_rate_hz, file.audio_bits_per_sample,
        file.audio_bitrate_kbps, file.audio_channels, file.audio_duration_ms
    FROM scan_candidate AS candidate
    CROSS JOIN scan_candidate_file AS file ON file.watched_folder_path =
        candidate.watched_folder_path AND file.candidate_path = candidate.path
"#
);

// The files of each candidate that bae can show as its pictures: artwork of a
// format a cover can be made from. The cover picker offers them, and the pane
// shows them as images and leaves them out of its Files list.
coven::fragment!(
    ShowableArtwork {
        candidate_key: sql,
        position: sql,
        relative_path: sql,
        absolute_path: sql,
        size: sql,
        modified_at_ns: sql
    },
    r#"
    SELECT offered.candidate_key, offered.position, offered.relative_path,
           offered.absolute_path, offered.size, offered.modified_at_ns
    FROM @crate::folder_scans::row_fragments::CandidateFiles AS offered
    WHERE offered.role = 'artwork' AND bae_supported_cover(offered.relative_path)
"#
);

// Each embedded picture of each candidate's tag snapshot as the picker lists it,
// under the candidate's key: its place among them, what the tag that first holds
// it says it shows, and how many of the candidate's audio files hold it.
coven::fragment!(
    CandidateEmbeddedPictureEntries {
        entry_file_count: sql,
        candidate_key: sql,
        entry_hash: sql,
        entry_picture_type: sql,
        entry_position: sql
    },
    r#"
    SELECT candidate.path AS candidate_key, picture.hash AS entry_hash,
        picture.position AS entry_position,
        (SELECT held.picture_type
         FROM scan_candidate_file_picture AS held
         JOIN scan_candidate_file AS file
           ON file.watched_folder_path = held.watched_folder_path
          AND file.candidate_path = held.candidate_path
          AND file.relative_path = held.relative_path
         WHERE held.watched_folder_path = picture.watched_folder_path
           AND held.candidate_path = picture.candidate_path AND held.hash = picture.hash
         ORDER BY file.position, held.place
         LIMIT 1) AS entry_picture_type,
        (SELECT COUNT(DISTINCT held.relative_path)
         FROM scan_candidate_file_picture AS held
         WHERE held.watched_folder_path = picture.watched_folder_path
           AND held.candidate_path = picture.candidate_path
           AND held.hash = picture.hash) AS entry_file_count
    FROM scan_candidate AS candidate
    JOIN scan_candidate_embedded_picture AS picture ON picture.watched_folder_path =
        candidate.watched_folder_path AND picture.candidate_path = candidate.path
"#
);

// Each embedded picture of each candidate's tag snapshot, by hash, under the
// candidate's key.
coven::fragment!(
    CandidateEmbeddedPictures { candidate_key: sql, hash: sql },
    r#"
    SELECT candidate.path AS candidate_key, picture.hash
    FROM scan_candidate AS candidate
    JOIN scan_candidate_embedded_picture AS picture ON picture.watched_folder_path =
        candidate.watched_folder_path AND picture.candidate_path = candidate.path
"#
);

// Each candidate's units, under its key.
coven::fragment!(
    CandidateUnits {
        candidate_key: sql,
        position: sql,
        file_kind: sql,
        file_id: sql,
        sheet_id: sql,
        slice_index: sql,
        cue_track_position: sql,
        duration_ms: sql,
        start_sample: sql,
        end_sample: sql,
        pregap_file_id: sql
    },
    r#"
    SELECT candidate.path AS candidate_key, unit.position, unit.file_kind, unit.file_id,
        unit.sheet_id, unit.slice_index, unit.cue_track_position, unit.duration_ms,
        unit.start_sample, unit.end_sample, unit.pregap_file_id
    FROM scan_candidate AS candidate
    JOIN scan_candidate_unit AS unit ON unit.watched_folder_path =
        candidate.watched_folder_path AND unit.candidate_path = candidate.path
"#
);

// Each of a candidate's track sheets that lays out an audio track, under the
// candidate's key.
coven::fragment!(
    SheetsWithAudioTracks { sheet_relative_path: sql, candidate_key: sql },
    r#"
    SELECT candidate.path AS candidate_key, sheet.sheet_relative_path
    FROM scan_candidate AS candidate
    JOIN scan_cue_sheet AS sheet ON sheet.watched_folder_path =
        candidate.watched_folder_path AND sheet.candidate_path = candidate.path
    WHERE EXISTS (
        SELECT 1
        FROM scan_cue_track AS track
        WHERE track.watched_folder_path = sheet.watched_folder_path
            AND track.candidate_path = sheet.candidate_path
            AND track.sheet_relative_path = sheet.sheet_relative_path
            AND track.mode = 'audio')
"#
);

// Each candidate's CUE tracks, under its key.
coven::fragment!(
    CandidateCueTracks {
        candidate_key: sql,
        position: sql,
        sheet_relative_path: sql,
        start_cue_frames: sql
    },
    r#"
    SELECT candidate.path AS candidate_key, track.sheet_relative_path, track.position,
        track.start_cue_frames
    FROM scan_candidate AS candidate
    JOIN scan_cue_track AS track ON track.watched_folder_path =
        candidate.watched_folder_path AND track.candidate_path = candidate.path
"#
);

// The audio each candidate's CUE sheets name, under its key.
coven::fragment!(
    CandidateSheetAudio {
        audio_relative_path: sql,
        candidate_key: sql,
        file_reference: sql,
        sheet_relative_path: sql
    },
    r#"
    SELECT candidate.path AS candidate_key, bound.sheet_relative_path, bound.file_reference,
        bound.audio_relative_path
    FROM scan_candidate AS candidate
    JOIN scan_sheet_audio_file AS bound ON bound.watched_folder_path =
        candidate.watched_folder_path AND bound.candidate_path = candidate.path
"#
);

// The audio each candidate offers for its CUE sheets' references, under its
// key.
coven::fragment!(
    CandidateSheetOffers {
        audio_relative_path: sql,
        candidate_key: sql,
        codec: sql,
        file_reference: sql,
        offer: sql,
        sheet_relative_path: sql
    },
    r#"
    SELECT candidate.path AS candidate_key, offered.sheet_relative_path,
        offered.file_reference, offered.audio_relative_path, offered.offer, offered.codec
    FROM scan_candidate AS candidate
    JOIN scan_candidate_sheet_offer AS offered ON offered.watched_folder_path =
        candidate.watched_folder_path AND offered.candidate_path = candidate.path
"#
);

// The file references of the CUE sheets of each candidate in `keys`, under
// its key, each with its first place in its sheet's audio tracks. The read
// takes its keys, where the other row sets leave the read that spreads them to
// narrow them, because coven passes no condition into a read that calls a
// window function.
coven::fragment!(
    CandidateSheetReferences with keys(candidate_key BLOB) {
        candidate_key: sql,
        sheet: sql,
        file_reference: sql,
        seq: sql
    },
    r#"
    SELECT candidate_key, sheet, file_reference, MIN(seq) AS seq
    FROM (
        SELECT candidate_key, sheet, file_reference, ROW_NUMBER() OVER (
            PARTITION BY candidate_key, sheet ORDER BY track_position, part, index_position) AS seq
        FROM (
            SELECT keys.candidate_key, ct.sheet_relative_path AS sheet,
                ci.file_reference, ct.position AS track_position, 0 AS part,
                ci.position AS index_position
            FROM keys
            CROSS JOIN scan_candidate AS candidate ON candidate.path = keys.candidate_key
            CROSS JOIN scan_cue_track AS ct
                ON ct.watched_folder_path = candidate.watched_folder_path
                AND ct.candidate_path = candidate.path
            CROSS JOIN scan_cue_index AS ci ON (ci.watched_folder_path, ci.candidate_path,
                ci.sheet_relative_path, ci.track_position) = (ct.watched_folder_path,
                ct.candidate_path, ct.sheet_relative_path, ct.position)
            WHERE ct.mode = 'audio'
            UNION ALL SELECT keys.candidate_key, ct.sheet_relative_path, ct.file_reference,
                ct.position, 1, 0
            FROM keys
            CROSS JOIN scan_candidate AS candidate ON candidate.path = keys.candidate_key
            CROSS JOIN scan_cue_track AS ct
                ON ct.watched_folder_path = candidate.watched_folder_path
                AND ct.candidate_path = candidate.path
            WHERE ct.mode = 'audio'
        )
    )
    GROUP BY candidate_key, sheet, file_reference
"#);

// The keys of what a pass over the watched folder `root` knows of it, a row
// for each, with the other columns NULL: its entries, its sidecars,
// the content hashes in `decided` and the groupings in `anchored`. A read
// joins what is stored under each key to its row.
coven::fragment!(
    RootKeys(root: Vec<u8>) with decided(content_hash TEXT), anchored(grouping_key BLOB) {
        item_key: sql,
        sidecar_key: sql,
        decided_hash: sql,
        anchored_key: sql
    },
    r#"
    SELECT candidate.path AS item_key, NULL AS sidecar_key, NULL AS decided_hash,
        NULL AS anchored_key
    FROM scan_candidate AS candidate
    WHERE candidate.watched_folder_path = :root
    UNION ALL
    SELECT NULL, sidecar.folder, NULL, NULL
    FROM scan_sidecar AS sidecar
    WHERE sidecar.watched_folder_path = :root
    UNION ALL
    SELECT NULL, NULL, decided.content_hash, NULL FROM decided
    UNION ALL
    SELECT NULL, NULL, NULL, anchored.grouping_key FROM anchored
"#
);

// The keys of what the store holds of the one folder in `under`, of the watched
// folder `root`, a row for each, with the other columns NULL: the scanned entries
// and the sidecars of the folder and of the folders below it, whose paths run
// from `below_first` to `below_past`, and the groupings in `anchored`.
coven::fragment!(
    FolderKeys(root: Vec<u8>)
        with under(folder BLOB, below_first BLOB, below_past BLOB), anchored(grouping_key BLOB) {
        item_key: sql,
        sidecar_key: sql,
        anchored_key: sql
    },
    r#"
    SELECT candidate.path AS item_key, NULL AS sidecar_key, NULL AS anchored_key
    FROM under
    CROSS JOIN scan_candidate AS candidate
    WHERE candidate.watched_folder_path = :root AND candidate.source_kind = 'folder'
        AND candidate.folder >= under.folder AND candidate.folder < under.below_past
        AND (candidate.folder = under.folder OR candidate.folder >= under.below_first)
    UNION ALL
    SELECT NULL, sidecar.folder, NULL
    FROM under
    CROSS JOIN scan_sidecar AS sidecar
    WHERE sidecar.watched_folder_path = :root
        AND sidecar.folder >= under.folder AND sidecar.folder < under.below_past
        AND (sidecar.folder = under.folder OR sidecar.folder >= under.below_first)
    UNION ALL
    SELECT NULL, NULL, anchored.grouping_key FROM anchored
"#
);

// Every file of each folder that failed validation, as its scan stored it.
coven::fragment!(
    InvalidFolderFiles {
        candidate_key: sql,
        position: sql,
        relative_path: sql,
        absolute_path: sql,
        size: sql,
        modified_at_ns: sql,
        role: sql,
        audio_damage: sql,
        audio_bits: sql,
        document_kind: sql
    },
    r#"
    SELECT candidate.path AS candidate_key, file.position, file.relative_path, file.absolute_path,
        file.size, file.modified_at_ns, file.role, file.audio_damage, file.audio_bits,
        file.document_kind
    FROM scan_candidate AS candidate
    JOIN scan_skipped_file AS file ON file.watched_folder_path =
        candidate.watched_folder_path AND file.candidate_path = candidate.path
    WHERE candidate.kind = 'invalid'
"#
);

impl CandidateFiles {
    /// The file's name in the release.
    pub fn relative_path(&self) -> &str {
        &self.relative_path
    }

    /// The file's own name.
    pub fn file_name(&self) -> &str {
        &self.file_name
    }

    /// The file's full path, as coven stores it.
    pub fn absolute_path(&self) -> &[u8] {
        &self.absolute_path
    }

    /// The file's size in bytes.
    pub fn size(&self) -> i64 {
        self.size
    }

    /// When the file was last modified, in nanoseconds since the epoch.
    pub fn modified_at_ns(&self) -> i64 {
        self.modified_at_ns
    }
}

// How many scans have ended having read their folder whole.
coven::fragment!(
    WholeScans { whole_scans_ended: i64 },
    r#"
    SELECT scans.whole_scans_ended
    FROM folder_scan_generation_sequence AS scans
    WHERE scans.singleton = 1
"#
);
