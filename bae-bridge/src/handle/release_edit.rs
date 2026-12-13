use super::*;

/// The form a library release's editor holds: what the editor opened on, the
/// form with each change the person made, the catalog release the person
/// applied and the album they picked. The app holds it and core keeps none:
/// each change returns a new form, the editor draws the form's values
/// ([`Self::edit`]), each of the editor's part subscriptions reads the form
/// the app sets on it, and a save writes the form the app sends.
#[derive(uniffi::Object)]
pub struct BridgeReleaseEditForm {
    inner: bae_import::ReleaseEditForm,
}

impl BridgeReleaseEditForm {
    fn of(inner: bae_import::ReleaseEditForm) -> std::sync::Arc<Self> {
        std::sync::Arc::new(Self { inner })
    }

    /// The form as core reads and saves it.
    pub(crate) fn core(&self) -> &bae_import::ReleaseEditForm {
        &self.inner
    }

    /// This form with `change` made to a copy of it.
    fn changing(
        &self,
        change: impl FnOnce(&mut bae_import::ReleaseEditForm),
    ) -> std::sync::Arc<Self> {
        let mut inner = self.inner.clone();
        change(&mut inner);
        Self::of(inner)
    }
}

#[uniffi::export]
impl BridgeReleaseEditForm {
    /// The release the form edits.
    pub fn release_id(&self) -> String {
        self.inner.release_id.clone()
    }

    /// Whether a save of the form would write anything the editor did not
    /// open on.
    pub fn changed(&self) -> bool {
        self.inner.changed()
    }

    /// Why the form can't be saved, when it can't.
    pub fn invalid(&self) -> Option<bae_bridge_shared::BridgeValidationReason> {
        self.inner.edit.shape().err().map(bae_bridge_shared::BridgeValidationReason::from_core)
    }

    /// The media and Discogs details the form's pressing Add menus offer.
    pub fn pressing_offers(&self) -> bae_bridge_shared::BridgePressingOffers {
        bae_bridge_shared::BridgePressingOffers::from_core(self.inner.edit.pressing.offers())
    }

    /// The form's values as the editor draws them: each field, label,
    /// barcode, pressing fact, album artist and track row as the form holds
    /// it now.
    pub fn edit(&self) -> bae_bridge_shared::BridgeRawReleaseEdit {
        bae_bridge_shared::BridgeRawReleaseEdit::from_core(self.inner.edit.clone())
    }

    /// The form with one album-level text field as the person left it.
    pub fn with_field(
        &self,
        field: bae_bridge_shared::BridgeCandidateEditField,
        value: String,
    ) -> std::sync::Arc<Self> {
        let edit = bae_import::DraftFieldEdit::Text { field: field.into_core(), value };
        self.changing(|form| form.edit.set_field(edit))
    }

    /// The form with its label rows as the person left them; a label that
    /// keeps the name it had keeps its catalog ids.
    pub fn with_labels(
        &self,
        labels: Vec<bae_bridge_shared::BridgeRawLabelEdit>,
    ) -> std::sync::Arc<Self> {
        let edit = bae_import::DraftFieldEdit::Labels(
            labels.into_iter().map(bae_bridge_shared::BridgeRawLabelEdit::into_core).collect(),
        );
        self.changing(|form| form.edit.set_field(edit))
    }

    /// The form with its barcode rows as the person left them.
    pub fn with_barcodes(&self, barcodes: Vec<String>) -> std::sync::Arc<Self> {
        let edit = bae_import::DraftFieldEdit::Barcodes(barcodes);
        self.changing(|form| form.edit.set_field(edit))
    }

    /// The form with one choice of what the pressing is.
    pub fn with_pressing_fact(
        &self,
        fact: bae_bridge_shared::BridgePressingFactEdit,
    ) -> std::sync::Arc<Self> {
        let edit = bae_import::DraftFieldEdit::PressingFact(fact.into_core());
        self.changing(|form| form.edit.set_field(edit))
    }

    /// The form with `assignments` as its ordered album credits.
    pub fn with_album_people(
        &self,
        assignments: Vec<bae_bridge_shared::BridgeCredited>,
    ) -> std::sync::Arc<Self> {
        let assignments: Vec<_> =
            assignments.into_iter().map(bae_bridge_shared::BridgeCredited::into_core).collect();
        self.changing(|form| form.edit.set_album_people(assignments))
    }

    /// The form with one track row's title and artists as the person left
    /// them, by the row's id: a row of the release's tracks, or the row of a
    /// track a save adds, which takes only its title. Refused for a row the
    /// form does not hold.
    pub fn with_track(
        &self,
        track: bae_bridge_shared::BridgeRawTrackEdit,
    ) -> Result<std::sync::Arc<Self>, BridgeError> {
        let track = track.into_core();
        if !self.inner.holds_row(&track.id) {
            return Err(bae_import::ReleaseEditError::RowMissing(track.id).into());
        }
        Ok(self.changing(|form| *form = form.clone().with_track(track)))
    }

    /// Put a CUE sheet on a side or disc, or ignore it. Saving an ignored
    /// sheet deletes its tracks and adds a track for each audio file whose
    /// tracks are all deleted.
    pub fn with_sheet_place(
        &self,
        sheet_file_id: String,
        place: bae_bridge_shared::BridgeSheetPlace,
    ) -> Result<std::sync::Arc<Self>, BridgeError> {
        let form = self
            .inner
            .clone()
            .with_sheet_place(sheet_file_id, place.into_core())
            .map_err(bae_app_base::LibraryError::from)?;
        Ok(Self::of(form))
    }

    /// The form with the `FILE` line `file_reference` of the CUE sheet
    /// `sheet_file_id` on the release's audio file `audio_file_id`: a save
    /// reads that file and binds the line to it. With no file, the line
    /// plays no audio, and a save deletes the tracks under it, adding a
    /// track for each audio file that then has none.
    pub fn with_sheet_file(
        &self,
        sheet_file_id: String,
        file_reference: String,
        audio_file_id: Option<String>,
    ) -> std::sync::Arc<Self> {
        self.changing(|form| {
            *form = form.clone().with_sheet_file(sheet_file_id, file_reference, audio_file_id)
        })
    }

    /// The form linked to no catalog record: a save drops the release's
    /// records and keeps it in its album, and every value stays as the form
    /// holds it. Applying a catalog afterwards links the release to that
    /// catalog's records.
    pub fn unlinked(&self) -> std::sync::Arc<Self> {
        self.changing(|form| *form = form.clone().unlinked())
    }

    /// The form with `pick` as the album a save files the release under: a
    /// library album, a new one, or the album its records name.
    pub fn with_album(&self, pick: bae_bridge_shared::BridgeAlbumPick) -> std::sync::Arc<Self> {
        let pick = pick.into_core();
        self.changing(|form| form.album_pick = pick)
    }
}

forward! {
    #[cfg(desktop)]
    AppHandle: async this => {
        /// The form an editor opens with on a library release: its values
        /// as the library holds them now, with nothing edited, applied or
        /// picked. Cancel opens the form again.
        fn open_release_edit(release_id: String) -> std::sync::Arc<BridgeReleaseEditForm> {
            Ok(BridgeReleaseEditForm::of(this.services.open_release_edit(&release_id).await?))
        }

        /// `form` with the catalog release `link` picks applied: every value
        /// it gives replaces the form's, held in the form until a save. When
        /// the app shows the apply's step, core writes each network read it
        /// waits on to `apply`'s row while the read runs.
        fn apply_release_edit_catalog(
            form: std::sync::Arc<BridgeReleaseEditForm>,
            link: bae_bridge_shared::BridgePressingLink,
            apply: Option<std::sync::Arc<crate::BridgeCatalogApply>>,
        ) -> std::sync::Arc<BridgeReleaseEditForm> {
            let steps = crate::screens::catalog_apply_steps(apply.as_deref());
            Ok(BridgeReleaseEditForm::of(
                this.services
                    .apply_release_edit_catalog(form.inner.clone(), &link.into_core(), &steps)
                    .await?,
            ))
        }

        /// `form` with what the release's audio files and CUE sheets on
        /// this device say about it in place of its values, held until a
        /// save. Core refuses when this device holds no original of one of
        /// the release's audio files or sheets.
        fn apply_release_edit_file_tags(
            form: std::sync::Arc<BridgeReleaseEditForm>,
        ) -> std::sync::Arc<BridgeReleaseEditForm> {
            Ok(BridgeReleaseEditForm::of(
                this.services.apply_release_edit_file_tags(form.inner.clone()).await?,
            ))
        }

        /// `form` with its metadata cleared: no album title, artist, year or
        /// pressing, and each track untitled, with no role, work or listed
        /// length, at the places the release holds. The records stay, and
        /// nothing is written until a save.
        fn clear_release_edit(
            form: std::sync::Arc<BridgeReleaseEditForm>,
        ) -> std::sync::Arc<BridgeReleaseEditForm> {
            Ok(BridgeReleaseEditForm::of(this.services.clear_release_edit(form.inner.clone()).await?))
        }

        /// Save `form` into the album it files the release under: every
        /// value, in one write. Returns the album the release is on after
        /// the save and the form opened on what the save wrote. Core refuses
        /// the save and writes nothing when the form holds a value core
        /// can't save, when the release changed after the form opened on it
        /// (`BridgeErrorCategory::ReleaseChangedSinceOpened`), or, unless
        /// `accepts_track_data_loss`, when the save deletes a track that has
        /// a rating, a play or a playlist entry
        /// (`BridgeErrorCategory::TrackDataWouldBeLost`).
        fn save_release_edit(
            form: std::sync::Arc<BridgeReleaseEditForm>,
            accepts_track_data_loss: bool,
        ) -> crate::types::BridgeReleaseEditSaved {
            let lost = if accepts_track_data_loss {
                bae_import::LostTrackData::Accept
            } else {
                bae_import::LostTrackData::Refuse
            };
            let saved = this
                .services
                .save_release_edit(form.inner.clone(), bae_import::GonePick::Unpick, lost)
                .await?;
            let album_id = this.services.get_album_id_for_release(&saved.release_id).await?;
            Ok(crate::types::BridgeReleaseEditSaved { album_id, form: BridgeReleaseEditForm::of(saved) })
        }
    }
}

#[uniffi::export]
impl AppHandle {
    /// A release editor's head, showing nothing until `set_form` names the
    /// form the editor holds.
    pub fn subscribe_release_edit_head(
        &self,
    ) -> std::sync::Arc<crate::ReleaseEditHeadSubscription> {
        crate::screens::release_edit_head(
            self.services.subscribe_release_edit_head(),
            self.runtime.clone(),
        )
    }

    /// A release editor's album artists, showing nothing until `set_form`
    /// names the form the editor holds.
    pub fn subscribe_release_edit_album_artists(
        &self,
    ) -> std::sync::Arc<crate::ReleaseEditAlbumArtistsSubscription> {
        crate::screens::release_edit_album_artists(
            self.services.subscribe_release_edit_album_artists(),
            self.runtime.clone(),
        )
    }

    /// A release editor's tracks, showing nothing until `set_form` names the
    /// form the editor holds.
    pub fn subscribe_release_edit_tracks(
        &self,
    ) -> std::sync::Arc<crate::ReleaseEditTracksSubscription> {
        crate::screens::release_edit_tracks(
            self.services.subscribe_release_edit_tracks(),
            self.runtime.clone(),
        )
    }

    /// A release editor's files no track plays from, showing nothing until
    /// `set_form` names the form the editor holds.
    pub fn subscribe_release_edit_files(
        &self,
    ) -> std::sync::Arc<crate::ReleaseEditFilesSubscription> {
        crate::screens::release_edit_files(
            self.services.subscribe_release_edit_files(),
            self.runtime.clone(),
        )
    }

    /// A release editor's images, showing nothing until `set_form` names the
    /// form the editor holds.
    pub fn subscribe_release_edit_images(
        &self,
    ) -> std::sync::Arc<crate::ReleaseEditImagesSubscription> {
        crate::screens::release_edit_images(
            self.services.subscribe_release_edit_images(),
            self.runtime.clone(),
        )
    }

    /// The album a release editor's save files the release under, showing
    /// nothing until `set_form` names the form the editor holds.
    pub fn subscribe_release_edit_filed_album(
        &self,
    ) -> std::sync::Arc<crate::ReleaseEditFiledAlbumSubscription> {
        crate::screens::release_edit_filed_album(
            self.services.subscribe_release_edit_filed_album(),
            self.runtime.clone(),
        )
    }

    /// The audio files a release editor's save reads first, showing nothing
    /// until `set_form` names the form the editor holds.
    pub fn subscribe_release_edit_files_to_read(
        &self,
    ) -> std::sync::Arc<crate::ReleaseEditFilesToReadSubscription> {
        crate::screens::release_edit_files_to_read(
            self.services.subscribe_release_edit_files_to_read(),
            self.runtime.clone(),
        )
    }
}
