use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
    rc::Rc,
    sync::{Arc, Weak},
};

use bae_gpui_bae_kit::{
    BridgeArtistField, BridgeCatalogApply, BridgeCatalogApplyStep, BridgeDraftAlbum, BridgeError,
    BridgeMappingFileRow, BridgePressingLink, BridgePressingOffers, BridgeRawReleaseEdit,
    BridgeReleaseEditHead, BridgeReleaseImage, BridgeTrackTableSide, BridgeValidationReason,
};
use bae_gpui_bae_kit_services::{
    CatalogApply, ImportAnswer, ReleaseEditForm, ReleaseEditPartCalls, ReleaseEditRead,
    ReleaseEditing, ReleaseFormChange, SavedReleaseEdit,
};
use bae_gpui_bae_kit_store::PulledValues;

use crate::{OwedAnswers, PullQueue, RecordedCall};

/// One part of a release editor, which its own live read follows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ReleaseEditPart {
    Head,
    AlbumArtists,
    Tracks,
    Files,
    Images,
    FiledAlbum,
    FilesToRead,
}

/// What one fake form says: its values, and what each live read answers for it.
#[derive(Clone)]
pub struct FakeReleaseEditSnapshot {
    pub values: BridgeRawReleaseEdit,
    pub pressing_offers: BridgePressingOffers,
    pub changed: bool,
    pub invalid: Option<BridgeValidationReason>,
    pub head: Option<BridgeReleaseEditHead>,
    pub album_artists: Option<BridgeArtistField>,
    pub tracks: Option<Vec<BridgeTrackTableSide>>,
    pub files: Option<Vec<BridgeMappingFileRow>>,
    pub images: Option<Vec<BridgeReleaseImage>>,
    pub filed_album: Option<BridgeDraftAlbum>,
    pub files_to_read: Option<Vec<String>>,
    /// The live reads that owe a new value when a command returns this form.
    pub changed_parts: HashSet<ReleaseEditPart>,
}

impl FakeReleaseEditSnapshot {
    pub fn new(values: BridgeRawReleaseEdit, pressing_offers: BridgePressingOffers) -> Self {
        Self {
            values,
            pressing_offers,
            changed: false,
            invalid: None,
            head: None,
            album_artists: None,
            tracks: None,
            files: None,
            images: None,
            filed_album: None,
            files_to_read: None,
            changed_parts: HashSet::new(),
        }
    }
}

/// What a test is asked to make of a form.
#[derive(Debug)]
pub enum FakeReleaseEdit {
    Change(ReleaseFormChange),
    Catalog(BridgePressingLink),
    FileTags,
    Clear,
}

/// What a test makes of each change to the release editor of its fake library.
pub type LibraryReleaseEditChange = Arc<
    dyn Fn(
            &FakeReleaseEditSnapshot,
            &FakeReleaseEdit,
        ) -> Result<FakeReleaseEditSnapshot, BridgeError>
        + Send
        + Sync,
>;

/// What a test answers each save of its fake library's release editor with.
pub type LibraryReleaseEditSave = Arc<
    dyn Fn(&FakeReleaseEditSnapshot, bool) -> Result<(String, FakeReleaseEditSnapshot), BridgeError>
        + Send
        + Sync,
>;

type Change = Rc<
    dyn Fn(
        &FakeReleaseEditSnapshot,
        &FakeReleaseEdit,
    ) -> Result<FakeReleaseEditSnapshot, BridgeError>,
>;

type Save = Rc<
    dyn Fn(
        &FakeReleaseEditSnapshot,
        bool,
    ) -> Result<(String, FakeReleaseEditSnapshot), BridgeError>,
>;

#[derive(Clone)]
pub struct FakeReleaseEditForm {
    line: OwedAnswers,
    release: String,
    snapshot: Rc<FakeReleaseEditSnapshot>,
    /// Whether the editor opened on this form.
    opening: bool,
    change: Change,
}

impl FakeReleaseEditForm {
    /// What the form says.
    pub fn snapshot(&self) -> &FakeReleaseEditSnapshot {
        &self.snapshot
    }

    fn holding(&self, snapshot: FakeReleaseEditSnapshot, opening: bool) -> Self {
        Self { snapshot: Rc::new(snapshot), opening, ..self.clone() }
    }

    fn changed_by(&self, edit: &FakeReleaseEdit) -> Result<Self, BridgeError> {
        Ok(self.holding((self.change)(&self.snapshot, edit)?, false))
    }
}

impl ReleaseEditForm for FakeReleaseEditForm {
    fn release_id(&self) -> String {
        self.release.clone()
    }

    fn changed(&self) -> bool {
        self.snapshot.changed
    }

    fn invalid(&self) -> Option<BridgeValidationReason> {
        self.snapshot.invalid
    }

    fn pressing_offers(&self) -> BridgePressingOffers {
        self.snapshot.pressing_offers.clone()
    }

    fn edit(&self) -> BridgeRawReleaseEdit {
        self.snapshot.values.clone()
    }

    fn changing(&self, change: ReleaseFormChange) -> Result<Self, BridgeError> {
        self.line.record(&RecordedCall::new("release_edit.change", &format!("{change:?}")))?;
        self.changed_by(&FakeReleaseEdit::Change(change))
    }
}

/// The release editor's opening form and the forms a test supplies after edits.
pub struct FakeReleaseEditing {
    line: OwedAnswers,
    /// The release whose editor the test gave, and the form it opens on: the one the test gave,
    /// and after a save the one the save returned.
    given: Rc<RefCell<Option<(String, FakeReleaseEditSnapshot)>>>,
    change: Change,
    save: RefCell<Option<Save>>,
    /// The failure the next opening of the release's editor answers with.
    pub open_failure: RefCell<Option<BridgeError>>,
    /// The failure reading the files' tags answers with.
    pub file_tags_failure: RefCell<Option<BridgeError>>,
    heads: RefCell<Vec<Weak<PullQueue<Option<BridgeReleaseEditHead>>>>>,
    /// The read of the running catalog apply's step.
    steps: RefCell<Weak<PullQueue<Option<BridgeCatalogApplyStep>>>>,
    /// The step that each catalog apply stands at as it starts.
    first_step: Cell<Option<BridgeCatalogApplyStep>>,
    /// The read of the running save's wait on a busy MusicBrainz.
    save_waits: RefCell<Weak<PullQueue<bool>>>,
    /// Whether each save waits on a busy MusicBrainz as it starts.
    saves_wait: Cell<bool>,
}

impl FakeReleaseEditing {
    pub fn new(
        line: OwedAnswers,
        release: String,
        opening: FakeReleaseEditSnapshot,
        change: impl Fn(
                &FakeReleaseEditSnapshot,
                &FakeReleaseEdit,
            ) -> Result<FakeReleaseEditSnapshot, BridgeError>
            + 'static,
    ) -> Rc<Self> {
        Self::over(line, Some((release, opening)), change)
    }

    /// The editing of a library whose test gave the editor of `given`'s release, or of none.
    pub(crate) fn over(
        line: OwedAnswers,
        given: Option<(String, FakeReleaseEditSnapshot)>,
        change: impl Fn(
                &FakeReleaseEditSnapshot,
                &FakeReleaseEdit,
            ) -> Result<FakeReleaseEditSnapshot, BridgeError>
            + 'static,
    ) -> Rc<Self> {
        Rc::new(Self {
            line,
            given: Rc::new(RefCell::new(given)),
            change: Rc::new(change),
            save: RefCell::default(),
            open_failure: RefCell::default(),
            file_tags_failure: RefCell::default(),
            heads: RefCell::default(),
            steps: RefCell::default(),
            first_step: Cell::default(),
            save_waits: RefCell::default(),
            saves_wait: Cell::default(),
        })
    }

    /// Answer saves with the album and the form `save` gives.
    pub fn answer_saves(
        &self,
        save: impl Fn(
                &FakeReleaseEditSnapshot,
                bool,
            ) -> Result<(String, FakeReleaseEditSnapshot), BridgeError>
            + 'static,
    ) {
        self.save.replace(Some(Rc::new(save)));
    }

    /// Start each later catalog apply at `step`.
    pub fn start_applies_at(&self, step: BridgeCatalogApplyStep) {
        self.first_step.set(Some(step));
    }

    /// Start each later save waiting on a busy MusicBrainz.
    pub fn start_saves_waiting(&self) {
        self.saves_wait.set(true);
    }

    /// Say whether the running save waits on a busy MusicBrainz.
    pub fn publish_save_wait(&self, waits: bool) {
        let read = self.save_waits.borrow().upgrade().expect("a save runs");
        read.owe(Ok(waits));
    }

    /// Name the step that the running catalog apply is at.
    pub fn publish_apply_step(&self, step: BridgeCatalogApplyStep) {
        let read = self.steps.borrow().upgrade().expect("a catalog apply runs");
        read.owe(Ok(Some(step)));
    }

    /// Give every head read another value.
    pub fn publish_head(&self, head: BridgeReleaseEditHead) {
        for read in self.heads.borrow().iter().filter_map(Weak::upgrade) {
            read.owe(Ok(Some(head.clone())));
        }
    }

    fn answer<V: 'static>(
        &self,
        name: &'static str,
        arguments: String,
        answer: Result<V, BridgeError>,
    ) -> ImportAnswer<V> {
        let line = self.line.clone();
        Box::pin(async move { line.call(name, &arguments, || answer).await })
    }

    fn replace(
        &self,
        form: FakeReleaseEditForm,
        name: &'static str,
        edit: FakeReleaseEdit,
    ) -> ImportAnswer<FakeReleaseEditForm> {
        let arguments = format!("{}, {edit:?}", form.release);
        self.answer(name, arguments, form.changed_by(&edit))
    }

    fn read<V: Clone + Send + 'static>(
        &self,
        part: ReleaseEditPart,
        answer: fn(&FakeReleaseEditSnapshot) -> V,
    ) -> (Arc<PullQueue<V>>, ReleaseEditRead<FakeReleaseEditForm, V>) {
        let source = PullQueue::new(&self.line, &format!("release_edit.{part:?}"));
        let target = source.clone();
        let line = self.line.clone();
        // Whether the part differs from the opening form's, once the read took a form.
        let differs = Cell::new(None::<bool>);
        let set_form = Box::new(move |form: FakeReleaseEditForm| {
            line.record(&RecordedCall::new(
                &format!("release_edit.{part:?}.set_form"),
                &form.release,
            ))?;
            let changed = form.snapshot.changed_parts.contains(&part);
            let differed = differs.get() == Some(true);
            if differs.get().is_none() || changed || (form.opening && differed) {
                target.owe(Ok(answer(&form.snapshot)));
            }
            differs.set(Some(!form.opening && (changed || differed)));
            Ok(())
        });
        let shown = source.clone();
        let form_delivered = Box::new(move || {
            let shown = shown.clone();
            Box::pin(async move {
                shown.call_once_caught_up(&format!("release_edit.{part:?}.form_delivered")).await
            }) as ImportAnswer<()>
        });
        let values = PulledValues::map(source.clone(), std::convert::identity);
        let calls = ReleaseEditPartCalls { set_form, form_delivered };
        (source, ReleaseEditRead { calls, values })
    }
}

impl ReleaseEditing for FakeReleaseEditing {
    type Form = FakeReleaseEditForm;
    /// Whether the app stopped the save.
    type Save = Rc<Cell<bool>>;

    fn open(&self, release: String) -> ImportAnswer<FakeReleaseEditForm> {
        if let Some(failure) = self.open_failure.borrow_mut().take() {
            return self.answer("open_release_edit", release, Err(failure));
        }
        let form = match &*self.given.borrow() {
            Some((given, opening)) if *given == release => Ok(FakeReleaseEditForm {
                line: self.line.clone(),
                release: release.clone(),
                snapshot: Rc::new(opening.clone()),
                opening: true,
                change: self.change.clone(),
            }),
            _ => {
                Err(BridgeError::internal(format!("The test gave no editor for release {release}")))
            }
        };
        self.answer("open_release_edit", release, form)
    }

    fn catalog_apply(&self) -> CatalogApply {
        let source = PullQueue::new(&self.line, "subscribe_catalog_apply_step");
        source.owe(Ok(None));
        self.steps.replace(Arc::downgrade(&source));
        if let Some(step) = self.first_step.get() {
            source.owe(Ok(Some(step)));
        }
        CatalogApply { apply: None, steps: PulledValues::map(source, std::convert::identity) }
    }

    fn apply_catalog(
        &self,
        form: FakeReleaseEditForm,
        link: BridgePressingLink,
        _apply: Option<Arc<BridgeCatalogApply>>,
    ) -> ImportAnswer<FakeReleaseEditForm> {
        self.replace(form, "apply_release_edit_catalog", FakeReleaseEdit::Catalog(link))
    }

    fn apply_file_tags(&self, form: FakeReleaseEditForm) -> ImportAnswer<FakeReleaseEditForm> {
        if let Some(failure) = self.file_tags_failure.borrow().clone() {
            return self.answer("apply_release_edit_file_tags", form.release, Err(failure));
        }
        self.replace(form, "apply_release_edit_file_tags", FakeReleaseEdit::FileTags)
    }

    fn clear(&self, form: FakeReleaseEditForm) -> ImportAnswer<FakeReleaseEditForm> {
        self.replace(form, "clear_release_edit", FakeReleaseEdit::Clear)
    }

    fn release_save(&self) -> (Rc<Cell<bool>>, Arc<PulledValues<bool>>) {
        let source = PullQueue::new(&self.line, "subscribe_release_save_wait");
        source.owe(Ok(false));
        self.save_waits.replace(Arc::downgrade(&source));
        if self.saves_wait.get() {
            source.owe(Ok(true));
        }
        (Rc::default(), PulledValues::map(source, std::convert::identity))
    }

    /// The stop releases the held save, which then fails as cancelled.
    fn stop_save(&self, stopped: &Rc<Cell<bool>>) {
        self.line
            .record(&RecordedCall::new("release_save.stop", ""))
            .expect("the fake line records the stop");
        stopped.set(true);
        self.line.release("save_release_edit");
    }

    fn save(
        &self,
        form: FakeReleaseEditForm,
        accepts_track_data_loss: bool,
        stopped: Rc<Cell<bool>>,
    ) -> ImportAnswer<SavedReleaseEdit<FakeReleaseEditForm>> {
        let saved = match self.save.borrow().as_ref() {
            Some(save) => {
                save(&form.snapshot, accepts_track_data_loss).map(|(album_id, snapshot)| {
                    SavedReleaseEdit { album_id, form: form.holding(snapshot, false) }
                })
            }
            None => Err(BridgeError::internal("The test gave no release edit save answer")),
        };
        let arguments = format!("{}, {accepts_track_data_loss}", form.release);
        let line = self.line.clone();
        let given = self.given.clone();
        Box::pin(async move {
            line.write("save_release_edit", &arguments, move || {
                if stopped.get() {
                    return Err(BridgeError::Cancelled);
                }
                if let (Ok(saved), Some((_, opening))) = (&saved, given.borrow_mut().as_mut()) {
                    *opening = saved.form.snapshot.as_ref().clone();
                }
                saved
            })
            .await
        })
    }

    fn head(&self) -> ReleaseEditRead<FakeReleaseEditForm, Option<BridgeReleaseEditHead>> {
        let (source, read) = self.read(ReleaseEditPart::Head, |snapshot| snapshot.head.clone());
        self.heads.borrow_mut().push(Arc::downgrade(&source));
        read
    }

    fn album_artists(&self) -> ReleaseEditRead<FakeReleaseEditForm, Option<BridgeArtistField>> {
        self.read(ReleaseEditPart::AlbumArtists, |snapshot| snapshot.album_artists.clone()).1
    }

    fn tracks(&self) -> ReleaseEditRead<FakeReleaseEditForm, Option<Vec<BridgeTrackTableSide>>> {
        self.read(ReleaseEditPart::Tracks, |snapshot| snapshot.tracks.clone()).1
    }

    fn files(&self) -> ReleaseEditRead<FakeReleaseEditForm, Option<Vec<BridgeMappingFileRow>>> {
        self.read(ReleaseEditPart::Files, |snapshot| snapshot.files.clone()).1
    }

    fn images(&self) -> ReleaseEditRead<FakeReleaseEditForm, Option<Vec<BridgeReleaseImage>>> {
        self.read(ReleaseEditPart::Images, |snapshot| snapshot.images.clone()).1
    }

    fn filed_album(&self) -> ReleaseEditRead<FakeReleaseEditForm, Option<BridgeDraftAlbum>> {
        self.read(ReleaseEditPart::FiledAlbum, |snapshot| snapshot.filed_album.clone()).1
    }

    fn files_to_read(&self) -> ReleaseEditRead<FakeReleaseEditForm, Option<Vec<String>>> {
        self.read(ReleaseEditPart::FilesToRead, |snapshot| snapshot.files_to_read.clone()).1
    }
}
