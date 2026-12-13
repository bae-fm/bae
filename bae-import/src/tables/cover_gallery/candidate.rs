//! The cover picker for a candidate, read in one statement over its state and files.

// The gallery of the candidate `:key`. The fetched covers show only while the
// candidate's link is the link this device fetched them for; before such a
// fetch, the covers its draft's pressing offered show, while its state is the
// one its scanned files hold. The candidate's own cover is the one its draft
// chose.
coven::read!(
    CandidateGallery(key: crate::CandidateKey) { fetched: Option<bool> },
    r#"
    WITH scanned AS (
        SELECT scan.*
        FROM @crate::tables::folder_scans::row_fragments::ScanContent AS scan WHERE scan.candidate_key = :key
        LIMIT 1
    ),
    fetched_covers AS (
        SELECT fetch.content_hash, fetch.linked
        FROM @crate::tables::import_state::cover_fetch::CurrentCandidateCoverFetch AS fetch
        JOIN scanned ON scanned.content_hash = fetch.content_hash
    ),
    own AS (
        SELECT cover.*
        FROM @crate::tables::import_state::listed_fragments::ListedCover AS cover
    ),
    chosen (kind, key) AS (
        SELECT CASE own.cover_kind WHEN 'local' THEN 'file' ELSE own.cover_kind END,
               COALESCE(own.cover_file_id, own.cover_embedded_hash, own.cover_url)
        FROM own
        JOIN scanned ON scanned.content_hash = own.cover_hash
    ),
    offers AS (
        SELECT offered.*
        FROM @crate::tables::import_state::row_fragments::OfferedCovers AS offered
    ),
    shown (rank, pos, kind, key, item) AS (
        SELECT 1, entry.position, 'remote', json_extract(entry.cover, '$.image.url'),
               json_object('kind', 'remote', 'cover', json(entry.cover))
        FROM @crate::tables::import_state::cover_fetch::CandidateCoverEntries AS entry
        JOIN fetched_covers ON fetched_covers.content_hash = entry.content_hash
        UNION ALL
        SELECT 1, offers.position, 'remote', json_extract(offers.cover, '$.image.url'),
               json_object('kind', 'remote', 'cover', json(offers.cover))
        FROM offers
        JOIN scanned ON scanned.content_hash = offers.offered_hash
        WHERE NOT EXISTS (SELECT 1 FROM fetched_covers)
          AND EXISTS (SELECT 1
                      FROM @crate::tables::import_state::current_owner::CurrentOwner(
                          keys: (SELECT :key AS candidate_key)) AS owner)
        UNION ALL
        SELECT 2, file.position, 'file', file.relative_path,
               json_object('kind', 'folder_file', 'id', file.relative_path,
                           'path', hex(file.absolute_path), 'size', file.size,
                           'modified_at_ns', file.modified_at_ns)
        FROM @crate::tables::folder_scans::row_fragments::ShowableArtwork AS file WHERE file.candidate_key = :key
        UNION ALL
        SELECT 3, picture.entry_position, 'embedded', picture.entry_hash,
               json_object('kind', 'candidate_embedded', 'hash', picture.entry_hash,
                           'picture_type', picture.entry_picture_type,
                           'file_count', picture.entry_file_count)
        FROM @crate::tables::folder_scans::row_fragments::CandidateEmbeddedPictureEntries
            AS picture
        WHERE picture.candidate_key = :key
    )
    SELECT (SELECT fetched_covers.linked FROM fetched_covers) AS fetched, walk.*
    FROM @crate::tables::cover_gallery::walk::PickerWalk(
        items: (
            SELECT shown.rank, shown.pos, shown.kind, shown.key,
                   EXISTS (SELECT 1 FROM chosen
                           WHERE (chosen.kind, chosen.key) = (shown.kind, shown.key)),
                   shown.item
            FROM shown
        )) AS walk
"#
);
