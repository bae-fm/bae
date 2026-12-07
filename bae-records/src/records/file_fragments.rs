//! A release's files as its detail and its editor list them, over rows the
//! caller gives, and which of a folder's or a release's files no track plays.

// The content types of the images bae can show: the formats a cover can be
// made from (`ContentType::SUPPORTED_COVERS`). The gallery shows these images,
// and a release's Files list leaves them out, so each image of a release is in
// exactly one of them.
coven::fragment!(
    ShowableImageTypes complete { content_type: String },
    r#"
    SELECT 'image/jpeg' AS content_type
    UNION ALL SELECT 'image/png'
    UNION ALL SELECT 'image/gif'
    UNION ALL SELECT 'image/webp'
"#
);

// The files of `listed` that a Files list shows. `listed.showable_image` is
// true for each file the gallery shows as an image, `audio_reads` names the
// audio file each track's segment reads, and `carving_sheets` the CUE sheet
// that carves each track a sheet carves. The list leaves out the files a track
// plays from (a file a track reads and a sheet that carves a track) and the
// images the gallery shows. Every other file is listed: a sheet that carves no track, an
// audio file no track reads, and an image in a format bae cannot show. The
// import pane supplies the scan's rows and the library its own, so both list
// a release's files by this one rule. The two relations are apart so that
// SQLite can look each file up by an index, rather than build a union of both
// again for each file.
coven::fragment!(
    UnplayedFiles complete
    with listed(file_id TEXT, showable_image INTEGER),
         audio_reads(file_id TEXT),
         carving_sheets(file_id TEXT)
    { file_id: String },
    r#"
    SELECT listed.file_id
    FROM listed
    WHERE NOT listed.showable_image
      AND NOT EXISTS (SELECT 1 FROM audio_reads AS heard
                      WHERE heard.file_id = listed.file_id)
      AND NOT EXISTS (SELECT 1 FROM carving_sheets AS cut
                      WHERE cut.file_id = listed.file_id)
"#
);

// Each release file's row, with the columns of `release_files` that
// [`FileDocuments`] and [`ReleaseFiles`] take as their `files`.
coven::fragment!(
    ReleaseFileColumns complete {
        file: coven::FileId,
        source_audio_duration_ms: Option<u64>,
    },
    r#"
    SELECT file.id, file.release_id, file.original_filename, file.content_type,
           file.created_at, file.file, file.role, file.document_kind, file.source_audio_layout,
           file.source_audio_content_type, file.source_audio_container,
           file.source_audio_duration_ms, file.source_audio_sample_rate_hz,
           file.source_audio_bits_per_sample, file.source_audio_bitrate_kbps,
           file.source_audio_channels
    FROM release_files AS file
"#
);

// Each release file's row with its size and whether it is stored, as coven
// records them of the file it references. The row is one table's, each value
// from coven a subquery, so a read can join it on the right of a LEFT JOIN
// and still walk the index of `release_files` its order names.
coven::fragment!(
    ReleaseFileRecord complete { file_size: Option<u64>, stored: Option<bool> },
    r#"
    SELECT listed.*,
           (SELECT coven.size FROM coven_files AS coven WHERE coven.id = listed.file)
               AS file_size,
           (SELECT coven.hash IS NOT NULL FROM coven_files AS coven WHERE coven.id = listed.file)
               AS stored
    FROM @crate::records::file_fragments::ReleaseFileColumns AS listed
"#
);

// Each release file as [`ReleaseFileRecord`] states it, with whether it is
// an image bae can show ([`ShowableImageTypes`]), which a release's gallery
// shows, and whether a track plays from it: a file a track's audio reads, or
// a CUE sheet that carves a track. A release's Files list shows each file
// that is neither ([`UnplayedFiles`]).
coven::fragment!(
    ReleaseFile complete { showable_image: bool, plays_tracks: bool },
    r#"
    SELECT record.*,
           record.content_type IN (
               SELECT shown.content_type
               FROM @crate::records::file_fragments::ShowableImageTypes AS shown)
               AS showable_image,
           (EXISTS (SELECT 1 FROM audio_format_segments AS segment
                    WHERE segment.file_id = record.id)
            OR EXISTS (SELECT 1 FROM carved_tracks AS cut
                       WHERE cut.sheet_file_id = record.id)) AS plays_tracks
    FROM @crate::records::file_fragments::ReleaseFileRecord AS record
"#
);

// Each release file's name and size, and the file coven stores its bytes as:
// what a row of a file list shows and follows its transfers by. Like
// [`ReleaseFileRecord`], the row is one table's.
coven::fragment!(
    ReleaseFileName complete { file: coven::FileId, file_size: Option<u64> },
    r#"
    SELECT listed.id, listed.release_id, listed.original_filename, listed.file,
           (SELECT coven.size FROM coven_files AS coven WHERE coven.id = listed.file)
               AS file_size
    FROM release_files AS listed
"#
);

// Each release file `files` gives, with the columns of `release_files`: its
// id as `document_file_id`, its name, content type and size, and `file_json`,
// the JSON object every list of a release's files holds it as.
coven::fragment!(
    FileDocuments
    with files(
        id TEXT, release_id TEXT, original_filename TEXT, content_type TEXT, created_at TEXT,
        file TEXT, role TEXT, document_kind TEXT, source_audio_layout TEXT,
        source_audio_content_type TEXT, source_audio_container TEXT,
        source_audio_duration_ms INTEGER, source_audio_sample_rate_hz INTEGER,
        source_audio_bits_per_sample INTEGER, source_audio_bitrate_kbps INTEGER,
        source_audio_channels INTEGER
    )
    {
        document_file_id: sql,
        original_filename: sql,
        content_type: sql,
        file_size: sql,
        file_json: String
    },
    r#"
    SELECT f.id AS document_file_id, f.original_filename, f.content_type,
           stored.size AS file_size,
           json_object(
               'id', f.id, 'release_id', f.release_id,
               'original_filename', f.original_filename, 'content_type', f.content_type,
               'created_at', f.created_at, 'file', f.file, 'role', f.role,
               'document_kind', f.document_kind,
               'source_audio_layout', f.source_audio_layout,
               'source_audio_content_type', f.source_audio_content_type,
               'source_audio_container', f.source_audio_container,
               'source_audio_duration_ms', f.source_audio_duration_ms,
               'source_audio_sample_rate_hz', f.source_audio_sample_rate_hz,
               'source_audio_bits_per_sample', f.source_audio_bits_per_sample,
               'source_audio_bitrate_kbps', f.source_audio_bitrate_kbps,
               'source_audio_channels', f.source_audio_channels,
               'file_size', stored.size, 'stored', stored.hash IS NOT NULL) AS file_json
    FROM files AS f
    JOIN coven_files AS stored ON stored.id = f.file
"#
);

// Each file of the rows `files` gives (the release's own, with the columns of
// `release_files`) as a row of a release's file lists: its id and name, its
// size, `file_json`, the JSON object every list of a release's files holds it
// as, whether the gallery shows it as an image (`showable`), and whether the
// Files list shows it (`in_files`, the files no track plays from,
// [`UnplayedFiles`]). A track plays from each file `segments` reads and from
// each CUE sheet `carved` names. `sheets` gives each CUE sheet none of whose
// tracks stay the JSON of its row, which `sheet_without_tracks` holds for that
// file. The rows have no order; a list orders them by the release's file order
// (natural order of their names, case aside, id breaking a tie). The release
// detail and the release editor list a release's files by these rows, so each
// rule is written once. Every column is for SQL alone: the reads that spread
// the rows type the columns their callers read.
coven::fragment!(
    ListedReleaseFiles
    with files(
        id TEXT, release_id TEXT, original_filename TEXT, content_type TEXT, created_at TEXT,
        file TEXT, role TEXT, document_kind TEXT, source_audio_layout TEXT,
        source_audio_content_type TEXT, source_audio_container TEXT,
        source_audio_duration_ms INTEGER, source_audio_sample_rate_hz INTEGER,
        source_audio_bits_per_sample INTEGER, source_audio_bitrate_kbps INTEGER,
        source_audio_channels INTEGER
    ), segments(file_id TEXT), carved(sheet_file_id TEXT), sheets(file_id TEXT, sheet TEXT)
    {
        listed_file_id: sql,
        listed_name: sql,
        showable: sql,
        in_files: sql,
        listed_size: sql,
        file_json: sql,
        sheet_without_tracks: sql
    },
    r#"
    WITH unplayed AS (
        SELECT free.file_id
        FROM @crate::records::file_fragments::UnplayedFiles(
            listed: (SELECT image.id, image.content_type IN (
                         SELECT shown.content_type
                         FROM @crate::records::file_fragments::ShowableImageTypes AS shown)
                     FROM files AS image),
            audio_reads: (SELECT segment.file_id FROM segments AS segment),
            carving_sheets: (SELECT cut.sheet_file_id FROM carved AS cut)) AS free)
    SELECT f.document_file_id AS listed_file_id, f.original_filename AS listed_name,
           f.content_type IN (
               SELECT shown.content_type
               FROM @crate::records::file_fragments::ShowableImageTypes AS shown) AS showable,
           free.file_id IS NOT NULL AS in_files,
           f.file_size AS listed_size, f.file_json,
           (SELECT replaced.sheet FROM sheets AS replaced
            WHERE replaced.file_id = f.document_file_id) AS sheet_without_tracks
    FROM @crate::records::file_fragments::FileDocuments(files: (SELECT * FROM files)) AS f
    LEFT JOIN unplayed AS free ON free.file_id = f.document_file_id
"#
);

// The summary of the audio of the rows `files` gives (the release's own, with
// the columns of `release_files`), in the release's file order, as a JSON
// object that [`SourceAudioSummary::deserialize_stored`] reads, or NULL when
// no file counts.
coven::fragment!(
    FilesAudioSummary
    with files(
        id TEXT, original_filename TEXT, source_audio_layout TEXT,
        source_audio_content_type TEXT, source_audio_duration_ms INTEGER,
        source_audio_sample_rate_hz INTEGER, source_audio_bits_per_sample INTEGER,
        source_audio_bitrate_kbps INTEGER, source_audio_channels INTEGER
    ) { files_audio: sql },
    r#"
    SELECT summed.summary AS files_audio
    FROM @crate::source_audio::AudioSummary(
        counted: (SELECT ROW_NUMBER() OVER (
                          ORDER BY audio.original_filename COLLATE natural_order, audio.id),
                         audio.source_audio_layout,
                         audio.source_audio_content_type,
                         audio.source_audio_sample_rate_hz,
                         audio.source_audio_bits_per_sample,
                         audio.source_audio_bitrate_kbps,
                         audio.source_audio_channels,
                         audio.source_audio_duration_ms
                  FROM files AS audio)) AS summed
"#
);

// The release's files, from the rows `files` gives (the release's own, with
// the columns of `release_files`), as one JSON object: every file, and among
// them the images the gallery shows and the files no track plays from
// ([`ListedReleaseFiles`]), each in the release's file order, with the number
// of files, the number of images, the files' total size and the summary of
// their audio ([`FilesAudioSummary`]).
coven::fragment!(
    ReleaseFiles on releases
    with files(
        id TEXT, release_id TEXT, original_filename TEXT, content_type TEXT, created_at TEXT,
        file TEXT, role TEXT, document_kind TEXT, source_audio_layout TEXT,
        source_audio_content_type TEXT, source_audio_container TEXT,
        source_audio_duration_ms INTEGER, source_audio_sample_rate_hz INTEGER,
        source_audio_bits_per_sample INTEGER, source_audio_bitrate_kbps INTEGER,
        source_audio_channels INTEGER
    ), segments(file_id TEXT), carved(sheet_file_id TEXT)
    { release_files: String },
    r#"
    WITH listed AS (
        SELECT row.*
        FROM @crate::records::file_fragments::ListedReleaseFiles(
            files: (SELECT * FROM files), segments: (SELECT file_id FROM segments),
            carved: (SELECT sheet_file_id FROM carved),
            sheets: (SELECT NULL, NULL WHERE 0)) AS row)
    SELECT json_object(
               'files', json(json_group_array(json(listed.file_json)
                    ORDER BY listed.listed_name COLLATE natural_order, listed.listed_file_id)),
               'images', json(json_group_array(json(listed.file_json)
                    ORDER BY listed.listed_name COLLATE natural_order, listed.listed_file_id)
                    FILTER (WHERE listed.showable)),
               'others', json(json_group_array(json(listed.file_json)
                    ORDER BY listed.listed_name COLLATE natural_order, listed.listed_file_id)
                    FILTER (WHERE listed.in_files)),
               'count', COUNT(*),
               'total_size', COALESCE(SUM(listed.listed_size), 0),
               'source_audio', json((
                    SELECT summed.files_audio
                    FROM @crate::records::file_fragments::FilesAudioSummary(
                        files: (SELECT id, original_filename, source_audio_layout,
                                       source_audio_content_type, source_audio_duration_ms,
                                       source_audio_sample_rate_hz, source_audio_bits_per_sample,
                                       source_audio_bitrate_kbps, source_audio_channels
                                FROM files)) AS summed))) AS release_files
    FROM listed
"#
);

// [`ShowableImageTypes`]'s rows, which a test compares with the formats a
// cover can be made from.
#[cfg(test)]
coven::read!(
    ShownImageTypes,
    r#"
    SELECT shown.*
    FROM @crate::records::file_fragments::ShowableImageTypes AS shown
"#
);

// The files of the release `release` as [`ReleaseFile`] states them, in the
// release's file order.
#[cfg(test)]
coven::read!(
    FilesOfRelease(release: String),
    r#"
    SELECT listed.*
    FROM @crate::records::file_fragments::ReleaseFile AS listed
    WHERE listed.release_id = :release
    ORDER BY listed.original_filename COLLATE natural_order, listed.id
"#
);

#[cfg(test)]
#[path = "file_fragments_tests.rs"]
mod tests;
