use bae_bridge_shared::BridgeError;

/// The form a library release's editor holds: what the editor opened on, the
/// form with each change the person made, the catalog release the person
/// applied and the album they picked. The app holds it and core keeps none:
/// each change returns a new form, the editor draws the form's values
/// ([`Self::edit`]), each of the editor's part subscriptions reads the form
/// the app sets on it, and a save writes the form the app sends.
#[derive(uniffi::Object)]
pub struct BridgeReleaseEditForm {
    pub(crate) inner: bae_import::ReleaseEditForm,
}

impl BridgeReleaseEditForm {
    pub(crate) fn of(inner: bae_import::ReleaseEditForm) -> std::sync::Arc<Self> {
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

    /// The form with the changes of its label or barcode rows that `edit`
    /// states, unless core refuses one.
    fn changing_rows(
        &self,
        edit: bae_import::DraftFieldEdit,
    ) -> Result<std::sync::Arc<Self>, BridgeError> {
        let mut inner = self.inner.clone();
        inner
            .set_field(edit)
            .map_err(bae_import::ImportError::from)
            .map_err(bae_app_base::LibraryError::from)?;
        Ok(Self::of(inner))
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
        self.changing(|form| form.edit.set_text(field.into_core(), value))
    }

    /// The form with `changes` made to its label rows, in order; a label
    /// that keeps the name it had keeps its catalog ids. Refused for text
    /// typed in a row the form does not have.
    pub fn with_label_changes(
        &self,
        changes: Vec<bae_bridge_shared::BridgeLabelChange>,
    ) -> Result<std::sync::Arc<Self>, BridgeError> {
        let edit = bae_import::DraftFieldEdit::Pressing(bae_import::PressingChange::Labels(
            changes.into_iter().map(bae_bridge_shared::BridgeLabelChange::into_core).collect(),
        ));
        self.changing_rows(edit)
    }

    /// The form with `changes` made to its barcode rows, in order. Refused
    /// for text typed in a row the form does not have.
    pub fn with_barcode_changes(
        &self,
        changes: Vec<bae_bridge_shared::BridgeBarcodeChange>,
    ) -> Result<std::sync::Arc<Self>, BridgeError> {
        let edit = bae_import::DraftFieldEdit::Pressing(bae_import::PressingChange::Barcodes(
            changes.into_iter().map(bae_bridge_shared::BridgeBarcodeChange::into_core).collect(),
        ));
        self.changing_rows(edit)
    }

    /// The form with one choice of what the pressing is.
    pub fn with_pressing_fact(
        &self,
        fact: bae_bridge_shared::BridgePressingFactEdit,
    ) -> std::sync::Arc<Self> {
        let fact = fact.into_core();
        self.changing(|form| fact.apply(&mut form.edit.pressing.facts))
    }

    /// The form with `edit` made to its ordered album credits.
    pub fn with_album_people_edit(
        &self,
        edit: bae_bridge_shared::BridgeCreditsEdit,
    ) -> std::sync::Arc<Self> {
        Self::of(self.inner.clone().with_album_people_edit(edit.into_core()))
    }

    /// The form with `change` made to one track row, by the row's id: a row
    /// of the release's tracks, or the row of a track a save adds, which
    /// takes only its title. Refused for a row the form does not have, and
    /// for a change of the artists of a row a save adds.
    pub fn with_track_change(
        &self,
        track_id: String,
        change: bae_bridge_shared::BridgeTrackChange,
    ) -> Result<std::sync::Arc<Self>, BridgeError> {
        let form = self
            .inner
            .clone()
            .with_track_change(track_id, change.into_core())
            .map_err(bae_app_base::LibraryError::from)?;
        Ok(Self::of(form))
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
