use super::*;

/// How an import was asked for, which decides whether a running
/// identification refuses it.
#[derive(Clone, Copy)]
enum ImportRequest {
    /// This candidate itself, by a person; the claim ends whatever
    /// identification it had.
    Candidate,
    /// The answer of this candidate's identification, now stored; refused while
    /// the candidate is being identified again, which was asked since.
    Identified,
    /// One row of a bulk import of a selection; refused while the row is being
    /// identified.
    Selection,
}

/// What asking to import a candidate did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ImportStart {
    /// The import is queued under this id.
    Queued { import_id: String },
    /// The draft is still being read from the release the candidate's run
    /// picked unattended, or the cover of the pick is still being fetched. Nothing is
    /// queued yet: the candidate imports once the pick is stored and its
    /// fetch has ended, and not at all if no pick is stored or the person
    /// decides otherwise meanwhile.
    WhenPickReady,
}

impl ImportStart {
    /// The queued import's id, for a test that asked while nothing was being
    /// read.
    #[cfg(any(test, feature = "test-utils"))]
    pub fn expect_queued(self) -> String {
        match self {
            Self::Queued { import_id } => import_id,
            Self::WhenPickReady => panic!("the import waits for a pick"),
        }
    }
}

impl ImportServiceHandle {
    /// Queue an import of the candidate as stored, ending its identification
    /// — unless that identification is drafting the release it picked
    /// unattended, or the cover of its pick is being fetched, which the import
    /// then waits for.
    pub async fn start_import(
        &self,
        candidate_key: &crate::CandidateKey,
    ) -> Result<ImportStart, crate::ImportError> {
        let this = self.clone();
        let candidate_key = candidate_key.clone();
        self.committed(async move {
            this.start_import_write(&candidate_key, ImportRequest::Candidate).await
        })
        .await
    }

    /// [`Self::start_import`] for one row of a bulk import, refused while that
    /// row is being identified, other than reading the release its run
    /// picked unattended.
    pub async fn import_selected(
        &self,
        candidate_key: &crate::CandidateKey,
    ) -> Result<ImportStart, crate::ImportError> {
        let this = self.clone();
        let candidate_key = candidate_key.clone();
        self.committed(async move {
            this.start_import_write(&candidate_key, ImportRequest::Selection).await
        })
        .await
    }

    /// [`Self::start_import`] for a candidate an identification run just
    /// settled as auto-importable. Nobody sees a refusal, so it is recorded as
    /// the candidate's failed import, and one that is a bug is reported as
    /// one.
    pub(crate) async fn import_identified(
        &self,
        candidate_key: &crate::CandidateKey,
    ) -> Result<ImportStart, crate::ImportError> {
        let this = self.clone();
        let candidate_key = candidate_key.clone();
        self.committed(async move {
            let started = this.start_import_write(&candidate_key, ImportRequest::Identified).await;
            if let Err(error) = &started {
                this.refused_automatic_start(&candidate_key, error).await;
            }
            started
        })
        .await
    }

    /// Record why the import of `candidate_key`, which identification just
    /// settled as auto-importable, did not start, unless nothing failed for
    /// the candidate: another import owns it, it is being identified again, its
    /// files are already in the library, or the library is closing. One that is
    /// a bug is reported as one.
    pub(crate) async fn refused_automatic_start(
        &self,
        candidate_key: &crate::CandidateKey,
        error: &crate::ImportError,
    ) {
        match error {
            // Another import owns the candidate and reports how it went.
            crate::ImportError::CandidateImportInProgress => {}
            // A request made since decides what becomes of the candidate.
            crate::ImportError::CandidateBeingIdentified => {}
            // The files are in the library: that is the Done candidate's
            // own state, not a failed import.
            crate::ImportError::FilesAlreadyImported { .. } => {}
            // The library is closing: nothing failed for the candidate.
            crate::ImportError::Stopped => {}
            error => {
                if matches!(
                    error,
                    crate::ImportError::Internal { .. } | crate::ImportError::Database(_)
                ) {
                    self.services.diagnostics.report_failure_as(
                        "Start an automatic import",
                        error,
                        &format_args!(
                            "{candidate_key}: {}",
                            bae_util::error_text::CauseChain(error)
                        ),
                    );
                }
                self.record_failed_start(candidate_key, error).await
            }
        }
    }

    /// Record a refused start as `candidate_key`'s failed import. No caller
    /// waits to hear how that went, so a read or write that fails is a bug,
    /// reported with the refusal it was recording; a write refused because the
    /// candidate changed is not.
    async fn record_failed_start(
        &self,
        candidate_key: &crate::CandidateKey,
        error: &crate::ImportError,
    ) {
        let candidate = match self.get_release_candidate(candidate_key).await {
            Ok(Some(candidate)) => candidate,
            Ok(None) => {
                warn!("{candidate_key} is gone; its refused import has no row to show on");
                return;
            }
            Err(read) => {
                self.services.diagnostics.report_failure_as(
                    "Read a candidate to record its refused import",
                    &read,
                    &format_args!("bae refused to import {candidate_key}: {error}. Reading the candidate failed: {}", bae_util::error_text::CauseChain(&read)),
                );
                return;
            }
        };
        self.record_failed_start_of(&candidate, candidate_key, error).await;
    }

    /// [`Self::record_failed_start`] for `candidate` as it was read. The
    /// candidate may have changed since: its state left, or its files moved
    /// past the revision read; that refusal is logged, not reported as a bug.
    pub(super) async fn record_failed_start_of(
        &self,
        candidate: &crate::folder_scanner::FolderCandidate,
        candidate_key: &crate::CandidateKey,
        error: &crate::ImportError,
    ) {
        let failure =
            crate::ImportFailure::of(error, bae_store::utc_now(self.services.clock.as_ref()));
        match self
            .services
            .tables
            .save_import_candidate_failure(
                &candidate.files.content_hash(),
                candidate.file_edit_revision,
                &failure,
            )
            .await
        {
            Ok(()) => {}
            // The candidate changed meanwhile: an expected refusal, with no
            // failure to record on it.
            Err(crate::ImportError::CandidateState(refusal)) => warn!(
                "{candidate_key} changed meanwhile; its refused import ({error}) has no failure to record: {refusal}"
            ),
            Err(write) => self.services.diagnostics.report_failure_as(
                "Record a refused import",
                &write,
                &format_args!("bae refused to import {candidate_key}: {error}. Recording that failure failed: {}", bae_util::error_text::CauseChain(&write)),
            ),
        }
    }

    /// Where an import that starts now puts its files. A computer that keeps the
    /// library has one place for them, whatever the stored choice says; a library
    /// with no storage has this device alone.
    async fn destination(&self) -> Result<bae_preferences::ImportDestination, bae_store::DbError> {
        let store = &self.services.store;
        if bae_store::network::library_keeper(store).await?.is_this_computer() {
            return Ok(bae_preferences::ImportDestination::ThisDevice);
        }
        let chosen = bae_preferences::preferences(store).await?.import_destination;
        Ok(chosen.with_storage(store.storage_config().await?.is_some()))
    }

    async fn start_import_write(
        &self,
        candidate_key: &crate::CandidateKey,
        request: ImportRequest,
    ) -> Result<ImportStart, crate::ImportError> {
        let commit = self.services.folder_state_commit.lock("start an import").await;
        // Refused for every request kind: an import owns it, or this device
        // already imported its files, and one folder hash is one release here.
        let candidate = self.editable_candidate(candidate_key).await?.candidate;
        // Asked under the lock the verdict write ends its answer under, so the
        // ask is on the answer that write carries out, or the write has ended
        // it and what follows imports the stored pick. Every request kind
        // waits: the read is not cancelled, and the draft it replaces is not
        // imported.
        if self.runtime.ask_import_once_stored(candidate_key).await? {
            info!("{candidate_key} imports once the release its run picked is read and stored");
            return Ok(ImportStart::WhenPickReady);
        }
        let content_hash = candidate.files.content_hash();
        // Asked under the lock the end of a cover's fetch is written under, so
        // the fetch carries the ask out, or has ended and the draft imports as
        // it stands.
        let refuse_identifying = match request {
            ImportRequest::Candidate => false,
            ImportRequest::Identified | ImportRequest::Selection => true,
        };
        if self
            .asked_import_after_pick_cover(&content_hash, candidate_key, refuse_identifying)
            .await?
        {
            info!("{candidate_key} imports once the cover of its pick is fetched");
            return Ok(ImportStart::WhenPickReady);
        }
        let preparation =
            crate::tables::preparations::stored_preparation(&self.services.tables, &content_hash)
                .await?
                .filter(|preparation| {
                    preparation.file_edits.is_at_revision(candidate.file_edit_revision)
                })
                .ok_or_else(|| crate::ImportError::Internal {
                    detail: format!(
                        "{candidate_key} has no complete preparation for its current files"
                    ),
                })?;
        // Every import writes the pictures the audio's tags embed, so every
        // import needs the reading its scan stored.
        let file_tag_snapshot = {
            let Some(stored) =
                self.services.tables.load_candidate_file_tag_snapshot(candidate_key).await?
            else {
                return Err(crate::ImportError::Internal {
                    detail: format!("{candidate_key} is not an actionable folder candidate"),
                });
            };
            let crate::tables::DbCandidateFileTagSnapshot { entry, snapshot } = stored;
            let snapshot_candidate = entry.candidate;
            if snapshot_candidate.files.content_hash() != content_hash
                || snapshot_candidate.file_edit_revision != candidate.file_edit_revision
            {
                return Err(crate::ImportError::FileTags {
                    detail: format!(
                        "{candidate_key} changed after its file tags were read; open it again"
                    ),
                });
            }
            let Some(snapshot) = snapshot else {
                return Err(crate::ImportError::FileTags {
                    detail: format!(
                        "{candidate_key}'s file tags have not been read; open it again"
                    ),
                });
            };
            snapshot
        };
        let import_id = self.services.ids.new_id().to_string();
        let expectation = crate::tables::ImportExpectation {
            candidate: crate::CandidateAsRead {
                content_hash: content_hash.clone(),
                file_edit_revision: candidate.file_edit_revision,
                metadata_revision: preparation.metadata_revision,
            },
            file_tag_snapshot,
        };
        let command = ImportCommand {
            import_id: import_id.clone(),
            candidate_key: candidate_key.clone(),
            source: candidate.source(),
            #[cfg(any(test, feature = "test-utils"))]
            selected_cover: None,
            destination: self.destination().await?,
            #[cfg(any(test, feature = "test-utils"))]
            pick: None,
            #[cfg(any(test, feature = "test-utils"))]
            read_file_tags: false,
            #[cfg(any(test, feature = "test-utils"))]
            user_edit: None,
        };

        // The claim reads the candidate's entry and standing in its own
        // write, so no second import can claim these files. The lock, held
        // since before the preparation was read, keeps a pane edit from
        // changing it before the claim. Once claimed, the candidate is not
        // identification's to answer: the claim ends its run in the same
        // write, and its work stops.
        self.runtime
            .claim_scanned_for_import(
                candidate_key,
                &crate::CandidateFiles::of(&candidate),
                &import_id,
                refuse_identifying,
            )
            .await?;
        self.identify.cancel(candidate_key);
        self.extraction.cancel(candidate_key);
        drop(commit);
        self.send_claimed_command(command, expectation).await?;
        Ok(ImportStart::Queued { import_id })
    }

    /// Store `command`'s folder as a scanned candidate carrying the command's
    /// metadata and cover, then queue its import and return the import ID.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn send_command(
        &self,
        mut command: ImportCommand,
    ) -> Result<String, crate::ImportError> {
        let crate::release_candidate::CandidateSource { path: folder, scope, .. } =
            command.source.clone();
        let categorized = {
            let folder = folder.clone();
            self.services
                .diagnostics
                .blocking("collect a test candidate's files", move || {
                    crate::folder_scanner::collect_release_candidate_files_with_scope(
                        &folder,
                        scope,
                        &crate::folder_scanner::StoredCandidateEdits::none(),
                    )
                })
                .await??
        };
        let watched_folder = crate::watched_path::canonical_absolute_root(&folder)?;
        let candidate_key = crate::CandidateKey::folder(&watched_folder);
        let candidate_name =
            coven::path_text(std::path::Path::new(folder.file_name().ok_or_else(|| {
                crate::ImportError::Internal {
                    detail: format!(
                        "test import folder has no directory name: {}",
                        coven::path_text(&folder)
                    ),
                }
            })?));
        self.services.tables.add_watched_import_folder(&watched_folder).await?;
        let volume = crate::volume::volume_kind(&watched_folder, &self.services.diagnostics).await;
        let generation = self.services.tables.begin_folder_scan(&watched_folder, volume).await?;
        let candidate = crate::folder_scanner::FolderCandidate {
            path: watched_folder.clone(),
            file_root: watched_folder.clone(),
            name: candidate_name,
            files: categorized.clone(),
            watched_folder_path: watched_folder.clone(),
            scope,
            file_edit_revision: 0,
            relative_folder: crate::RelativeFolder::root(),
            grouping: None,
        };
        let item = crate::folder_scanner::ScanItem::Valid(candidate.clone());
        let seed = crate::scan_passes::scan_item_seed(
            &self.services.tables,
            &self.services.diagnostics,
            &item,
            Arc::new(crate::folder_scanner::FileReads::new(
                self.services.file_tags.clone(),
                self.services.files.clone(),
                crate::left_out::FolderInputs::new(self.services.diagnostics.clone(), None),
            )),
            &std::collections::HashSet::new(),
        )
        .await?;
        if self
            .services
            .tables
            .save_folder_scan_items(
                &watched_folder,
                generation,
                vec![crate::tables::FolderEntryToWrite::Release(crate::tables::ScanItemToWrite {
                    item,
                    seed,
                    folder_date: None,
                })],
                crate::tables::FoundReleases::Leave,
            )
            .await?
            .is_none()
        {
            return Err(crate::ImportError::Internal {
                detail: format!("test import scan for {candidate_key} was superseded"),
            });
        }
        if self
            .services
            .tables
            .finish_folder_scan(&watched_folder, generation, None)
            .await?
            .is_none()
        {
            return Err(crate::ImportError::Internal {
                detail: format!("test import scan for {candidate_key} was superseded"),
            });
        }
        command.candidate_key = candidate_key;
        let content_hash = categorized.content_hash();
        if let Some(link) = command.pick.clone() {
            // Boxed, as `committed` boxes a pane's pick: unboxed, the async
            // functions above it overflow a test thread's stack.
            Box::pin(self.pick_candidate_release_write(
                command.candidate_key.clone(),
                link,
                &crate::CatalogApplySteps::unread(),
            ))
            .await?;
        }
        if command.read_file_tags {
            self.read_candidate_file_tags_write(command.candidate_key.clone()).await?;
        }
        if let Some(edit) = command.user_edit.clone() {
            let preparation = crate::tables::preparations::stored_preparation(
                &self.services.tables,
                &content_hash,
            )
            .await?
            .ok_or_else(|| crate::ImportError::Internal {
                detail: "test import has no candidate state".into(),
            })?;
            let draft = crate::pane::edit_over_audio(
                crate::RawReleaseEdit::from_user_edit(edit, "test-import-track"),
                &preparation.metadata.draft,
            )?;
            self.services
                .tables
                .apply_source(
                    &crate::CandidateAsRead {
                        content_hash: content_hash.clone(),
                        file_edit_revision: candidate.file_edit_revision,
                        metadata_revision: preparation.metadata_revision,
                    },
                    &command.candidate_key,
                    &crate::CandidateMetadataDraft {
                        draft,
                        // An edit of the draft the command applied, which
                        // stays read from where it was; with none applied,
                        // the draft is typed in, read from nowhere.
                        provenance: preparation
                            .metadata
                            .provenance
                            .filter(|_| command.pick.is_some() || command.read_file_tags),
                        cover: preparation.metadata.cover,
                    },
                    self.services.ids.as_ref(),
                )
                .await?;
        }
        if let Some(cover) = command.selected_cover.clone() {
            self.set_candidate_cover(&command.candidate_key, cover).await?;
        }
        let metadata_revision = self
            .services
            .tables
            .load_import_candidate_state(&content_hash)
            .await?
            .ok_or_else(|| crate::ImportError::Internal {
                detail: "test import has no candidate state".into(),
            })?
            .metadata_revision;
        let file_tag_snapshot = self
            .services
            .tables
            .load_candidate_file_tag_snapshot(&command.candidate_key)
            .await?
            .and_then(|stored| stored.snapshot)
            .ok_or_else(|| crate::ImportError::FileTags {
                detail: "test import has no prepared file-tag snapshot".into(),
            })?;
        let expectation = crate::tables::ImportExpectation {
            candidate: crate::CandidateAsRead {
                content_hash,
                file_edit_revision: candidate.file_edit_revision,
                metadata_revision,
            },
            file_tag_snapshot,
        };
        self.send_command_with_expectation(command, expectation).await
    }

    /// Claim the candidate under the folder-state commit lock, so an
    /// identification verdict for it either landed first or is refused, then
    /// queue the import.
    #[cfg(any(test, feature = "test-utils"))]
    async fn send_command_with_expectation(
        &self,
        command: ImportCommand,
        expectation: crate::tables::ImportExpectation,
    ) -> Result<String, crate::ImportError> {
        let import_id = command.import_id.clone();
        let candidate_key = command.candidate_key.clone();
        let commit = self.services.folder_state_commit.lock("queue a test import").await;
        self.runtime.claim_for_import(&candidate_key, &import_id, false).await?;
        drop(commit);
        self.send_claimed_command(command, expectation).await?;
        Ok(import_id)
    }

    /// Queue `command`'s import. A command the worker cannot take releases its
    /// claim, so no candidate is left owned by an import that does not exist.
    async fn send_claimed_command(
        &self,
        command: ImportCommand,
        expectation: crate::tables::ImportExpectation,
    ) -> Result<(), crate::ImportError> {
        let candidate_key = command.candidate_key.clone();
        let import_id = command.import_id.clone();
        self.services.import_cancels.register(&candidate_key, &import_id);
        let message = crate::service::ImportWorkerMessage::Import { command, expectation };
        if let Err(ended) = self.worker.send(message) {
            self.services.import_cancels.forget(&candidate_key, &import_id);
            self.release_import_claim(&candidate_key, &import_id).await?;
            return Err(ended.end.into());
        }
        Ok(())
    }

    async fn release_import_claim(
        &self,
        candidate_key: &crate::CandidateKey,
        import_id: &str,
    ) -> Result<(), crate::ImportError> {
        let _commit = self.services.folder_state_commit.lock("release an import claim").await;
        self.runtime.move_import(candidate_key, import_id, None).await
    }

    /// Claim a candidate the way committing an import does, for a test with no
    /// worker behind it.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn claim_candidate_for_import_for_test(
        &self,
        candidate_key: &crate::CandidateKey,
        import_id: &str,
    ) {
        self.claim_candidate_for_import(candidate_key, import_id).await;
    }

    /// End an import's claim on a candidate the way the import's own ending
    /// does, for a test with no worker behind it.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn end_candidate_import_for_test(
        &self,
        candidate_key: &crate::CandidateKey,
        import_id: &str,
    ) {
        self.runtime
            .move_import(candidate_key, import_id, None)
            .await
            .expect("a test ends the claim it made");
    }

    /// Move an import's claim the way the worker's steps do, for a test with
    /// no worker behind it.
    #[cfg(any(test, feature = "test-utils"))]
    pub async fn move_candidate_import_for_test(
        &self,
        candidate_key: &crate::CandidateKey,
        import_id: &str,
        step: crate::ImportStep,
    ) {
        self.runtime
            .move_import(candidate_key, import_id, Some(step))
            .await
            .expect("a test moves the claim it made");
    }

    /// Claim `candidate_key` for the test import `import_id`, under the lock
    /// [`Self::save_candidate_verdict_if_current`] holds across its check and
    /// write, so no verdict is stored for a claimed candidate.
    #[cfg(any(test, feature = "test-utils"))]
    pub(crate) async fn claim_candidate_for_import(
        &self,
        candidate_key: &crate::CandidateKey,
        import_id: &str,
    ) {
        let _commit = self.services.folder_state_commit.lock("claim a candidate for a test").await;
        self.runtime
            .claim_for_import(candidate_key, import_id, false)
            .await
            .expect("a test claims a candidate no import owns");
    }
}

#[cfg(test)]
#[path = "import_stored_link_tests.rs"]
mod stored_link_tests;
#[cfg(test)]
#[path = "import_tests.rs"]
mod tests;
