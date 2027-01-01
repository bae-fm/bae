use super::*;
use bae_store::WriteStatements as _;
use bae_util::timestamp::StoredTimestamp as _;

/// A release's metadata as an edit leaves it: album fields, release pressing
/// fields, the track rows named by `track_updates` (existing track ID → edited
/// row), and the album's and tracks' artist links.
///
/// Every link names its artist by the id of one of `credits`; the credits are resolved to library artists inside the write
/// and each link is written to the artist its credit resolved to.
pub struct ReleaseMetadataRows {
    pub album: DbAlbum,
    pub release: DbRelease,
    pub track_updates: Vec<(String, DbTrack)>,
    pub credits: Vec<DbPerson>,
    /// The credits that are library artists a person picked.
    pub picked: Vec<String>,
    pub album_people: Vec<DbAlbumPerson>,
    pub track_people: Vec<DbTrackPerson>,
}

/// Whether a release's write writes its album's fields and credits too: not
/// where the person moved the release into another album they picked, which
/// keeps its own.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AlbumFields {
    Written,
    Kept,
}

/// Whether a release's write writes what its pressing is — area, media,
/// status, packaging and Discogs details — or keeps what the library holds,
/// as an edit of typed values alone does.
#[cfg(desktop)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum PressingFactsWrite {
    Written,
    Kept,
}

#[cfg(desktop)]
coven::write!(
    SetReleaseYear(release_id: &'p str, year: Option<i32>),
    "UPDATE releases SET year = :year WHERE id = :release_id"
);

/// Write `release`'s pressing over its row, its labels naming the library
/// labels `pressing` decides.
#[cfg(desktop)]
pub(super) fn update_release_pressing_on(
    tx: &WriteContext<'_>,
    release: &DbRelease,
    pressing: &super::PressingWrite<'_>,
) -> Result<(), IdentityWriteError> {
    update_release_typed_pressing_on(tx, release, pressing)?;
    let facts = &release.pressing.facts;
    update_release_fact_columns_on(tx, &release.id, facts)?;
    super::write::replace_release_media(tx, &release.id, &facts.media, pressing.media_ids)?;
    super::write::replace_release_discogs_details(
        tx,
        &release.id,
        &facts.discogs_details,
        pressing.discogs_detail_ids,
    )?;
    Ok(())
}

/// Write what is typed of `release`'s pressing: its year, labels and
/// barcodes.
#[cfg(desktop)]
fn update_release_typed_pressing_on(
    tx: &WriteContext<'_>,
    release: &DbRelease,
    pressing: &super::PressingWrite<'_>,
) -> Result<(), IdentityWriteError> {
    tx.run(&SetReleaseYearParams { release_id: &release.id, year: release.pressing.typed.year })?;
    super::label_resolution::write_release_labels_on(
        tx,
        &release.id,
        &release.pressing.typed.labels,
        pressing,
    )?;
    super::write::replace_release_barcodes(
        tx,
        &release.id,
        &release.pressing.typed.barcodes,
        pressing.barcode_ids,
    )?;
    Ok(())
}

coven::write!(
    SetReleaseFactColumns(
        release_id: &'p str,
        country: Option<&'static str>,
        region: Option<&'static str>,
        status: Option<&'static str>,
        packaging: Option<&'static str>,
    ),
    r#"
    UPDATE releases
    SET country = :country, region = :region, status = :status, packaging = :packaging
    WHERE id = :release_id
"#
);

/// Write the facts of `facts` the release `release_id`'s own row keeps: its
/// area, status and packaging.
fn update_release_fact_columns_on(
    tx: &WriteContext<'_>,
    release_id: &str,
    facts: &bae_types::pressing::PressingFacts,
) -> Result<(), DbError> {
    let facts = super::pressing_columns::FactColumns::of(facts);
    tx.run(&SetReleaseFactColumnsParams {
        release_id,
        country: facts.country,
        region: facts.region,
        status: facts.status,
        packaging: facts.packaging,
    })?;
    Ok(())
}

#[cfg(desktop)]
coven::write!(
    SetAlbumFields(id: &'p str, title: &'p str, year: Option<i32>, is_compilation: bool),
    r#"
    UPDATE albums SET title = :title, year = :year, is_compilation = :is_compilation
    WHERE id = :id
"#
);

/// Write `album`'s title, year and compilation flag over its row.
#[cfg(desktop)]
pub(super) fn update_album_fields_on(
    tx: &WriteContext<'_>,
    album: &DbAlbum,
) -> Result<(), DbError> {
    tx.run(&SetAlbumFieldsParams {
        id: &album.id,
        title: &album.title,
        year: album.year,
        is_compilation: album.is_compilation,
    })?;
    Ok(())
}

#[cfg(desktop)]
coven::write!(
    SetTrackTitle(id: &'p str, title: &'p str),
    "UPDATE tracks SET title = :title WHERE id = :id"
);

/// Write `metadata`: the release's pressing fields, each named track's title
/// and those tracks' artist links, and — unless `album_fields` keeps the
/// album's own — the album's title, year, compilation flag and artist links.
/// The links are made exactly the edit's, a picked artist the library no
/// longer holds as `gone` says. The people the edit credits whose data is to
/// download are queued.
///
/// Deliberately untouched: the stored catalog release (what the source said,
/// independent of a user edit) and the release's records and where the draft
/// was read (a record is orthogonal to editable metadata).
#[cfg(desktop)]
pub(super) fn write_release_metadata_on(
    tx: &WriteContext<'_>,
    metadata: &ReleaseMetadataRows,
    album_fields: AlbumFields,
    pressing_facts: PressingFactsWrite,
    now_dt: time::UtcDateTime,
    pressing: &super::PressingWrite<'_>,
    gone: GonePicked,
) -> Result<(), IdentityWriteError> {
    let now = now_dt.to_rfc3339();
    let now = now.as_str();
    let ReleaseMetadataRows {
        album,
        release,
        track_updates,
        credits,
        picked,
        album_people,
        track_people,
    } = metadata;

    // Decide every credit against the library as it stands now, then insert
    // new artist rows and fill empty source-ID fields on linked artists before
    // the album/track links below point at them.
    let resolved = PersonCredits { credits, picked }.resolve_on(tx, gone)?;
    resolved.write_on(tx)?;
    resolved.queue_downloads_on(tx, now_dt)?;
    let (album_people, track_people) =
        resolved.relinked_credit_links(credits, album_people, track_people);

    if album_fields == AlbumFields::Written {
        update_album_fields_on(tx, album)?;
        replace_album_people(tx, &album.id, &album_people, now)?;
    }

    match pressing_facts {
        PressingFactsWrite::Written => update_release_pressing_on(tx, release, pressing)?,
        PressingFactsWrite::Kept => update_release_typed_pressing_on(tx, release, pressing)?,
    }

    for (existing_id, new_track) in track_updates {
        tx.run(&SetTrackTitleParams { id: existing_id, title: &new_track.title })?;
    }

    let track_ids: Vec<&str> = track_updates.iter().map(|(id, _)| id.as_str()).collect();
    replace_track_people(tx, &track_ids, &track_people, now)?;

    Ok(())
}

coven::write!(DeleteRelease(release_id: &'p str), "DELETE FROM releases WHERE id = :release_id");

impl Records {
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_release(&self, release: &DbRelease) -> Result<(), IdentityWriteError> {
        let release = release.clone();
        let pressing = PressingParts::new(&*self.ids, self.store.now_utc(), &release.pressing);
        self.store
            .write(move |sql| insert_release_row(&sql, &release, &pressing_write(&pressing)))
            .await
    }

    /// [`Self::insert_release`], answering how many rows the write changed,
    /// the triggers' writes included.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn rows_changed_inserting_release_for_test(
        &self,
        release: &DbRelease,
    ) -> Result<i64, IdentityWriteError> {
        let release = release.clone();
        let pressing = PressingParts::new(&*self.ids, self.store.now_utc(), &release.pressing);
        self.store
            .write(move |sql| {
                let changes = |sql: &WriteContext<'_>| {
                    Ok::<_, DbError>(bae_store::statement_row(sql, &TotalChangesParams {})?.changes)
                };
                let before = changes(&sql)?;
                insert_release_row(&sql, &release, &pressing_write(&pressing))?;
                Ok(changes(&sql)? - before)
            })
            .await
    }

    /// Test-only: insert an album with its credits, a release, its mediums,
    /// tracks and track-artist links in one transaction. The `people` rows
    /// the credits name must already exist — insert them first.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_album_with_release_and_tracks(
        &self,
        album: &DbAlbum,
        album_people: &[DbAlbumPerson],
        release: &DbRelease,
        mediums: &[DbReleaseMedium],
        tracks: &[DbTrack],
        track_people: &[DbTrackPerson],
    ) -> Result<(), IdentityWriteError> {
        let (album, album_people, release, mediums, tracks, track_people) = (
            album.clone(),
            album_people.to_vec(),
            release.clone(),
            mediums.to_vec(),
            tracks.to_vec(),
            track_people.to_vec(),
        );
        let pressing = PressingParts::new(&*self.ids, self.store.now_utc(), &release.pressing);
        self.store
            .write(move |sql| {
                let tx = &sql;

                insert_album_row(tx, &album)?;
                for credit in &album_people {
                    insert_album_person_row(tx, credit)?;
                }
                insert_release_row(tx, &release, &pressing_write(&pressing))?;
                for medium in &mediums {
                    insert_release_medium_row(tx, medium)?;
                }
                for track in &tracks {
                    insert_track_row(tx, track)?;
                }
                for ta in &track_people {
                    insert_track_person_row(tx, ta)?;
                }
                Ok::<(), IdentityWriteError>(())
            })
            .await?;
        Ok(())
    }

    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_release_with_tracks(
        &self,
        release: &DbRelease,
        mediums: &[DbReleaseMedium],
        tracks: &[DbTrack],
        track_people: &[DbTrackPerson],
    ) -> Result<(), IdentityWriteError> {
        let (release, mediums, tracks, track_people) =
            (release.clone(), mediums.to_vec(), tracks.to_vec(), track_people.to_vec());
        let pressing = PressingParts::new(&*self.ids, self.store.now_utc(), &release.pressing);
        self.store
            .write(move |sql| {
                let tx = &sql;

                insert_release_row(tx, &release, &pressing_write(&pressing))?;
                for medium in &mediums {
                    insert_release_medium_row(tx, medium)?;
                }
                for track in &tracks {
                    insert_track_row(tx, track)?;
                }
                for ta in &track_people {
                    insert_track_person_row(tx, ta)?;
                }
                Ok::<(), IdentityWriteError>(())
            })
            .await?;
        Ok(())
    }

    /// Make `change` to what the release `release_id`'s pressing is, reading
    /// and writing it in one transaction, so the change lands on the facts
    /// the library holds then. Only what the change makes different is
    /// written. `false` when the library holds no such release.
    pub async fn change_release_pressing_facts(
        &self,
        release_id: &str,
        change: impl FnOnce(&mut bae_types::pressing::PressingFacts) + Send + 'static,
    ) -> Result<bool, DbError> {
        let release_id = release_id.to_string();
        let ids = self.ids.clone();
        self.store
            .write(move |sql| {
                let Some(release) = find_release_by_id_on(&sql, &release_id)? else {
                    return Ok::<_, DbError>(false);
                };
                let held = release.pressing.facts;
                let mut facts = held.clone();
                change(&mut facts);
                if (facts.area, facts.status, facts.packaging)
                    != (held.area, held.status, held.packaging)
                {
                    update_release_fact_columns_on(&sql, &release_id, &facts)?;
                }
                let fresh =
                    |count: usize| (0..count).map(|_| ids.new_id().to_string()).collect::<Vec<_>>();
                if facts.media != held.media {
                    super::write::replace_release_media(
                        &sql,
                        &release_id,
                        &facts.media,
                        &fresh(facts.media.len()),
                    )?;
                }
                if facts.discogs_details != held.discogs_details {
                    super::write::replace_release_discogs_details(
                        &sql,
                        &release_id,
                        &facts.discogs_details,
                        &fresh(facts.discogs_details.len()),
                    )?;
                }
                Ok(true)
            })
            .await
    }

    /// Ordered by `created_at`.
    pub async fn get_releases_for_album(&self, album_id: &str) -> Result<Vec<DbRelease>, DbError> {
        let album_id = album_id.to_string();
        self.store.read(move |sql| get_releases_for_album_on(&sql, &album_id)).await
    }
    /// Seed a release-file row for tests, its file staged from the original
    /// at `original` as a local import stages it: on this device only, with
    /// the original's path, size, modification time and hashes recorded.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_file_for_test(
        &self,
        file: &NewReleaseFile,
        original: &std::path::Path,
    ) -> Result<coven::FileId, IdentityWriteError> {
        let staged =
            self.insert_files_for_test(vec![(file.clone(), original.to_path_buf())]).await?;
        Ok(staged[0])
    }

    /// [`Self::insert_file_for_test`] for each of `files`, in one write.
    /// Several rows may name one original.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_files_for_test(
        &self,
        files: Vec<(NewReleaseFile, std::path::PathBuf)>,
    ) -> Result<Vec<coven::FileId>, IdentityWriteError> {
        self.insert_files_placed_for_test(
            files
                .into_iter()
                .map(|(file, original)| (file, original, coven::Place::DeviceOnly))
                .collect(),
        )
        .await
    }

    /// [`Self::insert_files_for_test`] with each file's place: `Cloud` queues
    /// its upload, which waits while the store has no storage.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_files_placed_for_test(
        &self,
        files: Vec<(NewReleaseFile, std::path::PathBuf, coven::Place)>,
    ) -> Result<Vec<coven::FileId>, IdentityWriteError> {
        let budget = self.store.test_sources().files().clone();
        let lease = bae_store::lease_one(&budget).await;
        let mut rows = Vec::with_capacity(files.len());
        let mut prepared = Vec::with_capacity(files.len());
        for (file, original, place) in files {
            prepared.push((
                coven::prepare_user_file(&original, &lease, |_| ()).await.map_err(DbError::from)?,
                place,
            ));
            rows.push(file);
        }
        drop(lease);
        self.store
            .write_originals(
                bae_store::Originals {
                    namespace: crate::synced::RELEASE_FILES_NAMESPACE,
                    files: prepared,
                    budget,
                },
                |_| Ok(()),
                move |sql, (), staged| {
                    for (file, id) in rows.iter().zip(&staged) {
                        insert_release_file_row(&sql, file, *id)?;
                    }
                    Ok(staged)
                },
            )
            .await
    }

    /// Insert an audio format and its segments in one transaction — the rows the
    /// import commit writes, exposed for tests that need a resolvable track
    /// without running the whole import pipeline.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_audio_format_with_segments_for_test(
        &self,
        audio_format: &DbAudioFormat,
        segments: &[DbAudioSegment],
    ) -> Result<(), DbError> {
        let (audio_format, segments) = (audio_format.clone(), segments.to_vec());
        self.store
            .call_sql(move |sql| {
                insert_audio_format_row(&sql, &audio_format)?;
                for segment in &segments {
                    insert_audio_segment_row(&sql, segment)?;
                }
                Ok(())
            })
            .await
    }

    /// Insert scrub points as the import commit writes them, for tests whose
    /// segments a test inserted.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn insert_scrub_points_for_test(
        &self,
        points: &DbScrubPoints,
    ) -> Result<(), DbError> {
        let points = points.clone();
        self.store.call_sql(move |sql| insert_scrub_points_row(&sql, &points)).await
    }
    /// The release file `file_id`, of whichever release holds it. Caller-provided
    /// ID — may not exist.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn find_file_by_id(&self, file_id: &str) -> Result<Option<DbFile>, DbError> {
        let file_id = file_id.to_string();
        self.store.read(move |sql| super::release_with_files::release_file_on(&sql, &file_id)).await
    }

    /// Delete a release in one write. Its album's next release in album order
    /// is then the primary; nothing else is written for that. The album, a
    /// work no track performs any more and an artist nothing credits any more
    /// are deleted in the same write (see `Emptiable`).
    /// Each coven file of the release goes with its last reference, and an
    /// upload of one this device still has queued is retired. True when the
    /// release's album went with it.
    pub async fn delete_release_with_cleanup(
        &self,
        plan: ReleaseDeletion,
    ) -> Result<bool, DeletionError> {
        self.store.write(move |sql| delete_release_on(&sql, &plan)).await
    }

    /// Read what deleting `release_id` owes coven; see [`ReleaseDeletion`].
    /// Caller-provided ID — may not exist.
    pub async fn plan_release_deletion(
        &self,
        release_id: &str,
    ) -> Result<Option<ReleaseDeletion>, DbError> {
        let release_id = release_id.to_string();
        self.store.read(move |sql| ReleaseDeletion::plan_on(&sql, &release_id)).await
    }

    /// Find release by ID. Caller-provided ID — may not exist.
    pub async fn find_release_by_id(&self, release_id: &str) -> Result<Option<DbRelease>, DbError> {
        let release_id = release_id.to_string();
        self.store.read(move |sql| find_release_by_id_on(&sql, &release_id)).await
    }
}

/// Delete the release `plan` names inside `sql`'s write, with what it leaves
/// empty. True when the release's album went with it.
pub(super) fn delete_release_on(
    sql: &WriteContext<'_>,
    plan: &ReleaseDeletion,
) -> Result<bool, DeletionError> {
    let emptiable = Emptiable::of_releases(sql, &[plan.release_id()])?;
    plan.apply_on(sql)?;
    sql.run(&DeleteReleaseParams { release_id: plan.release_id() })?;
    Ok(emptiable.remove_emptied(sql)?)
}

// The release `release` as its editor's head shows it beside the form: its
// cover's version, the summary of its audio files as the form's `edits` lay
// them out (the JSON object [`SourceAudioSummary::of_stored_json`] reads), the
// records the form shows as the JSON array
// [`records_of_json`](super::read::records_of_json) reads (the form's own, the
// JSON array `records` of `[catalog, kind, key, album_key]`, once the form
// replaced the release's with `relinked`, else the release's), whether the
// form shows any, and what decides its Discogs data notice: the page the
// release's values came from and the record its cover from Discogs points at;
// no row when the library holds no such release.
coven::fragment!(
    EditedHead complete(release: String, relinked: bool, records: String, edits: String) {
        shows_records: bool,
        shown_records: String,
        source_audio: Option<String>,
        discogs_page: Option<String>,
        discogs_cover_record: Option<String>
    },
    r#"
    SELECT CASE WHEN :relinked THEN json_array_length(:records) > 0
                ELSE EXISTS (SELECT 1 FROM release_records AS linked
                             WHERE linked.release_id = rel.id) END AS shows_records,
           CASE WHEN :relinked
                THEN (SELECT json_group_array(json_object(
                                 'catalog', form.value ->> 0, 'kind', form.value ->> 1,
                                 'key', form.value ->> 2, 'album_key', form.value ->> 3)
                                 ORDER BY form.key)
                      FROM json_each(:records) AS form)
                ELSE described.records END AS shown_records,
           (SELECT summed.files_audio
            FROM @crate::records::file_fragments::FilesAudioSummary(
                files: (SELECT laid.id, laid.original_filename, laid.source_audio_layout,
                               laid.source_audio_content_type, laid.source_audio_duration_ms,
                               laid.source_audio_sample_rate_hz,
                               laid.source_audio_bits_per_sample,
                               laid.source_audio_bitrate_kbps, laid.source_audio_channels
                        FROM @crate::records::sheet_fragments::LaidFiles(
                            release: :release, edits: :edits,
                            segments: (SELECT segment.file_id, segment.added
                                       FROM @crate::records::sheet_fragments::LaidSegments(
                                           release: :release, edits: :edits) AS segment))
                            AS laid)) AS summed) AS source_audio,
           rel.discogs_page, sourced.discogs_cover_record,
           cover.*
    FROM releases AS rel
    JOIN @crate::records::fragments::ReleaseRecords AS described
      ON described.records_release_id = rel.id
    JOIN @crate::records::release_detail::DiscogsCoverRecord AS sourced
      ON sourced.discogs_cover_release_id = rel.id
    LEFT JOIN @crate::records::files::CoverVersion AS cover ON cover.id = rel.id
    WHERE rel.id = :release
"#
);

// Whether the release `release` has a track.
coven::fragment!(
    ReleaseHasTracks complete(release: String) { has_tracks: bool },
    r#"
    SELECT EXISTS (SELECT 1 FROM tracks AS held WHERE held.release_id = :release) AS has_tracks
"#
);

/// A release as its editor's head shows it beside the form.
#[derive(Debug, Clone, PartialEq)]
pub struct EditedRelease {
    /// The version of the release's cover; `None` when it has none.
    pub cover_version: Option<String>,
    /// The summary of the release's audio files as the form lays them out.
    pub source_audio: Option<crate::source_audio::SourceAudioSummary>,
    /// The records the form shows: the form's, once it replaced the
    /// release's, else the release's own; `None` when it shows none.
    pub records: Option<Vec<bae_catalogs::records::ReleaseRecord>>,
    /// The page on Discogs the release's own values came from.
    pub discogs_page: Option<url::Url>,
    /// The page of the release's Discogs record, when its cover came from
    /// Discogs.
    pub discogs_cover_page: Option<url::Url>,
}

/// The release as its editor's head shows it, from its [`EditedHead`] row.
pub fn edited_release_of(head: EditedHead) -> Result<EditedRelease, DbError> {
    let records = super::read::records_of_json(&head.shown_records)?;
    let source_audio = head
        .source_audio
        .as_deref()
        .map(|json| {
            crate::source_audio::SourceAudioSummary::of_stored_json(json)
                .map_err(|reason| DbError::unreadable("a release's audio summary", reason))
        })
        .transpose()?;
    Ok(EditedRelease {
        cover_version: head.cover.and_then(super::files::CoverVersion::into_version),
        source_audio,
        records: head.shows_records.then_some(records),
        discogs_page: bae_store::url_column::decode(
            "releases.discogs_page",
            head.discogs_page.as_deref(),
        )?,
        discogs_cover_page: super::release_detail::discogs_cover_page(
            head.discogs_cover_record.as_deref(),
        )?,
    })
}

// How many rows the connection's writes have changed since it opened, the
// triggers' writes included.
#[cfg(any(test, feature = "test-utils"))]
coven::read!(TotalChanges { changes: i64 }, "SELECT total_changes() AS changes");

// A release row of the album `:album_id`, first in its album.
#[cfg(test)]
coven::write!(
    PlantRelease(id: &'p str, album_id: &'p str, created_at: &'p str),
    r#"
    INSERT INTO releases (id, album_id, created_at, album_order)
    VALUES (:id, :album_id, :created_at, 0)
"#
);

// A release's creation time as `:created_at` holds it, which may be no
// timestamp at all.
#[cfg(test)]
coven::write!(
    DamageReleaseCreatedAt(id: &'p str, created_at: &'p str),
    "UPDATE releases SET created_at = :created_at WHERE id = :id"
);

// The name of the folder the release `:id` was imported from.
#[cfg(test)]
coven::write!(
    SetSourceFolderName(id: &'p str, name: &'p str),
    "UPDATE releases SET source_folder_name = :name WHERE id = :id"
);

#[cfg(test)]
#[path = "release_tests.rs"]
mod tests;
