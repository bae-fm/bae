//! A candidate's file-tag snapshot: the tags read from its audio files and the
//! pictures embedded in them, stored while the candidate holds those files, and
//! read back: a candidate's whole reading, every reading under a root by the
//! file version it was read from, and the embedded picture a candidate selects
//! by its hash.

use super::fragments::TagSnapshot;
use super::*;
use crate::release_groupings::fragments::EnteredCandidate;
use crate::release_groupings::CandidateEntry;
use bae_catalogs::remote_image::CoverImageType;
use bae_catalogs::StoreMarker;
use bae_import_base::file_tag_snapshot::{
    DeliveryTags, EmbeddedPictureFact, FileObservation, FilePictureFact, FileTagFact,
    FileTagSnapshot, FileTags, TagReading,
};
use bae_import_base::folder_scanner::FileVersion;
use bae_store::statement_optional;
use bae_util::content_type::ContentType;

coven::read!(
    TagSnapshotAt(key: bae_import_base::CandidateKey),
    r#"
    SELECT tags.*
    FROM @crate::folder_scans::fragments::TagSnapshot(
        wanted: (SELECT 0 AS at, :key AS candidate_key, NULL AS found)) AS tags
"#
);

// `EntryTagSnapshotAt` with the bytes of no picture.
coven::read!(
    EntryFileTagsAt(key: bae_import_base::CandidateKey),
    r#"
    SELECT entry.*, tags.*
    FROM @crate::release_groupings::fragments::EnteredCandidate(key: :key) AS entry
    LEFT JOIN @crate::folder_scans::fragments::TagSnapshot(
        wanted: (SELECT 0 AS at, :key AS candidate_key, '[]' AS found)) AS tags ON 1
"#
);

coven::read!(
    EntryTagSnapshotAt(key: bae_import_base::CandidateKey),
    r#"
    SELECT entry.*, tags.*
    FROM @crate::release_groupings::fragments::EnteredCandidate(key: :key) AS entry
    LEFT JOIN @crate::folder_scans::fragments::TagSnapshot(
        wanted: (SELECT 0 AS at, :key AS candidate_key, NULL AS found)) AS tags ON 1
"#
);

coven::write!(
    InsertTagSnapshot(
        watched_folder_path: &'p [u8],
        candidate_path: &'p bae_import_base::CandidateKey,
    ),
    r#"
    INSERT INTO scan_candidate_tag_snapshot (watched_folder_path, candidate_path)
    VALUES (:watched_folder_path, :candidate_path)
"#
);

coven::write!(
    InsertEmbeddedPicture(
        watched_folder_path: &'p [u8],
        candidate_path: &'p bae_import_base::CandidateKey,
        hash: &'p str,
        position: i64,
        content_type: &'p str,
        data: &'p [u8],
    ),
    r#"
    INSERT INTO scan_candidate_embedded_picture
        (watched_folder_path, candidate_path, hash, position, content_type, data)
    VALUES (:watched_folder_path, :candidate_path, :hash, :position, :content_type, :data)
"#
);

coven::write!(
    InsertFilePicture(
        watched_folder_path: &'p [u8],
        candidate_path: &'p bae_import_base::CandidateKey,
        relative_path: &'p str,
        place: i64,
        hash: &'p str,
        picture_type: &'p str,
    ),
    r#"
    INSERT INTO scan_candidate_file_picture
        (watched_folder_path, candidate_path, relative_path, place, hash, picture_type)
    VALUES (:watched_folder_path, :candidate_path, :relative_path, :place, :hash, :picture_type)
"#
);

coven::write!(
    InsertFileTag(
        watched_folder_path: &'p [u8],
        candidate_path: &'p bae_import_base::CandidateKey,
        relative_path: &'p str,
        file_size: i64,
        modified_at_ns: i64,
        unparseable_reason: Option<&'p str>,
        title: Option<&'p str>,
        track_artists: Option<&'p str>,
        album_title: Option<&'p str>,
        album_artists: Option<&'p str>,
        compilation: Option<bool>,
        years: Option<&'p str>,
        track_number: Option<i64>,
        disc_number: Option<i64>,
        isrcs: Option<&'p str>,
        labels: Option<&'p str>,
        copyrights: Option<&'p str>,
        store_marker: Option<&'static str>,
    ),
    r#"
    INSERT INTO scan_candidate_file_tag
        (watched_folder_path, candidate_path, relative_path, file_size, modified_at_ns,
         unparseable_reason, title, track_artists, album_title, album_artists, compilation,
         years, track_number, disc_number, isrcs, labels, copyrights, store_marker)
    VALUES (:watched_folder_path, :candidate_path, :relative_path, :file_size, :modified_at_ns,
        :unparseable_reason, :title, :track_artists, :album_title, :album_artists,
        :compilation, :years, :track_number, :disc_number, :isrcs, :labels, :copyrights,
        :store_marker)
"#
);

// The audio files the candidate at `candidate_path` holds, in play order.
coven::read!(
    CandidateAudioFiles(watched_folder_path: Vec<u8>, candidate_path: CandidateKey),
    r#"
    SELECT file.relative_path, file.size
    FROM scan_candidate_file AS file
    WHERE file.watched_folder_path = :watched_folder_path
      AND file.candidate_path = :candidate_path AND file.role = 'audio'
    ORDER BY file.position
"#
);

/// Replace a candidate's file-tag snapshot, inside the caller's transaction,
/// if the candidate still holds the audio files the snapshot was read from, by
/// their paths and sizes in play order. `false` means that it holds others and
/// nothing was written.
pub(crate) fn replace_candidate_file_tag_snapshot_on(
    sql: &WriteContext<'_>,
    watched_folder_path: &Path,
    candidate_path: &CandidateKey,
    snapshot: &bae_import_base::file_tag_snapshot::FileTagSnapshot,
) -> Result<bool, DbError> {
    let audio_files: Vec<(String, i64)> = bae_store::statement_rows(
        sql,
        &CandidateAudioFilesParams {
            watched_folder_path: coven::path_bytes(watched_folder_path),
            candidate_path: candidate_path.clone(),
        },
    )?
    .into_iter()
    .map(|file| (file.relative_path, file.size))
    .collect();
    let holds_the_files = audio_files.len() == snapshot.files.len()
        && audio_files.iter().zip(&snapshot.files).all(|((relative_path, size), fact)| {
            relative_path == &fact.observation.relative_path
                && u64::try_from(*size).ok() == Some(fact.observation.size)
        });
    if !holds_the_files {
        return Ok(false);
    }
    assert!(
        snapshot.files.iter().all(|fact| {
            fact.pictures
                .iter()
                .all(|file| snapshot.pictures.iter().any(|picture| picture.hash == file.hash))
        }),
        "file-tag snapshot for {candidate_path} names a picture it does not hold"
    );

    replace_candidate_file_tag_snapshot(sql, watched_folder_path, candidate_path, snapshot)?;
    Ok(true)
}

/// Replace one candidate's stored file-tag reading, inside the caller's
/// transaction.
pub(crate) fn replace_candidate_file_tag_snapshot(
    sql: &WriteContext<'_>,
    watched_folder_path: &Path,
    candidate_path: &CandidateKey,
    snapshot: &bae_import_base::file_tag_snapshot::FileTagSnapshot,
) -> Result<(), DbError> {
    let root = coven::path_bytes(watched_folder_path);
    sql.run(&super::write::DeleteEntryTagSnapshotParams {
        watched_folder_path: &root,
        key: candidate_path,
    })?;
    sql.run(&InsertTagSnapshotParams { watched_folder_path: &root, candidate_path })?;
    for (position, picture) in snapshot.pictures.iter().enumerate() {
        sql.run(&InsertEmbeddedPictureParams {
            watched_folder_path: &root,
            candidate_path,
            hash: &picture.hash,
            position: to_i64(position as u64, "an embedded picture's position")?,
            content_type: picture.content_type.as_str(),
            data: &picture.data,
        })?;
    }
    for fact in &snapshot.files {
        let (unparseable_reason, stated) = match &fact.tags {
            TagReading::Stated(tags) => (None, Some(StatedTagColumns::of(tags)?)),
            TagReading::Unparseable(reason) => (Some(reason.as_str()), None),
        };
        let stated = stated.as_ref();
        sql.run(&InsertFileTagParams {
            watched_folder_path: &root,
            candidate_path,
            relative_path: &fact.observation.relative_path,
            file_size: to_i64(fact.observation.size, "a file-tag observation's size")?,
            modified_at_ns: fact.observation.modified_at_ns,
            unparseable_reason,
            title: stated.and_then(|tags| tags.title),
            track_artists: stated.map(|tags| tags.track_artists.as_str()),
            album_title: stated.and_then(|tags| tags.album_title),
            album_artists: stated.map(|tags| tags.album_artists.as_str()),
            compilation: stated.map(|tags| tags.compilation),
            years: stated.map(|tags| tags.years.as_str()),
            track_number: stated.and_then(|tags| tags.track_number),
            disc_number: stated.and_then(|tags| tags.disc_number),
            isrcs: stated.map(|tags| tags.isrcs.as_str()),
            labels: stated.map(|tags| tags.labels.as_str()),
            copyrights: stated.map(|tags| tags.copyrights.as_str()),
            store_marker: stated.and_then(|tags| tags.store_marker),
        })?;
        for (place, picture) in fact.pictures.iter().enumerate() {
            sql.run(&InsertFilePictureParams {
                watched_folder_path: &root,
                candidate_path,
                relative_path: &fact.observation.relative_path,
                place: to_i64(place as u64, "a file picture's place in its tag")?,
                hash: &picture.hash,
                picture_type: picture.picture_type.key(),
            })?;
        }
    }
    Ok(())
}

/// The columns of what one file's tags state, as a row holds them.
pub struct StatedTagColumns<'a> {
    title: Option<&'a str>,
    track_artists: String,
    album_title: Option<&'a str>,
    album_artists: String,
    compilation: bool,
    years: String,
    track_number: Option<i64>,
    disc_number: Option<i64>,
    isrcs: String,
    labels: String,
    copyrights: String,
    store_marker: Option<&'static str>,
}

impl<'a> StatedTagColumns<'a> {
    pub fn of(tags: &'a FileTags) -> Result<Self, DbError> {
        Ok(Self {
            title: tags.title.as_deref(),
            track_artists: tag_values_json(&tags.track_artists)?,
            album_title: tags.album_title.as_deref(),
            album_artists: tag_values_json(&tags.album_artists)?,
            compilation: tags.compilation,
            years: tag_values_json(&tags.years)?,
            track_number: tags.numbers.track.map(i64::from),
            disc_number: tags.numbers.disc.map(i64::from),
            isrcs: tag_values_json(&tags.delivery.isrcs)?,
            labels: tag_values_json(&tags.delivery.labels)?,
            copyrights: tag_values_json(&tags.delivery.copyrights)?,
            store_marker: tags.delivery.store.map(StoreMarker::key),
        })
    }
}

/// A multi-valued tag's values as their JSON array column holds them.
fn tag_values_json<T: serde::Serialize>(values: &[T]) -> Result<String, DbError> {
    serde_json::to_string(values).map_err(|error| DbError::encode("a file tag's values", error))
}

impl ImportTables {
    /// The embedded picture the candidate's snapshot stored under `hash`, when
    /// it stored one.
    pub async fn load_embedded_picture(
        &self,
        candidate_path: &CandidateKey,
        hash: &str,
    ) -> Result<Option<EmbeddedPictureFact>, DbError> {
        let candidate_path = candidate_path.clone();
        let hash = hash.to_string();
        self.store.read(move |sql| stored_embedded_picture(&sql, &candidate_path, &hash)).await
    }

    /// The candidate's entry and the tags its stored reading gives its
    /// tracks, with the bytes of no picture, read as one statement: `None`
    /// where no release is stored at the key.
    pub async fn load_candidate_file_tags(
        &self,
        candidate_path: &CandidateKey,
    ) -> Result<Option<(CandidateEntry, Option<Vec<FileTagFact>>)>, DbError> {
        let request = EntryFileTagsAtParams { key: candidate_path.clone() };
        let candidate_path = candidate_path.clone();
        self.store
            .read(move |sql| {
                let Some(EntryFileTagsAtRow { entry, tags }) = statement_optional(&sql, &request)?
                else {
                    return Ok(None);
                };
                let EnteredCandidate { scan, grouping, standing, imported } = entry;
                let Some(entry) = CandidateEntry::of(scan, grouping, standing, imported)? else {
                    return Ok(None);
                };
                let files = tags
                    .map(|tags| stored_snapshot(&candidate_path, tags))
                    .transpose()?
                    .map(|snapshot| snapshot.files);
                Ok(Some((entry, files)))
            })
            .await
    }

    /// The candidate's entry and any file-tag snapshot stored for it.
    pub async fn load_candidate_file_tag_snapshot(
        &self,
        candidate_path: &CandidateKey,
    ) -> Result<Option<DbCandidateFileTagSnapshot>, DbError> {
        let candidate_path = candidate_path.clone();
        self.store.read(move |sql| load_candidate_file_tag_snapshot(&sql, &candidate_path)).await
    }

    /// [`replace_candidate_file_tag_snapshot_on`] in a transaction of its own.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn replace_candidate_file_tag_snapshot(
        &self,
        watched_folder_path: &Path,
        candidate_path: &CandidateKey,
        snapshot: &bae_import_base::file_tag_snapshot::FileTagSnapshot,
    ) -> Result<bool, DbError> {
        let watched_folder_path = watched_folder_path.to_path_buf();
        let candidate_path = candidate_path.clone();
        let snapshot = snapshot.clone();
        self.store
            .call(move |sql| {
                replace_candidate_file_tag_snapshot_on(
                    sql,
                    &watched_folder_path,
                    &candidate_path,
                    &snapshot,
                )
            })
            .await
    }
}

/// The candidate's entry and any snapshot stored for it, read as one
/// statement. A blocked candidate still
/// displays its stored artwork and metadata: operations enforce
/// actionability before reading or changing source files.
pub(crate) fn load_candidate_file_tag_snapshot(
    sql: &impl bae_store::ReadStatements,
    candidate_path: &CandidateKey,
) -> Result<Option<DbCandidateFileTagSnapshot>, DbError> {
    let request = EntryTagSnapshotAtParams { key: candidate_path.clone() };
    let Some(EntryTagSnapshotAtRow { entry, tags }) = statement_optional(sql, &request)? else {
        return Ok(None);
    };
    let EnteredCandidate { scan, grouping, standing, imported } = entry;
    let Some(entry) = CandidateEntry::of(scan, grouping, standing, imported)? else {
        return Ok(None);
    };
    let snapshot = tags.map(|tags| stored_snapshot(candidate_path, tags)).transpose()?;
    Ok(Some(DbCandidateFileTagSnapshot { entry, snapshot }))
}

/// The file-tag reading stored for one scanned candidate, whatever the scan
/// row around it says. The candidate's own shape is the caller's to check.
pub(crate) fn load_file_tag_snapshot(
    sql: &impl bae_store::ReadStatements,
    candidate_path: &CandidateKey,
) -> Result<Option<FileTagSnapshot>, DbError> {
    let request = TagSnapshotAtParams { key: candidate_path.clone() };
    statement_optional(sql, &request)?
        .map(|row| stored_snapshot(candidate_path, row.tags))
        .transpose()
}

/// Each file's fact in `json`, [`SnapshotFileTags`]' array of the snapshot
/// stored under `candidate_path`, with the path the file was read at.
///
/// [`SnapshotFileTags`]: super::fragments::SnapshotFileTags
fn file_tags_of(
    candidate_path: &CandidateKey,
    json: &str,
) -> Result<Vec<(PathBuf, FileTagFact)>, DbError> {
    let files: Vec<StoredFileTags> = serde_json::from_str(json).map_err(|error| {
        DbError::unreadable_json(
            format!("the file tags stored under {candidate_path}"),
            json,
            error,
        )
    })?;
    files.into_iter().map(|stored| Ok((stored.absolute_path.clone(), stored.fact()?))).collect()
}

/// What the tags of each track in `json`, [`file_tags_of`]'s array, state, or
/// why they do not parse, by the version of the track it was read from.
pub(super) fn track_readings(
    candidate_path: &CandidateKey,
    json: &str,
) -> Result<Vec<(FileVersion, TagReading)>, DbError> {
    Ok(file_tags_of(candidate_path, json)?
        .into_iter()
        .map(|(path, fact)| {
            let version = FileVersion {
                path,
                size: fact.observation.size,
                modified_at_ns: fact.observation.modified_at_ns,
            };
            (version, fact.tags)
        })
        .collect())
}

/// One picture of [`TagSnapshot`]'s `tag_pictures` array.
#[derive(serde::Deserialize)]
struct StoredPictureJson {
    hash: String,
    content_type: String,
    data: String,
}

/// One track as a stored reading holds it, with the pictures its tags embed.
#[derive(Debug, Clone)]
pub(super) struct StoredSong {
    pub(super) fact: FileTagFact,
    pub(super) pictures: Vec<EmbeddedPictureFact>,
}

/// One file of [`TagSnapshot`]'s `found` array.
#[derive(serde::Deserialize)]
struct FoundSongJson {
    relative_path: String,
    size: u64,
    modified_at_ns: i64,
}

/// The tracks of a candidate's reading that `row` was asked for, by the
/// version of the file each was read from, each with the pictures its tags
/// embed. `row` holds the bytes of those pictures and of no other track's, so
/// its other tracks are left to the row that was asked for them.
/// `candidate_path` names the candidate that asked, in an error.
pub(super) fn stored_songs(
    candidate_path: &CandidateKey,
    row: TagSnapshot,
) -> Result<Vec<(FileVersion, StoredSong)>, DbError> {
    let what = || format!("the songs asked of a tag snapshot for {candidate_path}");
    let found = row.snapshot_found.ok_or_else(|| DbError::unreadable(what(), "none"))?;
    let found: Vec<FoundSongJson> = serde_json::from_str(&found)
        .map_err(|error| DbError::unreadable_json(what(), &found, error))?;
    let pictures = stored_pictures_of(candidate_path, &row.tag_pictures)?;
    file_tags_of(candidate_path, &row.file_tags.tag_files)?
        .into_iter()
        .filter(|(_, fact)| {
            found.iter().any(|song| {
                song.relative_path == fact.observation.relative_path
                    && song.size == fact.observation.size
                    && song.modified_at_ns == fact.observation.modified_at_ns
            })
        })
        .map(|(path, fact)| {
            let version = FileVersion {
                path,
                size: fact.observation.size,
                modified_at_ns: fact.observation.modified_at_ns,
            };
            let pictures = fact
                .pictures
                .iter()
                .map(|place| {
                    pictures.iter().find(|picture| picture.hash == place.hash).cloned().ok_or_else(
                        || {
                            DbError::unreadable(
                                format!("a picture of {candidate_path}'s tag snapshot"),
                                &place.hash,
                            )
                        },
                    )
                })
                .collect::<Result<_, _>>()?;
            Ok((version, StoredSong { fact, pictures }))
        })
        .collect()
}

/// The file-tag reading that `row` stores for the candidate at
/// `candidate_path`, with the pictures whose bytes the read took.
pub(super) fn stored_snapshot(
    candidate_path: &CandidateKey,
    row: TagSnapshot,
) -> Result<FileTagSnapshot, DbError> {
    let files = file_tags_of(candidate_path, &row.file_tags.tag_files)?
        .into_iter()
        .map(|(_, fact)| fact)
        .collect();
    let pictures = stored_pictures_of(candidate_path, &row.tag_pictures)?;
    Ok(FileTagSnapshot { files, pictures })
}

/// The pictures in `json`, [`TagSnapshot`]'s `tag_pictures` array.
fn stored_pictures_of(
    candidate_path: &CandidateKey,
    json: &str,
) -> Result<Vec<EmbeddedPictureFact>, DbError> {
    let pictures: Vec<StoredPictureJson> = serde_json::from_str(json).map_err(|error| {
        DbError::unreadable_json(
            format!("the embedded pictures of {candidate_path}'s tag snapshot"),
            json,
            error,
        )
    })?;
    pictures
        .into_iter()
        .map(|picture| {
            Ok(EmbeddedPictureFact {
                data: hex::decode(&picture.data).map_err(|_error| {
                    DbError::unreadable("a stored picture's bytes", &picture.hash)
                })?,
                content_type: ContentType::from_mime(&picture.content_type),
                hash: picture.hash,
            })
        })
        .collect()
}

coven::read!(
    StoredEmbeddedPicture(candidate_path: CandidateKey, hash: String),
    r#"
    SELECT picture.content_type, picture.data
    FROM scan_candidate_embedded_picture AS picture
    WHERE picture.candidate_path = :candidate_path AND picture.hash = :hash
"#
);

/// The picture the candidate's tag snapshot stored under `hash`, or `None`
/// when it stored none.
pub(crate) fn stored_embedded_picture(
    sql: &impl bae_store::ReadStatements,
    candidate_path: &CandidateKey,
    hash: &str,
) -> Result<Option<EmbeddedPictureFact>, DbError> {
    let request = StoredEmbeddedPictureParams {
        candidate_path: candidate_path.clone(),
        hash: hash.to_owned(),
    };
    Ok(bae_store::statement_optional(sql, &request)?.map(|row| EmbeddedPictureFact {
        hash: hash.to_owned(),
        content_type: ContentType::from_mime(&row.content_type),
        data: row.data,
    }))
}

coven::read!(
    StoredPictureHeld(content_hash: String, hash: String) { held: bool },
    r#"
    SELECT EXISTS (
        SELECT 1
        FROM scan_candidate AS candidate
        JOIN scan_candidate_embedded_picture AS picture
          ON picture.watched_folder_path = candidate.watched_folder_path
         AND picture.candidate_path = candidate.path
        WHERE candidate.content_hash = :content_hash AND picture.hash = :hash) AS held
"#
);

/// Whether a scan of the files that hash to `content_hash` stored an embedded
/// picture under `hash`.
pub(super) fn embedded_picture_held(
    sql: &impl bae_store::ReadStatements,
    content_hash: &str,
    hash: &str,
) -> Result<bool, DbError> {
    Ok(bae_store::statement_row(
        sql,
        &StoredPictureHeldParams { content_hash: content_hash.to_owned(), hash: hash.to_owned() },
    )?
    .held)
}

/// One `scan_candidate_file_tag` row, with the path of its file, as
/// [`SnapshotFileTags`] holds it.
///
/// [`SnapshotFileTags`]: super::fragments::SnapshotFileTags
#[derive(serde::Deserialize)]
struct StoredFileTags {
    #[serde(deserialize_with = "path_column::from_hex")]
    absolute_path: PathBuf,
    relative_path: String,
    #[serde(rename = "file_size")]
    size: i64,
    modified_at_ns: i64,
    unparseable_reason: Option<String>,
    title: Option<String>,
    track_artists: Option<String>,
    album_title: Option<String>,
    album_artists: Option<String>,
    #[serde(deserialize_with = "flag_of_integer")]
    compilation: Option<bool>,
    years: Option<String>,
    track_number: Option<i64>,
    disc_number: Option<i64>,
    isrcs: Option<String>,
    labels: Option<String>,
    copyrights: Option<String>,
    store_marker: Option<String>,
    pictures: Vec<StoredFilePicture>,
}

/// One picture of a file's tag, as [`SnapshotFileTags`] holds it.
///
/// [`SnapshotFileTags`]: super::fragments::SnapshotFileTags
#[derive(serde::Deserialize)]
struct StoredFilePicture {
    hash: String,
    picture_type: String,
}

/// A flag a JSON document holds as the integer its column stores.
fn flag_of_integer<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Option<bool>, D::Error> {
    match <Option<i64> as serde::Deserialize>::deserialize(deserializer)? {
        None => Ok(None),
        Some(0) => Ok(Some(false)),
        Some(1) => Ok(Some(true)),
        Some(other) => Err(serde::de::Error::custom(format!("{other} is not a flag"))),
    }
}

impl StoredFileTags {
    fn fact(self) -> Result<FileTagFact, DbError> {
        let pictures = self
            .pictures
            .into_iter()
            .map(|picture| {
                Ok(FilePictureFact {
                    picture_type: CoverImageType::from_key(&picture.picture_type).ok_or_else(
                        || {
                            DbError::unreadable(
                                format!("the picture type stored for {}", self.relative_path),
                                &picture.picture_type,
                            )
                        },
                    )?,
                    hash: picture.hash,
                })
            })
            .collect::<Result<Vec<_>, DbError>>()?;
        let tags = match (
            self.unparseable_reason,
            self.track_artists,
            self.album_artists,
            self.compilation,
            self.years,
            (self.isrcs, self.labels, self.copyrights),
        ) {
            (
                None,
                Some(track_artists),
                Some(album_artists),
                Some(compilation),
                Some(years),
                (Some(isrcs), Some(labels), Some(copyrights)),
            ) => {
                let store = self
                    .store_marker
                    .map(|key| {
                        StoreMarker::from_key(&key).ok_or_else(|| {
                            DbError::unreadable(
                                format!("the store marker stored for {}", self.relative_path),
                                &key,
                            )
                        })
                    })
                    .transpose()?;
                TagReading::Stated(FileTags {
                    title: self.title,
                    track_artists: tag_values(&track_artists, "track artists")?,
                    album_title: self.album_title,
                    album_artists: tag_values(&album_artists, "album artists")?,
                    compilation,
                    years: tag_values(&years, "years")?,
                    numbers: bae_import_base::track_numbers::TrackNumbers {
                        disc: self
                            .disc_number
                            .map(|value| to_u32(value, "a file-tag disc number"))
                            .transpose()?,
                        track: self
                            .track_number
                            .map(|value| to_u32(value, "a file-tag track number"))
                            .transpose()?,
                    },
                    delivery: DeliveryTags {
                        isrcs: tag_values(&isrcs, "ISRCs")?,
                        labels: tag_values(&labels, "labels")?,
                        copyrights: tag_values(&copyrights, "copyright lines")?,
                        store,
                    },
                })
            }
            (Some(reason), None, None, None, None, (None, None, None)) => {
                TagReading::Unparseable(reason)
            }
            columns => {
                return Err(DbError::unreadable(
                    format!("the stored tags of {}", self.relative_path),
                    columns,
                ))
            }
        };
        Ok(FileTagFact {
            observation: FileObservation {
                relative_path: self.relative_path,
                size: to_u64(self.size, "a file-tag observation's size")?,
                modified_at_ns: self.modified_at_ns,
            },
            tags,
            pictures,
        })
    }
}

/// A multi-valued tag's values, read back from their JSON array column.
fn tag_values<T: serde::de::DeserializeOwned>(json: &str, what: &str) -> Result<Vec<T>, DbError> {
    serde_json::from_str(json).map_err(|error| {
        DbError::unreadable_json(format!("a file tag's stored {what}"), json, error)
    })
}

/// One candidate's entry and any file-tag snapshot stored beneath it, which
/// was read from the audio files the entry holds.
#[derive(Debug, Clone, PartialEq)]
pub struct DbCandidateFileTagSnapshot {
    pub entry: CandidateEntry,
    pub snapshot: Option<bae_import_base::file_tag_snapshot::FileTagSnapshot>,
}

#[cfg(test)]
#[path = "tag_snapshot_tests.rs"]
pub mod tests;
