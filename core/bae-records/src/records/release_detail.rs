//! A release as its detail reads it: its credits by role, its files with the lists among them, its
//! records, the other device its audio is on, and whether it is pinned,
//! stored, or queued to upload. [`ReleaseDetail`] is the one statement of it,
//! which every read of a release's detail spreads, and [`ReleaseTrackList`],
//! its tracks by side with their credits and works.

use super::read::*;
use super::*;
use bae_store::OtherDevice;

// One release's detail, a row for each release: its row's columns, then its
// labels, barcodes, media, Discogs details, total length, credits, files,
// records, storage row, cover and number in its album. Its tracks are
// [`ReleaseTrackList`]'s.
coven::fragment!(
    ReleaseDetail complete {
        release_number: Option<i64>
    },
    r#"
    SELECT rel.id AS detail_release_id, rel.album_order, held.*,
           @crate::records::track_group_fragments::TotalDuration(parent: rel)
               AS total_duration,
           @crate::records::file_fragments::ReleaseFiles(
               parent: rel,
               files: (SELECT file.*
                       FROM @crate::records::file_fragments::ReleaseFileColumns AS file
                       WHERE file.release_id = rel.id),
               segments: (SELECT segment.file_id
                          FROM release_files AS heard
                          JOIN audio_format_segments AS segment ON segment.file_id = heard.id
                          WHERE heard.release_id = rel.id),
               carved: (SELECT cut.sheet_file_id
                        FROM release_files AS carving
                        JOIN carved_tracks AS cut ON cut.sheet_file_id = carving.id
                        WHERE carving.release_id = rel.id)) AS file_lists,
           described.*,
           storage.*,
           cover.*,
           picture.source_file AS cover_source_file,
           picture.embedded_picture AS cover_embedded_picture,
           (SELECT numbered.number FROM release_number_in_album AS numbered
            WHERE numbered.release_id = rel.id) AS release_number
    FROM releases AS rel
    JOIN @crate::records::read::ReleaseColumns AS held ON held.columns_release_id = rel.id
    JOIN @crate::records::fragments::ReleaseRecords AS described
      ON described.records_release_id = rel.id
    JOIN @crate::release_storage::ReleaseStorage AS storage ON storage.release_id = rel.id
    LEFT JOIN covers AS picture ON picture.id = rel.id
    LEFT JOIN @crate::records::files::CoverVersion AS cover ON cover.id = picture.id
"#
);

/// A release's total length from its column.
pub fn total_duration_ms_of(total: i64) -> Result<u64, DbError> {
    u64::try_from(total).map_err(|_error| DbError::unreadable("a release's total length", total))
}

/// A release's cover from the version of its browse copy and the columns that
/// say what it is made from; `None` when it has no cover.
fn release_cover_of(
    version: Option<String>,
    source_file: Option<String>,
    embedded_picture: Option<String>,
) -> Option<DbReleaseCover> {
    version.map(|version| DbReleaseCover {
        version,
        source: CoverSource::of_columns(source_file, embedded_picture),
    })
}

impl ReleaseDetail {
    /// The release's detail, one entry per track. A value no column of the
    /// library may hold fails.
    pub fn decoded(self) -> Result<DbReleaseDetail, DbError> {
        let release = self.held.release()?;
        let total_duration_ms = total_duration_ms_of(self.total_duration.total_duration_ms)?;
        let release_number =
            crate::records::browse_fragments::release_number(&release.id, self.release_number)?;
        let cover = release_cover_of(
            self.cover.and_then(|cover| cover.version),
            self.cover_source_file,
            self.cover_embedded_picture,
        );
        let upload = self.storage.upload()?;
        let (pinned, remote) = (self.storage.pinned(), self.storage.stored()?);
        Ok(DbReleaseDetail {
            total_duration_ms,
            files: release_files_of_json(&self.file_lists.release_files)?,
            records: super::read::records_of_json(self.described.records_json())?,
            pinned,
            remote,
            upload,
            cover,
            release_number,
            release,
        })
    }
}

// The record that a release's cover from Discogs points at: the release's
// Discogs record when its cover came from Discogs, else none, as a JSON object
// for [`crate::records::read::record_of_json`].
coven::fragment!(
    DiscogsCoverRecord complete { discogs_cover_record: Option<String> },
    r#"
    SELECT described.discogs_pages_release_id AS discogs_cover_release_id,
        CASE WHEN picture.original_catalog = 'discogs' THEN described.discogs_record END
            AS discogs_cover_record
    FROM @crate::records::release_detail::DiscogsReleasePages AS described
    LEFT JOIN covers AS picture ON picture.id = described.discogs_pages_release_id
"#
);

// What names each release's pages on Discogs, a row for each release: its
// Discogs record as a JSON object for [`crate::records::read::record_of_json`],
// NULL when it has none, and the page its values came from.
coven::fragment!(
    DiscogsReleasePages complete {
        discogs_record: Option<String>,
        discogs_values_page: Option<String>,
    },
    r#"
    SELECT release.id AS discogs_pages_release_id,
        (SELECT json_object(
                    'catalog', record.catalog, 'key', record.key, 'kind', record.kind,
                    'album_key', record.album_key)
         FROM release_records AS record
         WHERE record.release_id = release.id AND record.catalog = 'discogs') AS discogs_record,
        release.discogs_page AS discogs_values_page
    FROM releases AS release
"#
);

/// The page on Discogs that has a release's Discogs pictures, from the columns
/// of [`DiscogsReleasePages`]: the page of its Discogs record, else the page its
/// values came from, else none.
pub fn discogs_pictures_page(
    record: Option<&str>,
    values_page: Option<&str>,
) -> Result<Option<url::Url>, DbError> {
    match record {
        Some(record) => super::read::record_of_json(record).map(|record| Some(record.page())),
        None => bae_store::url_column::decode("releases.discogs_page", values_page),
    }
}

// What a release's Details state of the release itself, a row for each
// release: its pressing facts, how long its tracks play, the audio of its
// files, its records, its cover, and what decides its Discogs data notice.
coven::fragment!(
    ReleasePressing complete {
        year: Option<i32>,
        labels: String,
        media: String,
        discogs_details: String,
        audio_summary: Option<String>,
        records: String,
        cover_version: Option<String>,
        discogs_page: Option<String>,
        discogs_cover_record: Option<String>,
    },
    r#"
    SELECT rel.id AS pressing_release_id, held.album_id, held.year, held.country,
           held.region, held.status, held.packaging, held.labels, held.media,
           held.discogs_details, held.discogs_page,
           @crate::records::track_group_fragments::TotalDuration(parent: rel)
               AS total_duration,
           (SELECT summed.files_audio
            FROM @crate::records::file_fragments::FilesAudioSummary(
                files: (SELECT file.id, file.original_filename, file.source_audio_layout,
                               file.source_audio_content_type, file.source_audio_duration_ms,
                               file.source_audio_sample_rate_hz,
                               file.source_audio_bits_per_sample,
                               file.source_audio_bitrate_kbps, file.source_audio_channels
                        FROM release_files AS file
                        WHERE file.release_id = rel.id)) AS summed) AS audio_summary,
           described.records, cover.version AS cover_version,
           sourced.discogs_cover_record
    FROM releases AS rel
    JOIN @crate::records::read::ReleaseColumns AS held ON held.columns_release_id = rel.id
    JOIN @crate::records::fragments::ReleaseRecords AS described
      ON described.records_release_id = rel.id
    JOIN @crate::records::release_detail::DiscogsCoverRecord AS sourced
      ON sourced.discogs_cover_release_id = rel.id
    LEFT JOIN @crate::records::files::CoverVersion AS cover ON cover.id = rel.id
"#
);

/// The page on Discogs that a release's data notice opens, or `None` when the
/// release shows no notice: the page the release's values came from, else the
/// page of the record [`DiscogsCoverRecord`] reads. A Discogs record alone
/// shows none.
fn discogs_notice_page(
    values_page: Option<url::Url>,
    cover_record: Option<&str>,
) -> Result<Option<url::Url>, DbError> {
    if values_page.is_some() {
        return Ok(values_page);
    }
    discogs_cover_page(cover_record)
}

/// The page of the record [`DiscogsCoverRecord`] reads.
pub(super) fn discogs_cover_page(cover_record: Option<&str>) -> Result<Option<url::Url>, DbError> {
    cover_record
        .map(|record| super::read::record_of_json(record).map(|record| record.page()))
        .transpose()
}

/// The release facts needed to word a Details header.
pub struct DbReleasePressing {
    pub year: Option<i32>,
    pub labels: Vec<bae_types::pressing::ReleaseLabel>,
    pub facts: bae_types::pressing::PressingFacts,
    pub duration_ms: u64,
    pub audio: Option<crate::source_audio::SourceAudioSummary>,
    pub catalogs: Vec<bae_catalogs::records::ReleaseRecord>,
    /// The page the release's Discogs data notice opens, when it shows one.
    pub discogs_notice_page: Option<url::Url>,
}

impl ReleasePressing {
    /// Decode the stored release facts.
    pub fn decoded(self) -> Result<DbReleasePressing, DbError> {
        let facts = super::pressing_columns::facts_of_columns(
            self.country,
            self.region,
            self.status.as_deref(),
            self.packaging.as_deref(),
            &self.discogs_details,
            &self.media,
        )?;
        let audio = self
            .audio_summary
            .as_deref()
            .map(crate::source_audio::SourceAudioSummary::of_stored_json)
            .transpose()
            .map_err(|reason| DbError::unreadable("a release's audio", reason))?;
        let discogs_notice_page = discogs_notice_page(
            bae_store::url_column::decode("releases.discogs_page", self.discogs_page.as_deref())?,
            self.discogs_cover_record.as_deref(),
        )?;
        Ok(DbReleasePressing {
            year: self.year,
            labels: super::pressing_columns::labels_of_json(&self.labels)?,
            facts,
            duration_ms: total_duration_ms_of(self.total_duration.total_duration_ms)?,
            audio,
            catalogs: super::read::records_of_json(&self.records)?,
            discogs_notice_page,
        })
    }
}

// What the album page shows of the release it shows, a row for each release:
// its row's columns, how long its tracks play, its number in its album, how
// many of its files are images bae can show, its cover, and what decides its
// Discogs data notice. Where its audio is comes from its storage.
coven::fragment!(
    AlbumPageRelease complete {
        release_number: Option<i64>,
        image_count: i64,
        discogs_cover_record: Option<String>,
    },
    r#"
    SELECT rel.id AS page_release_id, held.*,
           @crate::records::track_group_fragments::TotalDuration(parent: rel)
               AS total_duration,
           (SELECT numbered.number FROM release_number_in_album AS numbered
            WHERE numbered.release_id = rel.id) AS release_number,
           (SELECT COUNT(*) FROM release_files AS file
            WHERE file.release_id = rel.id
              AND file.content_type IN (
                  SELECT shown.content_type
                  FROM @crate::records::file_fragments::ShowableImageTypes AS shown))
               AS image_count,
           picture.source_file AS cover_source_file,
           picture.embedded_picture AS cover_embedded_picture,
           sourced.discogs_cover_record,
           cover.*
    FROM releases AS rel
    JOIN @crate::records::read::ReleaseColumns AS held ON held.columns_release_id = rel.id
    JOIN @crate::records::release_detail::DiscogsCoverRecord AS sourced
      ON sourced.discogs_cover_release_id = rel.id
    LEFT JOIN covers AS picture ON picture.id = rel.id
    LEFT JOIN @crate::records::files::CoverVersion AS cover ON cover.id = picture.id
"#
);

/// What the album page shows of the release it shows, as its row reads.
#[derive(Debug, Clone, PartialEq)]
pub struct DbAlbumPageRelease {
    pub release: DbRelease,
    /// The release's tracks added up: how long they play.
    pub total_duration_ms: u64,
    /// The release's place among its album's releases, counted from 1.
    pub release_number: i64,
    /// How many of the release's files are images bae can show.
    pub image_count: u32,
    pub cover: Option<DbReleaseCover>,
    /// The page the release's Discogs data notice opens, when it shows one.
    pub discogs_notice_page: Option<url::Url>,
}

impl AlbumPageRelease {
    /// The release the row shows.
    pub fn decoded(self) -> Result<DbAlbumPageRelease, DbError> {
        let release = self.held.release()?;
        let release_number =
            crate::records::browse_fragments::release_number(&release.id, self.release_number)?;
        let cover = release_cover_of(
            self.cover.and_then(|cover| cover.version),
            self.cover_source_file,
            self.cover_embedded_picture,
        );
        let discogs_notice_page = discogs_notice_page(
            release.discogs_page.clone(),
            self.discogs_cover_record.as_deref(),
        )?;
        Ok(DbAlbumPageRelease {
            discogs_notice_page,
            total_duration_ms: total_duration_ms_of(self.total_duration.total_duration_ms)?,
            release_number,
            image_count: u32::try_from(self.image_count).map_err(|_error| {
                DbError::unreadable("a release's count of images", self.image_count)
            })?,
            cover,
            release,
        })
    }
}

// One release's tracks in playing order, grouped by side or disc, each with
// the rating it shows (see `TrackGroups`): a row for each release.
coven::fragment!(
    ReleaseTrackList complete
    with given(track_id TEXT, shown TEXT) {},
    r#"
    SELECT rel.id AS track_list_release_id,
           @crate::records::track_group_fragments::TrackGroups(
               parent: rel, given: (SELECT * FROM given)) AS groups
    FROM releases AS rel
"#
);

impl ReleaseTrackList {
    /// The release's tracks by side, in playing order.
    pub fn track_groups(&self) -> Result<Vec<DbTrackGroup>, DbError> {
        super::release_tracks::track_groups_of_json(&self.groups.track_groups)
    }
}

// A release as the album's release picker lists it: the name the person gave
// it, its year, its media and its number in its album, which name it where it
// has no name.
coven::fragment!(
    ReleaseChoice complete {
        release_name: Option<String>,
        year: Option<i64>,
        release_number: Option<i64>,
    },
    r#"
    SELECT rel.id AS choice_release_id, rel.release_name, rel.year,
           media.*,
           (SELECT numbered.number FROM release_number_in_album AS numbered
            WHERE numbered.release_id = rel.id) AS release_number
    FROM releases AS rel
    JOIN @crate::records::fragments::MediaOfRelease AS media ON media.media_release_id = rel.id
"#
);

// Whether the album `album` has more than one release, so its page offers a
// choice between them.
coven::fragment!(
    AlbumReleaseCount complete(album: String) { shows_release_choices: bool },
    r#"
    SELECT (SELECT COUNT(*) FROM releases AS held WHERE held.album_id = owner.id) > 1
           AS shows_release_choices
    FROM albums AS owner
    WHERE owner.id = :album
"#
);

// The title of the album a release is in, with its year, its credits and
// whether it is a compilation.
coven::fragment!(
    ReleaseAlbumFacts complete { year: Option<i64>, is_compilation: bool, album_created_at: String },
    r#"
    SELECT album.id AS album_id, album.year, album.is_compilation,
           album.created_at AS album_created_at
    FROM albums AS album
"#
);

// The releases of the album `album` in the album's order, each with its place
// in it, counted from 0. The order is [`AlbumReleaseIds`]'s, the one place
// that writes it, so every read of an album's releases agrees on it.
coven::fragment!(
    AlbumReleaseOrder complete(album: String) { ordered_id: String, ordered_index: i64 },
    r#"
    SELECT CAST(listed.value AS TEXT) AS ordered_id, CAST(listed.key AS INTEGER) AS ordered_index
    FROM albums AS owner,
         json_each(@crate::records::fragments::AlbumReleaseIds(parent: owner)) AS listed
    WHERE owner.id = :album
"#
);

// The place, among the releases of the album `album` in [`AlbumReleaseOrder`], of
// the release its page shows: the release that holds the track `track` while the
// album has it, else the release `chosen` while the album has it, else the
// album's first release. `track` and `chosen` name nothing when empty. No row for
// an album with no releases.
coven::fragment!(
    ShownReleaseOfAlbum complete(album: String, chosen: String, track: String) {
        shown_release_index: i64,
    },
    r#"
    WITH ordered AS (
        SELECT listed.ordered_id, listed.ordered_index
        FROM @crate::records::release_detail::AlbumReleaseOrder(album: :album) AS listed
    )
    SELECT ordered.ordered_index AS shown_release_index
    FROM ordered
    WHERE ordered.ordered_id = COALESCE(
        (SELECT held.ordered_id
         FROM ordered AS held JOIN tracks AS track ON track.release_id = held.ordered_id
         WHERE track.id = :track),
        (SELECT named.ordered_id FROM ordered AS named WHERE named.ordered_id = :chosen),
        (SELECT first.ordered_id FROM ordered AS first WHERE first.ordered_index = 0)
    )
"#
);

impl ReleaseAlbumFacts {
    /// Whether the album is a compilation.
    pub fn is_compilation(&self) -> bool {
        self.is_compilation
    }

    /// When the album was made.
    pub fn created_at(&self) -> Result<time::UtcDateTime, DbError> {
        bae_util::timestamp::parse_rfc3339(&self.album_created_at).map_err(|_unparsed| {
            DbError::unreadable("an album's created_at", &self.album_created_at)
        })
    }

    /// The album's year, if it states one.
    pub fn year(&self) -> Result<Option<i32>, DbError> {
        album_year(self.year)
    }
}

#[cfg(desktop)]
impl super::editor_files::EditorFileRowsRow {
    /// The entry of the release editor's Files list that this row is: a
    /// file, or a CUE sheet none of whose tracks stay, with its place and the
    /// choices among its lines.
    pub fn carried_file(&self) -> Result<DbCarriedFile, DbError> {
        const DOCUMENT: &str = "a release's files";
        match &self.sheet_without_tracks {
            Some(sheet) => {
                serde_json::from_str::<super::sheet_files::SheetWithoutTracksColumns>(sheet)
                    .map_err(|error| DbError::unreadable_json(DOCUMENT, sheet, error))?
                    .decoded()
                    .map(DbCarriedFile::Sheet)
                    .map_err(|reason| DbError::unreadable(DOCUMENT, reason))
            }
            None => file_of_json(&self.file_json).map(DbCarriedFile::File),
        }
    }
}

#[cfg(desktop)]
impl super::editor_files::EditorImageRowsRow {
    /// The release file that this row of the release editor's images is.
    pub fn image_file(&self) -> Result<DbFile, DbError> {
        file_of_json(&self.image.file_json)
    }
}

#[cfg(desktop)]
fn file_of_json(json: &str) -> Result<DbFile, DbError> {
    const DOCUMENT: &str = "a release's files";
    let columns: FileColumns = serde_json::from_str(json)
        .map_err(|error| DbError::unreadable_json(DOCUMENT, json, error))?;
    checked_file_of(columns)
}

/// The release file that `columns` hold, or why they hold none.
fn checked_file_of(columns: FileColumns) -> Result<DbFile, DbError> {
    file_of(columns).map_err(|(field, reason)| {
        DbError::unreadable("a release's files", format!("{field}: {reason}"))
    })
}

/// The release's files as [`ReleaseFiles`](super::file_fragments::ReleaseFiles)
/// wrote them into its document `json`.
fn release_files_of_json(json: &str) -> Result<DbReleaseFiles, DbError> {
    #[derive(serde::Deserialize)]
    struct Stored {
        files: Vec<FileColumns>,
        images: Vec<FileColumns>,
        others: Vec<FileColumns>,
        count: i64,
        total_size: u64,
        #[serde(deserialize_with = "crate::source_audio::SourceAudioSummary::deserialize_stored")]
        source_audio: Option<crate::source_audio::SourceAudioSummary>,
    }
    const DOCUMENT: &str = "a release's files";
    let stored: Stored = serde_json::from_str(json)
        .map_err(|error| DbError::unreadable_json(DOCUMENT, json, error))?;
    let files = |columns: Vec<FileColumns>| {
        columns.into_iter().map(checked_file_of).collect::<Result<Vec<_>, DbError>>()
    };
    Ok(DbReleaseFiles {
        files: files(stored.files)?,
        images: files(stored.images)?,
        others: files(stored.others)?,
        count: stored.count,
        total_size: stored.total_size,
        source_audio: stored.source_audio,
    })
}

/// The other device a release's audio is on, from the `elsewhere` text of its
/// storage row ([`crate::release_storage::ReleaseStorage`]); `None` when no
/// other device alone holds an audio file of the release. A device that coven
/// doesn't register, or that is this device, fails the read: the release's
/// storage row names only a device that coven's record of a file names, and
/// never this one, so either is a bug.
pub(crate) fn elsewhere_of_json(json: &str) -> Result<Option<OtherDevice>, DbError> {
    type Registration = (String, String, i64, i64);
    const COLUMN: &str = "a release's other device";
    let Some((device, registration)) =
        serde_json::from_str::<Option<(String, Option<Registration>)>>(json)
            .map_err(|error| DbError::unreadable_json(COLUMN, json, error))?
    else {
        return Ok(None);
    };
    let fail = |cause: String| DbError::unreadable(COLUMN, cause);
    let Some((name, state, member_removed, is_self)) = registration else {
        return Err(fail(format!(
            "the release's storage row names the device {device}, which coven doesn't register"
        )));
    };
    if is_self != 0 {
        return Err(fail(format!(
            "the release's storage row names this device, {device}, as the other device \
             that alone holds one of its audio files"
        )));
    }
    let state = state.parse().map_err(|error| fail(format!("{error}")))?;
    Ok(Some(OtherDevice::registered(name, state, member_removed != 0)))
}

// Each device coven registers, with its name and state.
#[cfg(test)]
coven::read!(
    RegisteredDevices { device: coven::DeviceId, state: coven::DeviceState },
    "SELECT registered.device, registered.name, registered.state FROM coven_devices AS registered"
);

/// Every device coven registers, with its name and state.
#[cfg(test)]
pub(crate) fn registered_devices(
) -> bae_store::test_devices::ComparedRead<RegisteredDevicesParams, impl std::fmt::Debug> {
    bae_store::test_devices::ComparedRead::new(RegisteredDevicesParams {}, |row| {
        (row.device, row.name, row.state)
    })
}

// The device coven registers as this one when `:is_self`, else the other,
// with its name.
#[cfg(test)]
coven::read!(
    DeviceWhereSelf(is_self: bool) { device: coven::DeviceId },
    r#"
    SELECT registered.device, registered.name FROM coven_devices AS registered
    WHERE registered.is_self = :is_self
"#
);

#[cfg(test)]
#[path = "release_detail_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "release_read_tests.rs"]
mod release_read_tests;
