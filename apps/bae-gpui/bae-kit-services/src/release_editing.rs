use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeAlbumPick, BridgeArtistField, BridgeAudioFile, BridgeBarcodeChange,
    BridgeCandidateEditField, BridgeCatalogApply, BridgeCatalogApplyStep, BridgeCreditsEdit,
    BridgeDraftAlbum, BridgeEditing, BridgeError, BridgeLabelChange, BridgeMappingFileRow,
    BridgePressingFactEdit, BridgePressingLink, BridgePressingOffers, BridgeRawReleaseEdit,
    BridgeReleaseEditForm, BridgeReleaseEditHead, BridgeReleaseImage, BridgeReleaseSave,
    BridgeSheetPlace, BridgeTrackChange, BridgeTrackTableSide, BridgeValidationReason,
};
use bae_gpui_bae_kit_store::{pulled, PulledValues};

use crate::ImportAnswer;

/// One change the person makes to a release editor's form.
#[derive(Clone, Debug)]
pub enum ReleaseFormChange {
    Field {
        field: BridgeCandidateEditField,
        value: String,
    },
    /// Changes to the label rows, in order, made to the rows as core has them
    /// then.
    Labels(Vec<BridgeLabelChange>),
    /// Changes to the barcode rows, as those to the labels.
    Barcodes(Vec<BridgeBarcodeChange>),
    PressingFact(BridgePressingFactEdit),
    AlbumPeople(BridgeCreditsEdit),
    /// A change to the track row `id`, which played `file` where the person
    /// saw it.
    Track {
        id: String,
        file: Option<BridgeAudioFile>,
        change: BridgeTrackChange,
    },
    Album(BridgeAlbumPick),
    SheetPlace {
        sheet_file_id: String,
        place: BridgeSheetPlace,
    },
    SheetFile {
        sheet_file_id: String,
        file_reference: String,
        audio_file_id: Option<String>,
    },
    Unlinked,
}

/// The form a library release's editor holds. Core keeps none of it: each change returns a new
/// form.
pub trait ReleaseEditForm: Clone + 'static {
    fn release_id(&self) -> String;
    /// Whether a save would write anything the editor did not open on.
    fn changed(&self) -> bool;
    /// Why the form can't be saved, when it can't.
    fn invalid(&self) -> Option<BridgeValidationReason>;
    fn pressing_offers(&self) -> BridgePressingOffers;
    /// The form's values as the editor draws them.
    fn edit(&self) -> BridgeRawReleaseEdit;
    fn changing(&self, change: ReleaseFormChange) -> Result<Self, BridgeError>;
}

impl ReleaseEditForm for Arc<BridgeReleaseEditForm> {
    fn release_id(&self) -> String {
        BridgeReleaseEditForm::release_id(self)
    }

    fn changed(&self) -> bool {
        BridgeReleaseEditForm::changed(self)
    }

    fn invalid(&self) -> Option<BridgeValidationReason> {
        BridgeReleaseEditForm::invalid(self)
    }

    fn pressing_offers(&self) -> BridgePressingOffers {
        BridgeReleaseEditForm::pressing_offers(self)
    }

    fn edit(&self) -> BridgeRawReleaseEdit {
        BridgeReleaseEditForm::edit(self)
    }

    fn changing(&self, change: ReleaseFormChange) -> Result<Self, BridgeError> {
        Ok(match change {
            ReleaseFormChange::Field { field, value } => self.with_field(field, value),
            ReleaseFormChange::Labels(changes) => self.with_label_changes(changes)?,
            ReleaseFormChange::Barcodes(changes) => self.with_barcode_changes(changes)?,
            ReleaseFormChange::PressingFact(fact) => self.with_pressing_fact(fact),
            ReleaseFormChange::AlbumPeople(edit) => self.with_album_people_edit(edit),
            ReleaseFormChange::Track { id, file: _, change } => {
                self.with_track_change(id, change)?
            }
            ReleaseFormChange::Album(pick) => self.with_album(pick),
            ReleaseFormChange::SheetPlace { sheet_file_id, place } => {
                self.with_sheet_place(sheet_file_id, place)?
            }
            ReleaseFormChange::SheetFile { sheet_file_id, file_reference, audio_file_id } => {
                self.with_sheet_file(sheet_file_id, file_reference, audio_file_id)
            }
            ReleaseFormChange::Unlinked => self.unlinked(),
        })
    }
}

/// What an editor calls on the live read of one part.
pub struct ReleaseEditPartCalls<F> {
    /// Sets the form the part reads from now on.
    pub set_form: Box<dyn Fn(F) -> Result<(), BridgeError>>,
    /// Answers once the app has taken what the part shows of the form set last and has asked
    /// for the next value.
    pub form_delivered: Box<dyn Fn() -> ImportAnswer<()>>,
}

/// One live read of a release editor's part, which reads the form the editor sets on it.
pub struct ReleaseEditRead<F, V> {
    pub calls: ReleaseEditPartCalls<F>,
    pub values: Arc<PulledValues<V>>,
}

/// The album a save filed the release under, and the form opened on what the save wrote.
pub struct SavedReleaseEdit<F> {
    pub album_id: String,
    pub form: F,
}

/// One apply of a catalog release the app follows: the bridge's apply, which core writes the
/// apply's steps to, and the step the apply waits on.
pub struct CatalogApply {
    /// `None` where no core runs the apply.
    pub apply: Option<Arc<BridgeCatalogApply>>,
    pub steps: Arc<PulledValues<Option<BridgeCatalogApplyStep>>>,
}

/// A library release editor's commands and live reads.
pub trait ReleaseEditing {
    type Form: ReleaseEditForm;
    /// One save of a form that the app follows.
    type Save: Clone + 'static;

    fn open(&self, release: String) -> ImportAnswer<Self::Form>;
    fn catalog_apply(&self) -> CatalogApply;
    fn apply_catalog(
        &self,
        form: Self::Form,
        link: BridgePressingLink,
        apply: Option<Arc<BridgeCatalogApply>>,
    ) -> ImportAnswer<Self::Form>;
    fn apply_file_tags(&self, form: Self::Form) -> ImportAnswer<Self::Form>;
    fn clear(&self, form: Self::Form) -> ImportAnswer<Self::Form>;
    /// A new save, with whether it waits on a busy MusicBrainz, now and as it changes.
    fn release_save(&self) -> (Self::Save, Arc<PulledValues<bool>>);
    /// Stops `save` while it waits, which then writes nothing and fails as cancelled.
    fn stop_save(&self, save: &Self::Save);
    fn save(
        &self,
        form: Self::Form,
        accepts_track_data_loss: bool,
        save: Self::Save,
    ) -> ImportAnswer<SavedReleaseEdit<Self::Form>>;

    fn head(&self) -> ReleaseEditRead<Self::Form, Option<BridgeReleaseEditHead>>;
    fn album_artists(&self) -> ReleaseEditRead<Self::Form, Option<BridgeArtistField>>;
    fn tracks(&self) -> ReleaseEditRead<Self::Form, Option<Vec<BridgeTrackTableSide>>>;
    fn files(&self) -> ReleaseEditRead<Self::Form, Option<Vec<BridgeMappingFileRow>>>;
    fn images(&self) -> ReleaseEditRead<Self::Form, Option<Vec<BridgeReleaseImage>>>;
    fn filed_album(&self) -> ReleaseEditRead<Self::Form, Option<BridgeDraftAlbum>>;
    fn files_to_read(&self) -> ReleaseEditRead<Self::Form, Option<Vec<String>>>;
}

macro_rules! form_read {
    ($source:expr) => {{
        let source = $source;
        let target = source.clone();
        let shown = source.clone();
        ReleaseEditRead {
            calls: ReleaseEditPartCalls {
                set_form: Box::new(move |form| target.set_form(form)),
                form_delivered: Box::new(move || Box::pin(shown.clone().form_delivered())),
            },
            values: pulled!(source),
        }
    }};
}

impl ReleaseEditing for Arc<BridgeEditing> {
    type Form = Arc<BridgeReleaseEditForm>;
    type Save = Arc<BridgeReleaseSave>;

    fn open(&self, release: String) -> ImportAnswer<Self::Form> {
        Box::pin(self.clone().open_release_edit(release))
    }

    fn catalog_apply(&self) -> CatalogApply {
        let apply = BridgeEditing::catalog_apply(self);
        let steps = pulled!(self.subscribe_catalog_apply_step(apply.clone()));
        CatalogApply { apply: Some(apply), steps }
    }

    fn apply_catalog(
        &self,
        form: Self::Form,
        link: BridgePressingLink,
        apply: Option<Arc<BridgeCatalogApply>>,
    ) -> ImportAnswer<Self::Form> {
        Box::pin(self.clone().apply_release_edit_catalog(form, link, apply))
    }

    fn apply_file_tags(&self, form: Self::Form) -> ImportAnswer<Self::Form> {
        Box::pin(self.clone().apply_release_edit_file_tags(form))
    }

    fn clear(&self, form: Self::Form) -> ImportAnswer<Self::Form> {
        Box::pin(self.clone().clear_release_edit(form))
    }

    fn release_save(&self) -> (Self::Save, Arc<PulledValues<bool>>) {
        let save = BridgeEditing::release_save(self);
        let waits = pulled!(self.subscribe_release_save_wait(save.clone()));
        (save, waits)
    }

    fn stop_save(&self, save: &Self::Save) {
        save.stop()
    }

    fn save(
        &self,
        form: Self::Form,
        accepts_track_data_loss: bool,
        save: Self::Save,
    ) -> ImportAnswer<SavedReleaseEdit<Self::Form>> {
        let editing = self.clone();
        Box::pin(async move {
            let saved =
                editing.save_release_edit(form, accepts_track_data_loss, Some(save)).await?;
            Ok(SavedReleaseEdit { album_id: saved.album_id, form: saved.form })
        })
    }

    fn head(&self) -> ReleaseEditRead<Self::Form, Option<BridgeReleaseEditHead>> {
        form_read!(self.subscribe_release_edit_head())
    }

    fn album_artists(&self) -> ReleaseEditRead<Self::Form, Option<BridgeArtistField>> {
        form_read!(self.subscribe_release_edit_album_artists())
    }

    fn tracks(&self) -> ReleaseEditRead<Self::Form, Option<Vec<BridgeTrackTableSide>>> {
        form_read!(self.subscribe_release_edit_tracks())
    }

    fn files(&self) -> ReleaseEditRead<Self::Form, Option<Vec<BridgeMappingFileRow>>> {
        form_read!(self.subscribe_release_edit_files())
    }

    fn images(&self) -> ReleaseEditRead<Self::Form, Option<Vec<BridgeReleaseImage>>> {
        form_read!(self.subscribe_release_edit_images())
    }

    fn filed_album(&self) -> ReleaseEditRead<Self::Form, Option<BridgeDraftAlbum>> {
        form_read!(self.subscribe_release_edit_filed_album())
    }

    fn files_to_read(&self) -> ReleaseEditRead<Self::Form, Option<Vec<String>>> {
        form_read!(self.subscribe_release_edit_files_to_read())
    }
}
