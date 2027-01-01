use super::*;

/// Refuse to answer a waited-on scan when `status` is of a watched folder
/// whose read failed or has not ended.
fn check_read_ended_well(
    status: bae_import::WatchedFolderScanStatus,
) -> Result<(), AutomationError> {
    let folder = coven::path_text(&status.folder.path);
    match status.status {
        bae_import::FolderScanStatus::NotScanned
        | bae_import::FolderScanStatus::Complete { .. }
        | bae_import::FolderScanStatus::NotWatched { .. } => Ok(()),
        bae_import::FolderScanStatus::Failed { error, .. } => Err(error.in_context(folder).into()),
        bae_import::FolderScanStatus::Scanning { .. } => Err(AutomationError::import(format!(
            "{folder}: another read of it began before this one was over"
        ))),
    }
}

impl Automation {
    /// The tools over one library's domains, with its store, which their reads
    /// run on, and its directory.
    pub fn new(
        store: bae_store::Store,
        library_path: PathBuf,
        import: bae_import::ImportServiceHandle,
        release_editor: bae_import::ReleaseEditor,
        transfers: bae_transfers::Transfers,
    ) -> Self {
        Self { store, library_path, import, release_editor, transfers }
    }

    pub(crate) async fn config_get(&self) -> Result<AutomationConfig, AutomationError> {
        Ok(AutomationConfig {
            library_id: self.store.store_id().to_string(),
            library_name: self.store.store_name().await?,
            library_path: self.library_path.to_string_lossy().to_string(),
            mcp: bae_preferences::preferences(&self.store).await?.mcp.into(),
        })
    }

    pub(crate) async fn watched_folders(
        &self,
    ) -> Result<Vec<AutomationWatchedFolder>, AutomationError> {
        Ok(self
            .import
            .watched_folders()
            .await?
            .into_iter()
            .map(|folder| AutomationWatchedFolder {
                key: watched_folder_key(&folder.path),
                path: coven::path_text(&folder.path),
                name: folder.name,
            })
            .collect())
    }

    pub(crate) async fn add_watched_folder(
        &self,
        path: String,
    ) -> Result<Vec<AutomationWatchedFolder>, AutomationError> {
        self.import.add_watched_folder(PathBuf::from(path)).await?;
        self.watched_folders().await
    }

    /// Stop watching the folder the list's `key` names.
    pub(crate) async fn remove_watched_folder(
        &self,
        key: String,
    ) -> Result<Vec<AutomationWatchedFolder>, AutomationError> {
        self.import.remove_watched_folder(watched_folder_named(&key)?).await?;
        self.watched_folders().await
    }

    pub(crate) async fn scan_watched_folders(
        &self,
        wait: ScanWait,
    ) -> Result<AutomationScanResult, AutomationError> {
        match wait {
            ScanWait::NoWait => {
                self.import.scan_watched_folders().await?;
            }
            ScanWait::UntilFinished { timeout_ms } => {
                let statuses = tokio::time::timeout(
                    Duration::from_millis(timeout_ms),
                    self.import.read_watched_folders(),
                )
                .await
                .map_err(|elapsed| {
                    AutomationError::Timeout(format!(
                        "timed out waiting for watched-folder scan after {timeout_ms} ms: {elapsed}"
                    ))
                })??;
                for status in statuses {
                    check_read_ended_well(status)?;
                }
            }
        }
        Ok(AutomationScanResult {
            watched_folders: self.watched_folders().await?,
            candidates: self.list_candidates().await?,
        })
    }

    /// Every candidate the import list lists, in candidate-key order, read
    /// with their drafts in one statement.
    pub(crate) async fn list_candidates(
        &self,
    ) -> Result<Vec<AutomationCandidate>, AutomationError> {
        let listed = crate::reads::candidates::load_listed_candidates(&self.store).await?;
        let percents = self.import.import_percents();
        listed.iter().map(|listed| automation_candidate(listed, &percents)).collect()
    }

    /// One candidate by key, or `NotFound`. A request naming a key the import
    /// tables hold nothing for is refused rather than answered: core reads a
    /// key it has recorded nothing against as "the pipeline hasn't run", which
    /// is right for a scanned candidate awaiting identification and
    /// indistinguishable from a typo.
    pub(crate) async fn get_candidate(
        &self,
        candidate_key: String,
    ) -> Result<AutomationCandidate, AutomationError> {
        let key = candidate_key_named(&candidate_key)?;
        let Some(listed) =
            crate::reads::candidates::load_listed_candidate(&self.store, &key).await?
        else {
            return Err(unknown_candidate(&candidate_key));
        };
        automation_candidate(&listed, &self.import.import_percents())
    }

    /// The key `candidate_key` names, refused unless the import tables hold
    /// a candidate under it, so a typo is refused here rather than stored.
    async fn known_key(&self, candidate_key: String) -> Result<CandidateKey, AutomationError> {
        let key = candidate_key_named(&candidate_key)?;
        if !self.import.holds_candidate(&key).await.map_err(AutomationError::from)? {
            return Err(unknown_candidate(&candidate_key));
        }
        Ok(key)
    }

    pub(crate) async fn set_candidate_skipped(
        &self,
        candidate_key: String,
        skipped: bool,
    ) -> Result<(), AutomationError> {
        self.import.set_candidate_skipped(candidate_key_named(&candidate_key)?, skipped).await?;
        Ok(())
    }

    pub(crate) async fn search_imports(
        &self,
        query: AutomationSearchQuery,
    ) -> Result<AutomationSearchResults, AutomationError> {
        let (query, source) = search_query(query);
        let results = self.import.search_with_status(query, source).await?;
        Ok(AutomationSearchResults::from_core(results))
    }

    /// Link a candidate to a release and read its draft from it.
    pub(crate) async fn select_candidate_release(
        &self,
        candidate_key: String,
        link: AutomationPressingLink,
    ) -> Result<EmptyResponse, AutomationError> {
        let key = self.known_key(candidate_key).await?;
        self.import
            .select_candidate_release(
                key,
                link.into_core(),
                bae_import::CatalogApplySteps::unread(),
            )
            .await?;
        Ok(EmptyResponse {})
    }

    /// Read a candidate's draft from its files' own tags, leaving its release
    /// link as it is.
    pub(crate) async fn read_candidate_file_tags(
        &self,
        candidate_key: String,
    ) -> Result<EmptyResponse, AutomationError> {
        let key = self.known_key(candidate_key).await?;
        self.import.select_candidate_file_tags(key).await?;
        Ok(EmptyResponse {})
    }

    /// Type one album-level metadata field over what the pick seeds.
    pub(crate) async fn set_candidate_edit_field(
        &self,
        candidate_key: String,
        field: AutomationCandidateEditField,
        value: String,
    ) -> Result<EmptyResponse, AutomationError> {
        let key = self.known_key(candidate_key).await?;
        self.import
            .set_candidate_edit_field(
                &key,
                bae_import::DraftFieldEdit::Text { field: field.into_core(), value },
            )
            .await?;
        Ok(EmptyResponse {})
    }

    /// Add, change or remove one of the candidate's label rows.
    pub(crate) async fn change_candidate_label(
        &self,
        candidate_key: String,
        change: AutomationLabelChange,
    ) -> Result<EmptyResponse, AutomationError> {
        let key = self.known_key(candidate_key).await?;
        self.import
            .set_candidate_edit_field(
                &key,
                bae_import::DraftFieldEdit::Pressing(bae_import::PressingChange::Labels(vec![
                    change.into_core(),
                ])),
            )
            .await?;
        Ok(EmptyResponse {})
    }

    /// Pick the library album the candidate joins, or leave it to its records.
    pub(crate) async fn set_candidate_album(
        &self,
        candidate_key: String,
        album_id: Option<String>,
    ) -> Result<EmptyResponse, AutomationError> {
        let key = self.known_key(candidate_key).await?;
        let pick = match album_id {
            Some(album_id) => bae_import::AlbumPick::Album { album_id },
            None => bae_import::AlbumPick::Records,
        };
        self.import.set_candidate_album(&key, pick).await?;
        Ok(EmptyResponse {})
    }

    /// Add, change or remove one of the candidate's barcode rows.
    pub(crate) async fn change_candidate_barcode(
        &self,
        candidate_key: String,
        change: AutomationBarcodeChange,
    ) -> Result<EmptyResponse, AutomationError> {
        let key = self.known_key(candidate_key).await?;
        self.import
            .set_candidate_edit_field(
                &key,
                bae_import::DraftFieldEdit::Pressing(bae_import::PressingChange::Barcodes(vec![
                    change.into_core(),
                ])),
            )
            .await?;
        Ok(EmptyResponse {})
    }

    /// Choose one of what the candidate's pressing is.
    pub(crate) async fn set_candidate_pressing_fact(
        &self,
        candidate_key: String,
        fact: AutomationPressingFactEdit,
    ) -> Result<EmptyResponse, AutomationError> {
        let key = self.known_key(candidate_key).await?;
        self.import
            .set_candidate_edit_field(
                &key,
                bae_import::DraftFieldEdit::Pressing(bae_import::PressingChange::Fact(
                    fact.into_core(),
                )),
            )
            .await?;
        Ok(EmptyResponse {})
    }

    /// Choose the cover this candidate commits with.
    pub(crate) async fn set_candidate_cover(
        &self,
        candidate_key: String,
        cover: AutomationCoverSelection,
    ) -> Result<EmptyResponse, AutomationError> {
        let key = self.known_key(candidate_key).await?;
        let cover = cover_selection(cover);
        // An agent types the address, so it is refused here when no request
        // can be made of it.
        if let CoverSelection::Remote(image, _) = &cover {
            if let Some(address) = image.non_web_address() {
                return Err(AutomationError::Validation(format!(
                    "{address:?} is not a web address"
                )));
            }
        }
        self.import.set_candidate_cover(&key, cover).await?;
        Ok(EmptyResponse {})
    }

    /// Start an import of a candidate from what it stores, to where the stored
    /// import destination says, or in place on the computer that keeps the
    /// library; while the release its run picked is read in full,
    /// or that pick's cover is fetched, it imports once the pick is stored and
    /// the fetch has ended.
    pub(crate) async fn start_import(
        &self,
        candidate_key: String,
    ) -> Result<AutomationImportStarted, AutomationError> {
        Ok(match self.import.start_import(&candidate_key_named(&candidate_key)?).await? {
            bae_import::ImportStart::Queued { import_id } => {
                AutomationImportStarted::Queued { import_id }
            }
            bae_import::ImportStart::WhenPickReady => AutomationImportStarted::WhenPickReady,
        })
    }

    pub(crate) async fn release_detail(
        &self,
        release_id: String,
    ) -> Result<AutomationRelease, AutomationError> {
        let read = crate::reads::release::release(&self.store, &release_id)
            .await?
            .ok_or_else(|| release_not_found(&release_id))?;
        Ok(automation_release(
            read.detail,
            read.track_groups,
            read.storage_state,
            read.actions,
            read.move_failure,
        ))
    }

    /// Enqueue a release to export its files verbatim to `target_dir`. Returns
    /// immediately once queued; the copy runs on the background export queue.
    pub(crate) async fn export_release(
        &self,
        release_id: String,
        target_dir: String,
    ) -> Result<AutomationReleaseExport, AutomationError> {
        self.transfers.enqueue_export(&release_id, PathBuf::from(target_dir)).await?;
        Ok(AutomationReleaseExport { release_id })
    }

    /// Run a storage transition against one release: the same calls the desktop
    /// Storage Manager's row menu makes.
    ///
    /// The release is resolved first, so a key that names nothing is refused
    /// rather than handed to a transfer. Which transitions are available is
    /// core's answer, read off the release's own `storage_actions` — the list the
    /// desktop renders its menu from — so this refuses exactly what the UI hides
    /// (not syncing, already local, already pinned, a failed move to the cloud)
    /// without deciding anything itself. Where a computer keeps the library, core
    /// says that the transition doesn't apply there before it says what the
    /// release offers. Cancel is not gated: core dispatches it
    /// to whichever transition is running, ends a failed move, and does nothing
    /// when there is neither.
    pub(crate) async fn release_storage_action(
        &self,
        release_id: String,
        action: AutomationStorageAction,
    ) -> Result<AutomationStorageActionOutcome, AutomationError> {
        let offered = self.release_storage_actions(&release_id).await?;
        if let Some(action) = action.transition() {
            self.transfers.refuse_where_a_computer_keeps(action).await?;
        }
        match action {
            AutomationStorageAction::Upload => {
                require_action(
                    &release_id,
                    &offered,
                    AutomationReleaseStorageAction::Upload,
                    "upload",
                )?;
                let mut outcome =
                    self.transfers.upload_releases(std::slice::from_ref(&release_id)).await?;
                if let Some(refusal) = outcome.refusals.pop() {
                    return Err(refusal.error.into());
                }
                require_run(&release_id, &outcome.release_ids, "upload")?;
                Ok(AutomationStorageActionOutcome::UploadQueued { release_id })
            }
            AutomationStorageAction::Pin => {
                require_action(&release_id, &offered, AutomationReleaseStorageAction::Pin, "pin")?;
                // The pin joins the download queue rather than running inline —
                // the same path the Storage Manager's Pin uses, so a batch
                // serializes and reports through the Downloads pane.
                self.transfers.enqueue_pins(vec![release_id.clone()]).await?;
                Ok(AutomationStorageActionOutcome::PinQueued { release_id })
            }
            AutomationStorageAction::Unpin => {
                require_action(
                    &release_id,
                    &offered,
                    AutomationReleaseStorageAction::Unpin,
                    "unpin",
                )?;
                let unpinned =
                    self.transfers.unpin_releases(std::slice::from_ref(&release_id)).await?;
                require_run(&release_id, &unpinned, "unpin")?;
                Ok(AutomationStorageActionOutcome::Unpinned { release_id })
            }
            AutomationStorageAction::MoveToThisDevice { destination_dir } => {
                require_action(
                    &release_id,
                    &offered,
                    AutomationReleaseStorageAction::MoveToThisDevice,
                    "detach audio",
                )?;
                // The move-to-this-device joins the download queue rather than running
                // inline, as the Storage Manager's Move to this device does.
                let queued = self
                    .transfers
                    .move_releases_to_this_device(
                        vec![release_id.clone()],
                        std::path::Path::new(&destination_dir),
                    )
                    .await?;
                require_run(&release_id, &queued, "detach audio")?;
                Ok(AutomationStorageActionOutcome::MoveToThisDeviceQueued { release_id })
            }
            AutomationStorageAction::Cancel => {
                self.transfers.cancel_release_transition(&release_id).await?;
                Ok(AutomationStorageActionOutcome::Cancelled { release_id })
            }
        }
    }

    /// What the release offers now and what holds it back, or `NotFound` when
    /// no release wears that id.
    async fn release_storage_actions(
        &self,
        release_id: &str,
    ) -> Result<bae_transfers::DbStorageActions, AutomationError> {
        crate::reads::release::storage_actions(&self.store, release_id)
            .await?
            .ok_or_else(|| release_not_found(release_id))
    }

    /// The current export-queue snapshot: per-release state, each release as
    /// the library holds it now, and rolled-up counts.
    pub(crate) async fn output_status(&self) -> Result<AutomationOutputSnapshot, AutomationError> {
        Ok(automation_output_snapshot(self.transfers.output_snapshot().await?))
    }

    /// Re-identify a library release as the catalog release `pressing`
    /// names: apply it to a form of its own and save it as applied: every
    /// value, the records, and the album they name, or the library album
    /// `album_id` picked over it, in one write as the editor's save.
    pub(crate) async fn reidentify_release(
        &self,
        release_id: String,
        pressing: AutomationPressingLink,
        album_id: Option<String>,
    ) -> Result<(), AutomationError> {
        let link = pressing.into_core();
        // A form of its own: an editor open on the release in the app keeps
        // its apply and pick, and this save makes that editor's save refuse.
        let form = self.release_editor.open_release_edit(&release_id).await?;
        let mut form = self
            .release_editor
            .apply_release_edit_catalog(form, &link, &bae_import::CatalogApplySteps::unread())
            .await?;
        if let Some(album_id) = album_id {
            form.album_pick = bae_import::AlbumPick::Album { album_id };
        }
        self.release_editor
            .save_release_edit(
                form,
                bae_import::GonePick::Refuse,
                bae_import::LostTrackData::Accept,
            )
            .await?;
        Ok(())
    }

    /// Move a library release into the library album `album_id`, which keeps
    /// its own title and artists: the editor's album pick, saved with the
    /// release's values as they stand, in a form of its own.
    pub(crate) async fn set_release_album(
        &self,
        release_id: String,
        album_id: String,
    ) -> Result<(), AutomationError> {
        let mut form = self.release_editor.open_release_edit(&release_id).await?;
        form.album_pick = bae_import::AlbumPick::Album { album_id };
        self.release_editor
            .save_release_edit(
                form,
                bae_import::GonePick::Refuse,
                bae_import::LostTrackData::Accept,
            )
            .await?;
        Ok(())
    }

    pub(crate) async fn update_release_metadata(
        &self,
        release_id: String,
        edit: AutomationReleaseMetadataEdit,
    ) -> Result<(), AutomationError> {
        self.release_editor
            .apply_release_metadata_user_edit(&release_id, &edit.into_core())
            .await?;
        Ok(())
    }

    /// Choose one of what a library release's pressing is.
    pub(crate) async fn set_release_pressing_fact(
        &self,
        release_id: String,
        fact: AutomationPressingFactEdit,
    ) -> Result<(), AutomationError> {
        self.release_editor.change_release_pressing_fact(&release_id, fact.into_core()).await?;
        Ok(())
    }

    pub(crate) async fn search_library(
        &self,
        query: String,
    ) -> Result<AutomationLibrarySearchResults, AutomationError> {
        // Trimming and the blank check are core policy: a blank query is not a
        // search and returns nothing, rather than matching every row.
        let found = match bae_views::LibrarySearchQuery::parse(&query) {
            Some(query) => crate::reads::search::found(&self.store, &query).await?,
            None => crate::reads::search::Found::default(),
        };
        Ok(automation_library_search_results(found))
    }

    pub async fn call_tool(
        &self,
        tool: AutomationTool,
        args: Value,
    ) -> Result<Value, AutomationError> {
        match tool {
            AutomationTool::ConfigGet => {
                expect_no_args(args, tool.name())?;
                to_value(self.config_get().await?)
            }
            AutomationTool::WatchedFoldersList => {
                expect_no_args(args, tool.name())?;
                to_list_value("watched_folders", self.watched_folders().await?)
            }
            AutomationTool::WatchedFolderAdd => {
                let input: PathInput = from_value(args)?;
                to_list_value("watched_folders", self.add_watched_folder(input.path).await?)
            }
            AutomationTool::WatchedFolderRemove => {
                let input: WatchedFolderKeyInput = from_value(args)?;
                to_list_value("watched_folders", self.remove_watched_folder(input.key).await?)
            }
            AutomationTool::WatchedFoldersScan => {
                let wait: ScanWait = from_value(args)?;
                to_value(self.scan_watched_folders(wait).await?)
            }
            AutomationTool::ImportCandidatesList => {
                expect_no_args(args, tool.name())?;
                to_list_value("candidates", self.list_candidates().await?)
            }
            AutomationTool::ImportCandidateGet => {
                let input: CandidateKeyInput = from_value(args)?;
                to_value(self.get_candidate(input.candidate_key).await?)
            }
            AutomationTool::ImportCandidateSkipSet => {
                let input: CandidateSkipSetInput = from_value(args)?;
                self.set_candidate_skipped(input.candidate_key, input.skipped).await?;
                to_value(EmptyResponse {})
            }
            AutomationTool::ImportSearch => {
                let query: AutomationSearchQuery = from_value(args)?;
                to_value(self.search_imports(query).await?)
            }
            AutomationTool::ImportCandidateReleaseSelect => {
                let input: CandidateReleaseInput = from_value(args)?;
                to_value(self.select_candidate_release(input.candidate_key, input.link).await?)
            }
            AutomationTool::ImportCandidateFileTagsRead => {
                let input: CandidateKeyInput = from_value(args)?;
                to_value(self.read_candidate_file_tags(input.candidate_key).await?)
            }
            AutomationTool::ImportCandidateEditFieldSet => {
                let input: CandidateEditFieldInput = from_value(args)?;
                to_value(
                    self.set_candidate_edit_field(input.candidate_key, input.field, input.value)
                        .await?,
                )
            }
            AutomationTool::ImportCandidateLabelChange => {
                let input: CandidateLabelChangeInput = from_value(args)?;
                to_value(self.change_candidate_label(input.candidate_key, input.change).await?)
            }
            AutomationTool::ImportCandidateAlbumSet => {
                let input: CandidateAlbumInput = from_value(args)?;
                to_value(self.set_candidate_album(input.candidate_key, input.album_id).await?)
            }
            AutomationTool::ImportCandidateBarcodeChange => {
                let input: CandidateBarcodeChangeInput = from_value(args)?;
                to_value(self.change_candidate_barcode(input.candidate_key, input.change).await?)
            }
            AutomationTool::ImportCandidatePressingFactSet => {
                let input: CandidatePressingFactInput = from_value(args)?;
                to_value(self.set_candidate_pressing_fact(input.candidate_key, input.fact).await?)
            }
            AutomationTool::ImportCandidateCoverSet => {
                let input: CandidateCoverInput = from_value(args)?;
                to_value(self.set_candidate_cover(input.candidate_key, input.cover).await?)
            }
            AutomationTool::ImportStart => {
                let input: CandidateKeyInput = from_value(args)?;
                to_value(self.start_import(input.candidate_key).await?)
            }
            AutomationTool::ReleaseDetailGet => {
                let input: ReleaseIdInput = from_value(args)?;
                to_value(self.release_detail(input.release_id).await?)
            }
            AutomationTool::ReleaseExport => {
                let input: ReleaseExportInput = from_value(args)?;
                to_value(self.export_release(input.release_id, input.target_dir).await?)
            }
            AutomationTool::ReleaseStorageAction => {
                let input: ReleaseStorageActionInput = from_value(args)?;
                to_value(self.release_storage_action(input.release_id, input.action).await?)
            }
            AutomationTool::OutputStatus => {
                expect_no_args(args, tool.name())?;
                to_value(self.output_status().await?)
            }
            AutomationTool::ReleaseReidentify => {
                let input: ReleaseReidentifyInput = from_value(args)?;
                self.reidentify_release(input.release_id, input.pressing, input.album_id).await?;
                to_value(EmptyResponse {})
            }
            AutomationTool::ReleaseAlbumSet => {
                let input: ReleaseAlbumInput = from_value(args)?;
                self.set_release_album(input.release_id, input.album_id).await?;
                to_value(EmptyResponse {})
            }
            AutomationTool::ReleaseMetadataUpdate => {
                let input: ReleaseMetadataUpdateInput = from_value(args)?;
                self.update_release_metadata(input.release_id, input.edit).await?;
                to_value(EmptyResponse {})
            }
            AutomationTool::ReleasePressingFactSet => {
                let input: ReleasePressingFactInput = from_value(args)?;
                self.set_release_pressing_fact(input.release_id, input.fact).await?;
                to_value(EmptyResponse {})
            }
            AutomationTool::LibrarySearch => {
                let input: LibrarySearchInput = from_value(args)?;
                to_value(self.search_library(input.query).await?)
            }
        }
    }
}

fn release_not_found(release_id: &str) -> AutomationError {
    AutomationError::not_found(format!("release '{release_id}' not found"))
}

fn unknown_candidate(candidate_key: &str) -> AutomationError {
    AutomationError::not_found(format!("candidate '{candidate_key}' not found"))
}

#[cfg(test)]
#[path = "calls_tests.rs"]
mod tests;
