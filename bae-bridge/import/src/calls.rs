//! The calls Mac import's screens make on the open library: identification, the
//! pane's commands and the import list's grouping.

use bae_bridge_shared::{BridgeCoverSelection, BridgeError};

use crate::BridgeImport;

forward! {
    BridgeImport: save this => {
        /// Start re-identifying an existing library release. Extraction resolves
        /// the release's disc ID and artwork from the library. Events stream
        /// through the same identify channel — the UI consumes them by candidate
        /// key the same way it does for folder imports. Fails, starting
        /// nothing, when the sources to ask can't be read.
        ///
        /// A library release is not a scanned candidate, so core holds what
        /// its runs ask about for the session, from this first run until
        /// `end_release_identification`. Its events come under the key
        /// `bridge_reidentify_key` gives for the release.
        fn auto_identify_release(release_id: String) -> () {
            Ok(this.library.import().identify_release(release_id).await.map_err(bae_app_base::LibraryError::from)?)
        }

        /// Make one change to what a library release's session asks about, and
        /// identify it again from the changed choices.
        fn edit_release_lookup_choices(
            release_id: String,
            edit: crate::types::BridgeLookupChoiceEdit,
        ) -> () {
            Ok(this.library
                .import()
                .edit_release_lookup_choices(release_id, edit.into_core())
                .await.map_err(bae_app_base::LibraryError::from)?)
        }

        /// Submit a candidate's typed search: every configured provider is
        /// asked at once, and each answer lands on the candidate's runtime as
        /// it arrives. A search already running for this candidate is
        /// superseded. Clears the failure the pane states for its last
        /// command.
        fn start_candidate_search(
            candidate_key: Vec<u8>,
            query: crate::types::BridgeSearchQuery,
        ) -> () {
            Ok(this.library
                .import()
                .pane_start_candidate_search(candidate_key.into(), query.into_core())
                .await?)
        }

        /// Re-ask only the providers whose part of the search failed, keeping
        /// what the others found. Asks nothing when the candidate has no
        /// search, or none of its providers failed.
        fn retry_candidate_search(candidate_key: Vec<u8>) -> () {
            Ok(this.library
                .import()
                .retry_candidate_search(candidate_key.into())
                .await?)
        }

        /// Keep the candidate's own draft over what its lookup offered — none
        /// of the releases it found is the folder's, or it found none — a pane
        /// command that goes back to the draft.
        fn keep_candidate_draft(candidate_key: Vec<u8>) -> crate::types::BridgePaneOutcome {
            Ok(crate::types::BridgePaneOutcome::from_core(
                this.library.import().pane_keep_own_draft(&candidate_key.into()).await?,
            ))
        }

        /// Link the candidate to the album the pressings its lookup offers are
        /// of, its pressing unknown, taking what they agree on into its draft
        /// — a pane command that goes back to the draft.
        fn link_candidate_shared_album(candidate_key: Vec<u8>) -> crate::types::BridgePaneOutcome {
            Ok(crate::types::BridgePaneOutcome::from_core(
                this.library.import().pane_link_shared_album(&candidate_key.into()).await?,
            ))
        }

        /// Link the candidate to the release `link` names and read its draft
        /// from it, a pane command. The release's documents land before the
        /// link does, so the next value draws whole. Identification writes the
        /// same record itself when a verdict settles on exactly one match; this
        /// is the path for the choices only a person can make. A catalog
        /// release that fails to load, or whose every set of discs lists more
        /// tracks than the folder holds, comes back as the error, for its own
        /// row to say. When the app shows the pick, core writes each network read
        /// the pick waits on to `apply`'s row while the read runs.
        fn select_candidate_release(
            candidate_key: Vec<u8>,
            link: bae_bridge_shared::BridgePressingLink,
            apply: Option<std::sync::Arc<bae_bridge_shared::BridgeCatalogApply>>,
        ) -> crate::types::BridgePaneOutcome {
            Ok(crate::types::BridgePaneOutcome::from_core(
                this.library
                    .import()
                    .pane_select_release(
                        candidate_key.into(),
                        link.into_core(),
                        bae_bridge_shared::catalog_apply_steps(apply.as_deref()),
                    )
                    .await?,
            ))
        }

        /// Read the candidate's draft from its files' own tags, a pane command.
        /// The release link stays as it is.
        fn read_candidate_file_tags(candidate_key: Vec<u8>) -> crate::types::BridgePaneOutcome {
            Ok(crate::types::BridgePaneOutcome::from_core(
                this.library.import().pane_read_file_tags(candidate_key.into()).await?,
            ))
        }

        /// Unlink the candidate from its release, a pane command. The draft
        /// stays as it is.
        fn unlink_candidate_release(candidate_key: Vec<u8>) -> crate::types::BridgePaneOutcome {
            Ok(crate::types::BridgePaneOutcome::from_core(
                this.library.import().pane_unlink_release(&candidate_key.into()).await?,
            ))
        }

        /// Clear the candidate's draft metadata and source without changing any
        /// physical file or track decisions.
        fn clear_candidate_metadata(candidate_key: Vec<u8>) -> u64 {
            Ok(this.library
                .import()
                .clear_candidate_metadata(candidate_key.into())
                .await?)
        }

        /// Take in a folder someone chose to import: watch it, or read again
        /// the watched folder that already covers it. The folder's releases
        /// appear in the import list as its read finds them.
        fn add_watched_folder(path: Vec<u8>) -> () {
            this.library
                .import()
                .add_watched_folder(bae_bridge_shared::from_app::path(path)?)
                .await
                .map_err(BridgeError::from)
        }

        /// Identify a folder candidate again, over what the candidate says its
        /// lookup asks about and the sources the library asks now. A run reads
        /// its inputs once, at its start, so this puts the candidate on the
        /// queue as a person's request, over whatever is going for it and any
        /// stored answer. Fails, queueing nothing, when that cannot be written
        /// or an import has claimed the candidate.
        ///
        /// Re-asking the providers that failed is the same command: every
        /// lookup goes out again, and the response cache answers the ones that
        /// had already succeeded.
        ///
        /// A library release being re-identified has no candidate row to read
        /// those inputs from, so its sheet starts its runs with
        /// `auto_identify_release` instead.
        fn rerun_identify_for_candidate(candidate_key: Vec<u8>) -> () {
            this.library
                .identification()
                .rerun_identify(candidate_key.into())
                .await
                .map_err(BridgeError::from)
        }

        /// Take every candidate off the identification queue.
        fn cancel_all_identification() -> () {
            this.library
                .identification()
                .cancel_all()
                .await
                .map_err(BridgeError::from)
        }

        /// Cancel every import that has not begun writing its release. When
        /// this fails, each of them goes on.
        fn cancel_all_imports() -> () {
            this.library.import().cancel_all_imports().await.map_err(BridgeError::from)
        }

        /// Stop identifying one candidate — take it off the identification
        /// queue, ending its run if one started — storing nothing, and go back
        /// to the draft.
        fn cancel_candidate_identification(candidate_key: Vec<u8>) -> () {
            Ok(this.library
                .identification()
                .pane_cancel_identification(&candidate_key.into())
                .await?)
        }

        fn remove_watched_folder(path: Vec<u8>) -> () {
            this.library
                .import()
                .remove_watched_folder(bae_bridge_shared::from_app::path(path)?)
                .await
                .map_err(BridgeError::from)
        }

        fn refresh_watched_folder(path: Vec<u8>) -> () {
            this.library
                .import()
                .refresh_watched_folder(bae_bridge_shared::from_app::path(path)?)
                .await
                .map_err(BridgeError::from)
        }

        /// Associate one FILE reference in a candidate's track sheet with audio,
        /// or clear that reference with `audio_file_id: None`.
        ///
        /// Clearing leaves that reference unassigned; it does not restore what
        /// the scan proposed. `audio_file_id` must be one that the mapping's
        /// options offer for the reference: this call returns an error for any
        /// other file, so the commit never sees it.
        ///
        /// Persists the decision and clears the candidate's stored identify
        /// verdict, because a bound sheet is a different disc. The candidate
        /// subscription carries the new roles to the import view.
        fn set_sheet_binding(
            candidate_key: Vec<u8>,
            sheet_file_id: String,
            file_reference: String,
            audio_file_id: Option<String>,
        ) -> () {
            Ok(this.library
                .import()
                .set_sheet_binding(candidate_key.into(), sheet_file_id, file_reference, audio_file_id)
                .await?)
        }

        /// Put one of a candidate's track sheets on a side or disc of the
        /// release, one of the sheet's `side_choices`, or take it out of the
        /// tracklist with `BridgeSheetPlace::Ignored`.
        ///
        /// Cue filenames are arbitrary — `CD1.cue` may hold disc two — so the
        /// place is the truth about which cue is which side or disc, and no UI
        /// reads it off a name.
        ///
        /// Persists the decision and clears the candidate's stored identify
        /// verdict, because a moved or ignored sheet is a different tracklist.
        /// The candidate subscription carries it to the import view.
        fn set_sheet_place(
            candidate_key: Vec<u8>,
            sheet_file_id: String,
            place: bae_bridge_shared::BridgeSheetPlace,
        ) -> () {
            Ok(this.library
                .import()
                .set_sheet_place(candidate_key.into(), sheet_file_id, place.into_core())
                .await?)
        }

        /// Commit a candidate from what it stores, to where the stored storage
        /// choice says, a pane command.
        fn start_import(candidate_key: Vec<u8>) -> crate::types::BridgePaneOutcome {
            Ok(crate::types::BridgePaneOutcome::from_core(
                this.library.import().pane_start_import(&candidate_key.into()).await?,
            ))
        }

        /// Record the cover the user chose for a candidate. Nothing comes back:
        /// the per-candidate subscription delivers the pane's next value.
        fn set_candidate_cover(candidate_key: Vec<u8>, cover: BridgeCoverSelection) -> () {
            Ok(this.library
                .import()
                .set_candidate_cover(&candidate_key.into(), cover.into_core())
                .await?)
        }

        /// Record what the person picked for the album a candidate files
        /// under: a library album, a new one, or the album its records name.
        fn set_candidate_album(candidate_key: Vec<u8>, pick: bae_bridge_shared::BridgeAlbumPick) -> () {
            Ok(this.library
                .import()
                .set_candidate_album(&candidate_key.into(), pick.into_core())
                .await?)
        }

        /// Show identification's results for the candidate: its stored verdict
        /// as it stood, picked row and all, when there is one, and a run
        /// started when there is none.
        fn identify_automatically(candidate_key: Vec<u8>) -> () {
            Ok(this.library
                .identification()
                .pane_identify_automatically(candidate_key.into())
                .await?)
        }

        /// Fetch again the cover of the candidate's pick, whose fetch failed,
        /// a pane command. The verdict, the link and the draft stay as they
        /// are.
        fn retry_candidate_cover(candidate_key: Vec<u8>) -> crate::types::BridgePaneOutcome {
            Ok(crate::types::BridgePaneOutcome::from_core(
                this.library
                    .identification()
                    .pane_retry_cover(candidate_key.into())
                    .await?,
            ))
        }

        /// End a library release's re-identify session: stop its
        /// identification and forget what it asked about.
        fn end_release_identification(release_id: String) -> () {
            Ok(this.library
                .import()
                .end_release_identification(&release_id)
                .await?)
        }

        /// Make one change to what a candidate's identification asks about,
        /// to the choices core holds for it, and start the run that reads them
        /// when what it looks up changed, a pane command. A run already going
        /// for this candidate is superseded.
        fn edit_candidate_lookup_choices(
            candidate_key: Vec<u8>,
            edit: crate::types::BridgeLookupChoiceEdit,
        ) -> crate::types::BridgePaneOutcome {
            Ok(crate::types::BridgePaneOutcome::from_core(
                this.library
                    .identification()
                    .pane_edit_lookup_choices(candidate_key.into(), edit.into_core())
                    .await?,
            ))
        }

        /// Record one album-level field of the candidate's metadata form as the
        /// user left it.
        fn set_candidate_edit_field(
            candidate_key: Vec<u8>,
            field: bae_bridge_shared::BridgeCandidateEditField,
            value: String,
        ) -> () {
            Ok(this.library
                .import()
                .set_candidate_edit_field(
                    &candidate_key.into(),
                    bae_import::DraftFieldEdit::Text {
                        field: field.into_core(),
                        value,
                    },
                )
                .await?)
        }

        /// Make `changes` to the candidate's label rows, in order, as core
        /// has the rows then.
        fn change_candidate_labels(
            candidate_key: Vec<u8>,
            changes: Vec<bae_bridge_shared::BridgeLabelChange>,
        ) -> () {
            Ok(this.library
                .import()
                .set_candidate_edit_field(
                    &candidate_key.into(),
                    bae_import::DraftFieldEdit::Pressing(bae_import::PressingChange::Labels(
                        changes
                            .into_iter()
                            .map(bae_bridge_shared::BridgeLabelChange::into_core)
                            .collect())),
                )
                .await?)
        }

        /// Make `changes` to the candidate's barcode rows, in order, as core
        /// has the rows then.
        fn change_candidate_barcodes(
            candidate_key: Vec<u8>,
            changes: Vec<bae_bridge_shared::BridgeBarcodeChange>,
        ) -> () {
            Ok(this.library
                .import()
                .set_candidate_edit_field(
                    &candidate_key.into(),
                    bae_import::DraftFieldEdit::Pressing(bae_import::PressingChange::Barcodes(
                        changes
                            .into_iter()
                            .map(bae_bridge_shared::BridgeBarcodeChange::into_core)
                            .collect())),
                )
                .await?)
        }

        /// Record one choice of what the candidate's pressing is.
        fn set_candidate_pressing_fact(
            candidate_key: Vec<u8>,
            fact: bae_bridge_shared::BridgePressingFactEdit,
        ) -> () {
            Ok(this.library
                .import()
                .set_candidate_edit_field(
                    &candidate_key.into(),
                    bae_import::DraftFieldEdit::Pressing(bae_import::PressingChange::Fact(fact.into_core())),
                )
                .await?)
        }

        /// Make `change` to one mapping-table row, which played `file` where
        /// the person saw it.
        fn change_candidate_track(
            candidate_key: Vec<u8>,
            track_id: String,
            file: Option<bae_bridge_shared::BridgeAudioFile>,
            change: bae_bridge_shared::BridgeTrackChange,
        ) -> () {
            Ok(this.library
                .import()
                .change_candidate_track(
                    &candidate_key.into(),
                    track_id,
                    file.map(bae_bridge_shared::BridgeAudioFile::into_core),
                    change.into_core(),
                )
                .await?)
        }

        /// Set the same artist assignments on every named mapping-table row.
        fn set_candidate_track_people(
            candidate_key: Vec<u8>,
            track_ids: Vec<String>,
            assignments: bae_bridge_shared::BridgeTrackPersonAssignments,
        ) -> () {
            Ok(this.library
                .import()
                .set_candidate_track_people(
                    &candidate_key.into(),
                    track_ids,
                    assignments.into_core(),
                )
                .await?)
        }

        /// Make `edit` to the candidate's ordered album-artist choices.
        /// Existing artists are carried by library ID; new artists carry their
        /// explicit metadata.
        fn edit_candidate_album_people(
            candidate_key: Vec<u8>,
            edit: bae_bridge_shared::BridgeCreditsEdit,
        ) -> () {
            Ok(this.library
                .import()
                .edit_candidate_album_people(&candidate_key.into(), edit.into_core())
                .await?)
        }

        /// Fetch what the catalogs the candidate links to offer its cover
        /// picker and store it in place of the last fetch's. `cover_gallery`
        /// reads it.
        fn refresh_candidate_covers(candidate_key: Vec<u8>) -> () {
            this.library
                .import()
                .refresh_candidate_covers(&candidate_key.into())
                .await
                .map_err(BridgeError::from)
        }

        /// Fetch what the catalogs offer the library release's cover picker
        /// and store it in place of the last fetch's. `cover_gallery` reads it.
        fn refresh_release_covers(release_id: String) -> () {
            this.library
                .import()
                .refresh_release_covers(&release_id)
                .await
                .map_err(BridgeError::from)
        }

    /// Read every release below the folder `key` names as one — a group
    /// header's "Combine as one release" — and answer with its key.
    fn combine_folder(key: crate::types::BridgeFolderReleaseDecisionKey) -> Vec<u8> {
        Ok(this.library
            .import()
            .combine_folder(key.into_core()?)
            .await
            .map_err(BridgeError::from)?
            .into())
    }

    /// Read the release at `key` as the folders it is made of — a broken
    /// combined row's "Keep as separate releases", which selects nothing.
    fn separate_candidate(key: Vec<u8>) -> () {
        this.library
            .import()
            .separate_candidate(&key.into())
            .await
            .map(|_| ())
            .map_err(BridgeError::from)
    }
    }
}

forward! {
    BridgeImport: read this => {
        /// The bytes of one of an import candidate's pictures for `slot`: a
        /// copy at the smallest step (192, 384, 768 or 1536 px on the longer
        /// side) that covers the slot. Core reads the file once, in chunks, off the app's
        /// threads, keeps the copy with its candidate, and stops reading when
        /// every call for the picture is dropped. `turn` says how soon the
        /// call wants the picture, and the app may change it while the call
        /// runs.
        fn picture(
            source: bae_bridge_shared::BridgeCoverImageSource,
            slot: bae_bridge_shared::BridgePictureSlot,
            turn: std::sync::Arc<bae_bridge_shared::BridgePictureTurnSignal>,
        ) -> Vec<u8> {
            this.library
                .import()
                .read_picture(source.into_picture()?, slot.into_core(), turn.watched())
                .await
                .map_err(BridgeError::from)
        }

        /// The text of a candidate's document (a log, a text file, a track
        /// sheet) named by its file id, decoded from the encoding it was
        /// written in.
        fn read_candidate_document(candidate_key: Vec<u8>, file_id: String) -> String {
            Ok(this.library
                .import()
                .read_candidate_document(&candidate_key.into(), &file_id)
                .await?)
        }

        /// Bytes of provider art — art from Cover Art Archive or Discogs that
        /// isn't in the library yet, so there is no image ref to read it by — for
        /// `slot`. Core reads the copy that slot needs. Core
        /// owns the network: this is the only image fetch that leaves the
        /// device, and its byte cache is core's.
        ///
        /// `None` when the source serves no image at that address: cover addresses
        /// are derived from a release's ids, so an offered one can turn out to hold
        /// nothing. That is the slot having no image, not a failed load.
        fn fetch_remote_image_bytes(
            image: bae_bridge_shared::BridgeRemoteImageSet,
            slot: bae_bridge_shared::BridgePictureSlot,
        ) -> Option<Vec<u8>> {
            this.library
                .import()
                .fetch_remote_image_bytes(image.into_core(), Some(slot.into_core()))
                .await
                .map(|image| image.map(|image| image.bytes))
                .map_err(BridgeError::from)
        }

    /// The folders the release at `key` is read from, as coven's bytes for
    /// each path.
    fn candidate_source_folders(key: Vec<u8>) -> Vec<Vec<u8>> {
        Ok(this.library
            .import()
            .candidate_source_folders(&key.into())
            .await
            .map_err(BridgeError::from)?
            .iter()
            .map(|folder| coven::path_bytes(folder))
            .collect())
    }
    }
}
