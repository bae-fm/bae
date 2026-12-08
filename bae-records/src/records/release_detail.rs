//! A release as its detail reads it: its credits by role, its files with the lists among them, its
//! records, the other device its audio is on, and whether it is pinned,
//! stored, or queued to upload. [`ReleaseDetail`] is the one statement of it,
//! which every read of a release's detail spreads, and [`ReleaseTrackList`],
//! its tracks by side with their credits and works.

use super::read::*;
use super::*;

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
fn total_duration_ms_of(total: i64) -> Result<u64, DbError> {
    u64::try_from(total).map_err(|_error| DbError::unreadable("a release's total length", total))
}

/// `release`'s number in its album from its column.
fn release_number_of(number: Option<i64>, release: &DbRelease) -> Result<i64, DbError> {
    number.ok_or_else(|| DbError::unreadable("a release's number in its album", &release.id))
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
        let release_number = release_number_of(self.release_number, &release)?;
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

// What a release's Details state of the release itself, a row for each
// release: its row's columns, how long its tracks play, the audio of its
// files, its records and its cover.
coven::fragment!(
    ReleasePressing complete { audio_summary: Option<String> },
    r#"
    SELECT rel.id AS pressing_release_id, held.*,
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
           described.*,
           cover.*
    FROM releases AS rel
    JOIN @crate::records::read::ReleaseColumns AS held ON held.columns_release_id = rel.id
    JOIN @crate::records::fragments::ReleaseRecords AS described
      ON described.records_release_id = rel.id
    LEFT JOIN @crate::records::files::CoverVersion AS cover ON cover.id = rel.id
"#
);

/// What a release's Details state of the release itself.
#[derive(Debug, Clone, PartialEq)]
pub struct DbReleasePressing {
    pub release: DbRelease,
    /// The release's tracks added up: how long they play.
    pub total_duration_ms: u64,
    /// The audio of the release's files; `None` when nothing read them.
    pub source_audio: Option<crate::source_audio::SourceAudioSummary>,
    /// Every catalog's description of the release, in the order surfaces
    /// list catalogs.
    pub records: Vec<bae_catalogs::records::ReleaseRecord>,
    /// The version of the release's cover; `None` when it has none.
    pub cover_version: Option<String>,
}

impl ReleasePressing {
    /// The release the row states.
    pub fn decoded(self) -> Result<DbReleasePressing, DbError> {
        let source_audio = self
            .audio_summary
            .as_deref()
            .map(crate::source_audio::SourceAudioSummary::of_stored_json)
            .transpose()
            .map_err(|reason| DbError::unreadable("a release's audio", reason))?;
        Ok(DbReleasePressing {
            release: self.held.release()?,
            total_duration_ms: total_duration_ms_of(self.total_duration.total_duration_ms)?,
            source_audio,
            records: super::read::records_of_json(self.described.records_json())?,
            cover_version: self.cover.and_then(|cover| cover.version),
        })
    }
}

// What the album page shows of the release it shows, a row for each release:
// its row's columns, how long its tracks play, its number in its album, how
// many of its files are images bae can show, and its cover. Where its audio
// is comes from its storage.
coven::fragment!(
    AlbumPageRelease complete { release_number: Option<i64>, image_count: i64 },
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
           cover.*
    FROM releases AS rel
    JOIN @crate::records::read::ReleaseColumns AS held ON held.columns_release_id = rel.id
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
}

impl AlbumPageRelease {
    /// The release the row shows.
    pub fn decoded(self) -> Result<DbAlbumPageRelease, DbError> {
        let release = self.held.release()?;
        let release_number = release_number_of(self.release_number, &release)?;
        let cover = release_cover_of(
            self.cover.and_then(|cover| cover.version),
            self.cover_source_file,
            self.cover_embedded_picture,
        );
        Ok(DbAlbumPageRelease {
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

/// A release as the release picker lists it, as its row reads.
#[derive(Debug, Clone, PartialEq)]
pub struct DbReleaseChoice {
    pub id: String,
    pub release_name: Option<String>,
    pub year: Option<i32>,
    pub media: Vec<bae_types::pressing::MediaCount>,
    /// The release's place among its album's releases, counted from 1 by
    /// album order, then id.
    pub release_number: i64,
}

impl ReleaseChoice {
    /// The release the row lists.
    pub fn decoded(self) -> Result<DbReleaseChoice, DbError> {
        let year = self
            .year
            .map(|year| {
                i32::try_from(year).map_err(|_error| DbError::unreadable("a release's year", year))
            })
            .transpose()?;
        let release_number = self.release_number.ok_or_else(|| {
            DbError::unreadable("a release's number in its album", &self.choice_release_id)
        })?;
        Ok(DbReleaseChoice {
            media: self.media.counts()?,
            id: self.choice_release_id,
            release_name: self.release_name,
            year,
            release_number,
        })
    }
}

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

impl AlbumReleaseCount {
    /// Whether the album has more than one release.
    pub fn shows_release_choices(&self) -> bool {
        self.shows_release_choices
    }
}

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

impl ShownReleaseOfAlbum {
    /// The shown release's place among the album's releases in album order.
    pub fn index(&self) -> i64 {
        self.shown_release_index
    }
}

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
        match &self.entry.sheet_without_tracks {
            Some(sheet) => {
                serde_json::from_str::<super::sheet_files::SheetWithoutTracksColumns>(sheet)
                    .map_err(|error| DbError::unreadable_json(DOCUMENT, sheet, error))?
                    .decoded()
                    .map(DbCarriedFile::Sheet)
                    .map_err(|reason| DbError::unreadable(DOCUMENT, reason))
            }
            None => file_of_json(&self.entry.file_json).map(DbCarriedFile::File),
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
    Ok(Some(other_device(name, state, member_removed != 0)))
}

/// Why bae could not name the device that a failed read of a release file
/// said holds the file.
#[derive(Debug, thiserror::Error)]
pub enum OtherDeviceError {
    /// The read named this device as the only one that holds the file. coven
    /// keeps the bytes of this device's files here while their record exists
    /// (coven 17.3), so a read that names this device is a bug in coven.
    #[error("the read named this device, {0:?}, as the only one that holds the file")]
    ThisDevice(coven::DeviceId),
    #[error(transparent)]
    Database(#[from] DbError),
}

// The device `device` as coven registers it: its name, its state, whether a
// member removed its person from the library, and whether it is this device.
coven::read!(
    OtherDeviceRegistration(device: coven::DeviceId) {
        state: coven::DeviceState,
        removed: bool,
        is_self: bool,
    },
    r#"
    SELECT registered.name, registered.state, member.removed, registered.is_self
    FROM coven_devices AS registered
    JOIN coven_members AS member ON member.member = registered.member
    WHERE registered.device = :device
"#
);

impl Records {
    /// The device `device` that a read of a release file named as the only
    /// one that holds the file (`coven::FileReadError::DeviceOnly`), with its
    /// name and state from coven's registration of it in `coven_devices`.
    pub async fn other_device(
        &self,
        device: coven::DeviceId,
    ) -> Result<OtherDevice, OtherDeviceError> {
        let OtherDeviceRegistrationRow { name, state, removed: member_removed, is_self } =
            self.store.read_row(OtherDeviceRegistrationParams { device }).await?;
        if is_self {
            return Err(OtherDeviceError::ThisDevice(device));
        }
        Ok(other_device(name, state, member_removed))
    }
}

/// Another device named `name`, as coven's registration `state` of it reads:
/// removed when its registration says so or its person was removed from the
/// library (`member_removed`), replaced when it was reset.
fn other_device(name: String, state: coven::DeviceState, member_removed: bool) -> OtherDevice {
    match OtherDevice::of(name, state) {
        OtherDevice::Active { name } if member_removed => {
            OtherDevice::Former { name, state: bae_store::FormerDeviceState::Removed }
        }
        device => device,
    }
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
