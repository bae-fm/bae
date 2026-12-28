//! A library release's editor's reads and save.
//!
//! The editor holds its form ([`bae_import::ReleaseEditForm`]): the
//! release's values as the library held them when it opened, and what the
//! person did in it: the form, which each change replaces, a catalog the
//! person applied, which replaces every value the release holds (titles,
//! credits, mediums and places, roles and works, its records and the album
//! they name), and the library album the person picked to file it under.
//! Core keeps no form: opening reads one, applying a catalog, the files'
//! tags or the cleared values returns the form with those values, each part
//! the editor shows is a live query of its own whose request is the form, and
//! saving writes the form whole and returns the form opened on what it saved.
//! Nothing re-reads a catalog or the files' tags: the form holds what the
//! apply read.
//!
//! A save reads what it starts from in one statement
//! ([`bae_import::tables::ReleaseSaveInputs`]) and refuses a release the
//! library no longer holds as its form opened on it (another editor saved
//! it, MCP wrote its fields, or a synced edit arrived) with
//! [`ReleaseEditError::Stale`]. Its write runs that statement again
//! and refuses with the same error when anything it read changed since. A
//! refused save writes nothing, so no save overwrites values its editor
//! never showed. Cancel opens the editor again on the release as it is
//! now.

mod error;
mod metadata;
#[cfg(any(test, feature = "test-utils"))]
mod parts;

pub use error::ReleaseEditError;
#[cfg(any(test, feature = "test-utils"))]
pub use parts::ReleaseEditParts;

use crate::*;
use bae_catalogs::rate_limiter::CallClass;
use bae_records::{DbAlbum, DbPerson};
use bae_store::Store;

/// The live read of one part of a release editor: the request is the form
/// the editor holds, and each value is the part for the form last set. With no
/// form set it delivers nothing.
pub type LiveReleaseEditPart<Part> = bae_store::live_query::LiveRead<Option<ReleaseEditForm>, Part>;

/// A library release's editor and the edits of a release's metadata and
/// pressing: it reads import's forms and the catalogs, and writes through
/// records' atomic writes.
#[derive(Clone)]
pub struct ReleaseEditor {
    store: Store,
    records: bae_records::Records,
    /// The library's languages, which a person a save creates is filled in.
    profiles: bae_members::Profiles,
    /// The import's tables, which read each editor's form and hold the sheet
    /// bindings a release's identity is read with.
    import_tables: tables::ImportTables,
    /// Where an applied catalog release is read.
    release_reads: ReleaseReads,
    /// The catalogs a save that creates people asks what they are filled
    /// with.
    catalogs: CatalogSessions,
    /// Where a person's picture a save fills them with is fetched.
    remote_images: bae_local_cache::images::RemoteImageCache,
    /// The installation's budget of open files, which a save's reads of the
    /// release's files take their places from.
    files: coven::FileBudget,
    loudness_parallelism: std::num::NonZeroUsize,
    diagnostics: bae_diagnostics::Diagnostics,
    runtime_handle: tokio::runtime::Handle,
    clock: coven::ClockRef,
    ids: coven::IdSourceRef,
    /// Closing the library ends the editor's live reads before the store
    /// closes.
    closing: tokio_util::sync::CancellationToken,
}

impl ReleaseEditor {
    pub fn new(
        store: Store,
        records: bae_records::Records,
        profiles: bae_members::Profiles,
        import_tables: tables::ImportTables,
        release_reads: ReleaseReads,
        catalogs: CatalogSessions,
        remote_images: bae_local_cache::images::RemoteImageCache,
        files: coven::FileBudget,
        loudness_parallelism: std::num::NonZeroUsize,
        diagnostics: bae_diagnostics::Diagnostics,
        runtime_handle: tokio::runtime::Handle,
        clock: coven::ClockRef,
        ids: coven::IdSourceRef,
        closing: tokio_util::sync::CancellationToken,
    ) -> Self {
        Self {
            store,
            records,
            profiles,
            import_tables,
            release_reads,
            catalogs,
            remote_images,
            files,
            loudness_parallelism,
            diagnostics,
            runtime_handle,
            clock,
            ids,
            closing,
        }
    }

    /// What a write of `credits`, with `picked` and `gone` as the write takes
    /// them, stores for the people it creates, fetched as the library stands
    /// now: what the sources give each one who links a catalog record (§2.3,
    /// "A person's data"), asked in the library's languages, in `class`.
    async fn new_people_fills(
        &self,
        credits: &[DbPerson],
        picked: &[String],
        gone: bae_records::GonePicked,
        class: CallClass,
    ) -> Result<bae_records::PeopleFillsWrite, ReleaseEditError> {
        let targets = self.records.people_to_fill(credits, picked, gone).await?;
        if targets.is_empty() {
            return Ok(bae_records::PeopleFillsWrite::default());
        }
        let fills = crate::service::person_fills::fetch_people_fills::<ReleaseEditError>(
            &self.catalogs,
            &self.records,
            &self.profiles,
            &self.remote_images,
            &self.diagnostics,
            targets,
            class,
        )
        .await?;
        Ok(bae_records::PeopleFillsWrite::new(fills, &*self.ids, self.store.now_utc()))
    }

    /// The id of a new save of a release that a screen shows.
    pub fn new_release_save(&self) -> ReleaseSaveId {
        ReleaseSaveId::new(self.ids.as_ref())
    }

    /// Whether `save` waits on a busy MusicBrainz. It sends the first value at
    /// once and a new value after each write that changes it. Closing the
    /// library ends it.
    pub fn subscribe_release_save_wait(
        &self,
        save: &ReleaseSaveId,
    ) -> bae_store::live_query::LiveValues<bool> {
        bae_store::live_query::LiveValues::new(
            self.import_tables.subscribe_release_save_wait(save),
            self.closing.child_token(),
            self.diagnostics.bug_sink(),
            self.store.undelivered_changes(),
        )
    }

    /// [`Self::new_people_fills`] for a save: the lookups are one piece of
    /// work, whose wait on a busy MusicBrainz `wait`'s row says when a screen
    /// follows the save, and which `wait` or the library's close stops.
    async fn save_people_fills(
        &self,
        credits: &[DbPerson],
        picked: &[String],
        gone: bae_records::GonePicked,
        wait: Option<&ReleaseSaveWait>,
    ) -> Result<bae_records::PeopleFillsWrite, ReleaseEditError> {
        let (class, work) = CallClass::REQUESTED.in_work(|| self.catalogs.new_work());
        let lookup = self.new_people_fills(credits, picked, gone, class);
        let looked_up = tokio::select! {
            biased;
            () = self.closing.cancelled() => return Err(ReleaseEditError::Stopped),
            looked_up = self.release_reads.during_save_lookup::<_, ReleaseEditError>(
                wait, work, lookup,
            ) => looked_up?,
        };
        looked_up.ok_or(ReleaseEditError::Stopped)?
    }

    /// The audio a catalog release is read against for the library release
    /// `release_id`: its tracks' stored lengths, and what its own files say
    /// it was copied from.
    async fn release_read_audio(
        &self,
        release_id: &str,
    ) -> Result<bae_catalogs::reading::ReadAudio, ReleaseEditError> {
        use crate::extraction::release::{resolve_release_identity, ReleaseIdentityError};
        let release = self
            .records
            .find_release_with_files(release_id)
            .await?
            .ok_or_else(|| ReleaseEditError::release_missing(release_id))?;
        resolve_release_identity(
            &self.import_tables,
            &self.records,
            &self.files,
            &self.diagnostics,
            release_id,
            &release,
        )
        .await
        .map_err(|error| match error {
            ReleaseIdentityError::Database(error) => ReleaseEditError::Database(error),
            ReleaseIdentityError::Panicked(failed) => ReleaseEditError::from(failed),
        })?
        .read_audio()
        .map_err(ReleaseEditError::from)
    }

    /// The form an editor opens with on a library release: its values as
    /// the library holds them, with nothing edited, applied or picked.
    pub async fn open_release_edit(
        &self,
        release_id: &str,
    ) -> Result<ReleaseEditForm, ReleaseEditError> {
        self.import_tables.read_release_edit_form(release_id).await?.map_err(seed_refusal)
    }

    /// The live read of one part of a release editor, which reads nothing
    /// until the editor sets its form. Each reads again after each write that
    /// changes what it read: an artist merged in the library, the album
    /// renamed, a cover picked, the release deleted.
    fn live_release_edit_part<Part: Clone + PartialEq + Send + 'static>(
        &self,
        part: tables::EditorPartRead<Part>,
    ) -> LiveReleaseEditPart<Part> {
        bae_store::live_query::LiveRead::new(
            bae_store::live_query::CancellableLiveQuery::new(
                part,
                self.closing.child_token(),
                self.diagnostics.bug_sink(),
                self.store.undelivered_changes(),
            ),
            |_read, part| part,
        )
    }

    /// The editor's head: the release's cover, the summary of its audio and
    /// its records; `None` once the form's release is gone.
    pub fn subscribe_release_edit_head(&self) -> LiveReleaseEditPart<Option<ReleaseEditHead>> {
        self.live_release_edit_part(self.import_tables.subscribe_release_edit_head())
    }

    /// The form's album artists, each with how it stands to the library;
    /// `None` when the form names none.
    pub fn subscribe_release_edit_album_artists(&self) -> LiveReleaseEditPart<Option<ArtistField>> {
        self.live_release_edit_part(self.import_tables.subscribe_release_edit_album_artists())
    }

    /// The release's tracks on the track table's sides, each beside the form
    /// row that edits it; `None` when the release has no track.
    pub fn subscribe_release_edit_tracks(
        &self,
    ) -> LiveReleaseEditPart<Option<Vec<TrackTableSide>>> {
        self.live_release_edit_part(self.import_tables.subscribe_release_edit_tracks())
    }

    /// The files the release carries that no track plays from; `None` when
    /// it carries none.
    pub fn subscribe_release_edit_files(&self) -> LiveReleaseEditPart<Option<Vec<MappingFileRow>>> {
        self.live_release_edit_part(self.import_tables.subscribe_release_edit_files())
    }

    /// The images bae can show among the release's files; `None` when it has
    /// none.
    pub fn subscribe_release_edit_images(&self) -> LiveReleaseEditPart<Option<Vec<ReleaseImage>>> {
        self.live_release_edit_part(self.import_tables.subscribe_release_edit_images())
    }

    /// The album a save of the form files the release under.
    pub fn subscribe_release_edit_filed_album(&self) -> LiveReleaseEditPart<Option<DraftAlbum>> {
        self.live_release_edit_part(self.import_tables.subscribe_release_edit_filed_album())
    }

    /// The names of the audio files a save reads before it writes; `None`
    /// when it reads none.
    pub fn subscribe_release_edit_files_to_read(&self) -> LiveReleaseEditPart<Option<Vec<String>>> {
        self.live_release_edit_part(self.import_tables.subscribe_release_edit_files_to_read())
    }

    /// `form` with the catalog release `link` picks applied: read it against
    /// the release's tracks' stored lengths and its files, as identification
    /// reads them, and return the form holding every value it gives and the
    /// records it names until the save. The form's values become the
    /// reading's, and its draft lays the tracks out at the places it gives
    /// them; the cover is the release's own, which an apply never changes.
    /// The method refuses a release whose tracks the reading cannot lay out,
    /// naming both counts, and tells `steps` about each fetch it waits on.
    pub async fn apply_release_edit_catalog(
        &self,
        form: ReleaseEditForm,
        link: &bae_identify::PressingLink,
        steps: &CatalogApplySteps,
    ) -> Result<ReleaseEditForm, ReleaseEditError> {
        let release_id = form.release_id.as_str();
        // Nothing names these releases, so they are read and never stored.
        let release = self.release_reads.applied_release(&link.record, steps).await?.release;
        let partners: Vec<_> = self
            .release_reads
            .partners(&link.record, &link.partners, CallClass::AWAITED, steps)
            .await?
            .into_iter()
            .map(|partner| partner.release)
            .collect();
        let audio = self.release_read_audio(release_id).await?;
        let values = match release.read(&audio) {
            Ok(values) => values,
            Err(refusal) => {
                return Err(ReleaseEditError::from(
                    ImportError::of_reading_refusal(&self.records, &release, refusal).await,
                ));
            }
        };
        if values.tracks.is_empty() {
            return Err(ReleaseEditError::from(ImportError::MetadataTrackCount {
                folder_tracks: audio.track_count(),
                release_tracks: 0,
            }));
        }
        let track_ids: Vec<String> =
            form.edit.tracks.iter().map(|track| track.id.clone()).collect();
        let applied = AppliedCatalog {
            values: AppliedValues {
                draft: reading_draft::library_draft(values, track_ids),
                discogs_page: release.discogs_page.clone(),
            },
            records: service::records_for_commit(&release, &partners),
        };
        Ok(form.applying(applied))
    }

    /// `form` with its metadata cleared: no album title, artist or year, a
    /// blank pressing, and each track untitled, credited to the album's
    /// artists and with no listed length, role or work, on the mediums and
    /// at the places the library holds for the release. The records, the
    /// sides picked for CUE sheets and the album pick stay as they are, and
    /// nothing is written until a save.
    pub async fn clear_release_edit(
        &self,
        form: ReleaseEditForm,
    ) -> Result<ReleaseEditForm, ReleaseEditError> {
        let cleared = self.import_tables.cleared_release_edit_values(&form).await?;
        Ok(form.applying_values(cleared))
    }

    /// Save `form`: in one write, the form as the person left it, every
    /// value the catalog the person applied gives (its mediums and places,
    /// roles and works), its records, and the album the release lands in:
    /// the one the person picked, else the one the applied records name. A
    /// form where the person applied no catalog writes the fields, and moves
    /// the release only to an album the person picked. A form that binds
    /// CUE sheets' `FILE` lines to other audio files reads those files
    /// first, and the write replaces the audio rows of the sheets' tracks
    /// (see [`service::rebound_sheet_audio`]). A form that
    /// ignores a CUE sheet or binds a `FILE` line to no audio deletes the
    /// affected tracks and adds a track for each audio file that then has none (see
    /// [`service::rebound_sheet_audio`]). When the library no
    /// longer holds a library artist or album the person picked, `gone` says
    /// what the save does. The same write reads the release as this save
    /// wrote it, and the method returns the form opened on that.
    ///
    /// Before the write, the save fetches what the sources give each person
    /// it creates who links a catalog record, and the write stores it (§2.3,
    /// "A person's data"). A picture that can't be fetched fails the save.
    ///
    /// Refused with [`ReleaseEditError::TrackDataWouldBeLost`], writing nothing
    /// and before it reads any audio, when `lost` refuses and the save
    /// deletes a track that has a rating, a play in the history or a playlist
    /// entry.
    ///
    /// Refused with [`ReleaseEditError::Stale`], writing nothing, when
    /// the library no longer holds the release as the form opened on it, or
    /// holds anything the save read differently by the time it writes. The
    /// write itself finds the latter out, and whether the library holds the
    /// picked artists and album: it reads the save's inputs, the artists and
    /// the album as they stand, so no write lands between the checks and the
    /// rows.
    ///
    /// While the save looks up the people it creates, `wait`, of a save that
    /// a screen follows, hears of a busy MusicBrainz and can stop the save,
    /// which then fails with [`ReleaseEditError::Stopped`], writing nothing.
    pub async fn save_release_edit(
        &self,
        form: ReleaseEditForm,
        gone: GonePick,
        lost: LostTrackData,
        wait: Option<&ReleaseSaveWait>,
    ) -> Result<ReleaseEditForm, ReleaseEditError> {
        let release_id = form.release_id.clone();
        let shaped = form.edit.shape()?;
        shaped.metadata.validate()?;
        let inputs =
            self.import_tables.read_release_save_inputs(&form).await?.map_err(seed_refusal)?;
        if inputs.seed != form.opened {
            return Err(ReleaseEditError::Stale { release_id });
        }
        if inputs.deletes_kept_data && lost == LostTrackData::Refuse {
            return Err(ReleaseEditError::TrackDataWouldBeLost { release_id });
        }
        let plan = self.release_edit_plan(&form, &form.album_pick, &shaped, &inputs)?;
        let gone = match (gone, &form.album_pick) {
            (GonePick::Refuse, _) => bae_records::GonePicks::Refuse,
            (GonePick::Unpick, AlbumPick::Album { .. }) => bae_records::GonePicks::Unpick {
                unpicked: Some(self.release_edit_plan(
                    &form,
                    &AlbumPick::Records,
                    &shaped,
                    &inputs,
                )?),
            },
            (GonePick::Unpick, _) => bae_records::GonePicks::Unpick { unpicked: None },
        };
        let rebound = service::rebound_sheet_audio(
            &inputs,
            &self.records,
            &self.files,
            self.loudness_parallelism,
            &self.diagnostics,
            &self.runtime_handle,
            self.clock.clone(),
            self.ids.clone(),
            &form,
        )
        .await?;
        let lays_out = !form.sheet_places.is_empty()
            || rebound.as_ref().is_some_and(|audio| !audio.dropped.is_empty());
        let saved_id = release_id.clone();
        let (opened_form, layout_form, decisions_form) = (form.clone(), form.clone(), form);
        let inputs_unchanged = move |sql: &bae_store::WriteContext<'_>| {
            tables::release_save_inputs_unchanged_on(sql, &opened_form, &inputs)
        };
        let layout = move |sql: &bae_store::WriteContext<'_>| {
            lays_out.then(|| tables::release_edit_layout_on(sql, &layout_form)).transpose()
        };
        let bindings = rebound.as_ref().map_or_else(Vec::new, |audio| audio.bindings.clone());
        let sheet_decisions =
            move |sql: &bae_store::WriteContext<'_>,
                  honored: &[(String, bae_types::mediums::MediumSide)]| {
                tables::store_release_edit_sheet_decisions_on(
                    sql,
                    &decisions_form,
                    &bindings,
                    honored,
                )
            };
        let saved =
            move |sql: &bae_store::WriteContext<'_>| tables::release_edit_form_on(sql, &saved_id);
        let (credits, picked) = plan.credits();
        let fills = self.save_people_fills(credits, picked, gone.people(), wait).await?;
        self.records
            .save_release_edit_atomic(
                plan,
                gone,
                inputs_unchanged,
                layout,
                rebound,
                sheet_decisions,
                saved,
                fills,
            )
            .await
            .map_err(|error| release_edit_save_error(error, &release_id))
    }

    /// What a save of `form`, which read `inputs`, writes with the album
    /// pick `pick`: where the release goes, its rows, and whether the album
    /// keeps its own fields.
    fn release_edit_plan(
        &self,
        form: &ReleaseEditForm,
        pick: &AlbumPick,
        shaped: &ReleaseUserEdit,
        inputs: &tables::ReleaseSaveInputs,
    ) -> Result<bae_records::ReleaseEditPlan, ReleaseEditError> {
        let release_id = form.release_id.as_str();
        let edit = &form.edit;
        let bae_records::records::ReleaseToEdit { release, album: current_album, tracks } =
            &inputs.release;
        let current_album_id = &current_album.id;
        // The records the release has once saved: the form's, where it
        // replaces them, else its own.
        let records = form.records.as_ref().unwrap_or(&inputs.records);
        let change = match (pick, &form.records) {
            (AlbumPick::Album { album_id }, _) => Some(bae_records::RecordsChange {
                release_id: release_id.to_string(),
                records: records.clone(),
                current_album_id: current_album_id.clone(),
                target_album_id: album_id.clone(),
                new_album: None,
            }),
            (AlbumPick::New, _) => {
                let new_album = self.records.fresh_album_like(current_album);
                Some(bae_records::RecordsChange {
                    release_id: release_id.to_string(),
                    records: records.clone(),
                    current_album_id: current_album_id.clone(),
                    target_album_id: new_album.id.clone(),
                    new_album: Some(new_album),
                })
            }
            // Unlinked, the release drops its records and stays in its
            // album.
            (AlbumPick::Records, Some(records)) if records.is_empty() => {
                Some(bae_records::RecordsChange {
                    release_id: release_id.to_string(),
                    records: Vec::new(),
                    current_album_id: current_album_id.clone(),
                    target_album_id: current_album_id.clone(),
                    new_album: None,
                })
            }
            (AlbumPick::Records, Some(records)) => Some(self.records.records_change_filed(
                release_id,
                records.clone(),
                inputs.facts.filed.clone(),
                current_album,
            )),
            (AlbumPick::Records, None) => None,
        };
        let target_album_id = change
            .as_ref()
            .map_or(current_album_id.clone(), |change| change.target_album_id.clone());
        // A release the person moved into another album keeps that album's
        // own title and artists.
        let album_fields = if matches!(pick, AlbumPick::Album { album_id } if album_id != current_album_id)
        {
            bae_records::AlbumFields::Kept
        } else {
            bae_records::AlbumFields::Written
        };
        let write = match &form.applied {
            Some(applied) => {
                let mut draft = applied.draft.clone();
                draft.album_title = edit.album_title.clone();
                draft.album_person_assignments = edit.album_person_assignments.clone();
                draft.album_year = edit.album_year.clone();
                draft.pressing = edit.pressing.clone();
                for (track, edited) in draft.tracks.iter_mut().zip(&edit.tracks) {
                    track.edit.title = edited.title.clone();
                    track.edit.person_assignments = edited.person_assignments.clone();
                }
                let keys = assemble::RowKeys {
                    album_id: target_album_id,
                    release_id: release_id.to_string(),
                    track_id: &|track: &LibraryTrack| track.0.clone(),
                };
                let mut assembled =
                    assemble::assemble_rows(&draft, &keys, self.clock.as_ref(), self.ids.as_ref())?;
                assembled.parsed.release.discogs_page = applied.discogs_page.clone();
                bae_records::ReleaseEditWrite::Applied {
                    rows: assembled.parsed,
                    picked: assembled.picked.into_iter().collect(),
                }
            }
            None => {
                // The write takes the album's id and the edit's title, year
                // and credits, and nothing else of the row, so the album the
                // release is in stands for the one it moves into; the write
                // checks that the library holds that one.
                let album_row = DbAlbum { id: target_album_id, ..current_album.clone() };
                bae_records::ReleaseEditWrite::Fields(self.release_metadata_rows(
                    album_row,
                    release.clone(),
                    tracks,
                    &ReleaseUserEdit {
                        metadata: shaped.metadata.clone().normalized(),
                        facts: shaped.facts.clone(),
                    },
                )?)
            }
        };
        Ok(bae_records::ReleaseEditPlan { change, write, album_fields })
    }
}

/// What a save does when it deletes a track that has a rating, a play in the
/// history or a playlist entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LostTrackData {
    /// The save refuses, writing nothing, with
    /// [`ReleaseEditError::TrackDataWouldBeLost`]: the person has not accepted the
    /// loss.
    Refuse,
    /// The save deletes the tracks and their data: the person accepted the
    /// loss, or the caller saves with no person to ask.
    Accept,
}

/// What a save does when the library no longer holds a library artist or
/// album the form picked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GonePick {
    /// The pick stops being the pick, as the editor's draft shows it: the
    /// save writes a picked artist as a credit of the values the form holds
    /// for it, and files the release as with no album pick.
    Unpick,
    /// The save refuses, writing nothing, with [`ReleaseEditError::AlbumMissing`]
    /// for the album and [`ReleaseEditError::Identity`] for an artist, for a
    /// caller that named them itself.
    Refuse,
}

/// Why bae can't read a release as its editor does, as the editor words it.
fn seed_refusal(refusal: tables::ReleaseEditSeedRefusal) -> ReleaseEditError {
    use tables::ReleaseEditSeedRefusal as R;
    match refusal {
        R::ReleaseMissing(release_id) => ReleaseEditError::ReleaseMissing { release_id },
        R::Unreadable(error) => ReleaseEditError::from(error),
    }
}

/// A save's refusal as the editor words it: a release changed since the
/// editor opened is [`ReleaseEditError::Stale`].
fn release_edit_save_error(
    error: bae_records::ReleaseEditSaveError,
    release_id: &str,
) -> ReleaseEditError {
    use bae_records::ReleaseEditRefusal as R;
    ReleaseEditError::of_write(error, &|refusal| match refusal {
        R::Stale => ReleaseEditError::Stale { release_id: release_id.to_string() },
        R::Gone => ReleaseEditError::release_missing(release_id),
        R::AlbumGone { album_id } => ReleaseEditError::AlbumMissing { album_id },
        R::PeopleChanged => ReleaseEditError::PeopleChanged,
        R::Identity(refusal) => ReleaseEditError::Identity(refusal),
    })
}
