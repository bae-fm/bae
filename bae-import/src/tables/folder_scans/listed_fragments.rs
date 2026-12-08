//! What the folder scans offer the import list's rows: each release's scan
//! row, with what a folder that failed validation shows, and the versions of
//! the files a chosen cover reads.

// Each release's scan row. `listed_invalid_tags` are the album title and
// credits its tags give a folder that failed validation, as a JSON array, and
// `listed_invalid_cover` is the image it leads with (`LeadingImage`).
coven::fragment!(
    ListedScan {
        listed_invalid_tags: Option<String>,
        listed_content_hash: sql,
        listed_revision: sql
    },
    r#"
    SELECT scan.watched_folder_path AS listed_root, scan.path AS listed_key,
        scan.name AS listed_name, scan.content_hash AS listed_content_hash,
        scan.file_edit_revision AS listed_revision, scan.grouping_key AS listed_grouping_key,
        scan.folder AS listed_folder, scan.invalid_reason AS listed_invalid_reason,
        scan.invalid_file_name AS listed_invalid_file_name,
        scan.invalid_damaged_audio AS listed_damaged_audio,
        scan.invalid_audio_bits AS listed_audio_bits,
        (SELECT json_array(tags.album_title, tags.credits)
         FROM scan_skipped_tags AS tags
         WHERE tags.watched_folder_path = scan.watched_folder_path
           AND tags.candidate_path = scan.path) AS listed_invalid_tags,
        @crate::tables::folder_scans::fragments::LeadingImage(parent: scan)
            AS listed_invalid_cover
    FROM scan_candidate AS scan
"#
);

// Each of a release's files as the scan read it.
coven::fragment!(
    ListedFile {
        file_candidate: sql,
        file_modified: sql,
        file_name: sql,
        file_path: sql,
        file_root: sql,
        file_size: sql
    },
    r#"
    SELECT file.watched_folder_path AS file_root, file.candidate_path AS file_candidate,
        file.relative_path AS file_name, file.absolute_path AS file_path,
        file.size AS file_size, file.modified_at_ns AS file_modified
    FROM scan_candidate_file AS file
"#
);

// The embedded pictures each release's file-tag snapshot holds, by hash.
coven::fragment!(
    ListedEmbeddedPicture { picture_candidate: sql, picture_hash: sql, picture_root: sql },
    r#"
    SELECT picture.watched_folder_path AS picture_root,
        picture.candidate_path AS picture_candidate, picture.hash AS picture_hash
    FROM scan_candidate_embedded_picture AS picture
"#
);
