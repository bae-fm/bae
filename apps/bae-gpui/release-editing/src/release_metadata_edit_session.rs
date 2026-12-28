//! The form one open release editor holds for a saved release, what the reads of its parts say
//! of it, and the commands that replace or save it.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_validation_reason_key,
    bridge_words::{BridgeErrorDetails, DisplayError, LocalizedFailure},
    diagnostics::warn_unsent_write,
    diagnostics::BugReports,
    strings::Strings,
    text, BridgeArtistField, BridgeCatalogApplyStep, BridgeDraftAlbum, BridgeError,
    BridgeErrorCategory, BridgeMappingFileRow, BridgeMessage, BridgePressingLink,
    BridgeReleaseEditHead, BridgeReleaseImage, BridgeTrackTableSide,
};
use bae_gpui_bae_kit_services::{
    CatalogApply, ImportAnswer, ReleaseEditForm, ReleaseEditPartCalls, ReleaseEditRead,
    ReleaseEditing, ReleaseFormChange, SavedReleaseEdit,
};
use bae_gpui_bae_kit_store::{
    await_answer, Delivery, PulledSubscription, PulledValues, ScreenSubscription,
    UnansweredCommand, UnansweredCount,
};
use bae_gpui_components::EditingCommitCommands;
use bae_gpui_services::{
    commit_fields::{FieldNotStored, Stored},
    ui_store::UiStore,
};
use futures_util::future::{join_all, AbortHandle, Abortable, JoinAll};
use gpui::{App, AsyncApp, Context, Entity, EventEmitter, Task, Window, WindowId};

use crate::ReleaseFieldWriter;

/// What a session works with beside the release's form.
#[derive(Clone)]
pub struct ReleaseEditServices {
    /// Sends the text of the field with the focus before a command replaces the form.
    commit: EditingCommitCommands,
    strings: Entity<Strings>,
    /// Shows why a save failed after its editor closed.
    ui: Entity<UiStore>,
    /// Counts the reads and commands that have not answered.
    unanswered: UnansweredCount,
    /// Takes the failure to cancel a live read.
    cancel_failed: Rc<dyn Fn(BridgeError)>,
    bugs: BugReports,
}

impl ReleaseEditServices {
    /// `commit` sends the field with the focus, `ui` shows why a save failed after its editor
    /// closed, `cancel_failed` takes the failure to cancel a live read, and `bugs` takes the
    /// editor's bugs.
    pub fn new(
        commit: EditingCommitCommands,
        strings: Entity<Strings>,
        ui: Entity<UiStore>,
        unanswered: UnansweredCount,
        cancel_failed: Rc<dyn Fn(BridgeError)>,
        bugs: BugReports,
    ) -> Self {
        Self { commit, strings, ui, unanswered, cancel_failed, bugs }
    }

    pub(crate) fn commit(&self) -> &EditingCommitCommands {
        &self.commit
    }

    pub(crate) fn strings(&self) -> &Entity<Strings> {
        &self.strings
    }

    pub(crate) fn ui(&self) -> &Entity<UiStore> {
        &self.ui
    }

    pub(crate) fn unanswered(&self) -> &UnansweredCount {
        &self.unanswered
    }

    pub(crate) fn cancel_failed(&self) -> Rc<dyn Fn(BridgeError)> {
        self.cancel_failed.clone()
    }

    pub(crate) fn bugs(&self) -> &BugReports {
        &self.bugs
    }
}

/// What a session tells its editor changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum ReleaseSessionChange {
    /// The form's values.
    Values,
    Head,
    AlbumArtists,
    Tracks,
    Files,
    Images,
    FiledAlbum,
    /// What runs on the form, whether it differs from the saved release, or what the last
    /// command or read failed with.
    Command,
    /// The release is gone from the library.
    Gone,
    /// A save went through while the editor showed; the release is on this album.
    Saved {
        album_id: String,
    },
    /// Core refused a save that would delete track data.
    TrackDataWouldBeLost,
}

/// What runs on the form.
enum Operation {
    /// A save, which goes on when the editor closes. While it waits on a busy MusicBrainz,
    /// which `_waits` reads into `waits`, `stop` ends it.
    Saving { stop: Rc<dyn Fn()>, waits: bool, _waits: ScreenSubscription },
    /// A Cancel, a reset to file metadata or a clear, which replaces the form; `stop` ends it.
    Replacing { stop: AbortHandle },
    /// A catalog apply, which `stop` ends, at the step that the read `_steps` last named.
    Applying { stop: AbortHandle, step: Option<BridgeCatalogApplyStep>, _steps: ScreenSubscription },
}

/// What each part's read answered last; `None` before its first answer.
#[derive(Default)]
struct PartValues {
    head: Option<BridgeReleaseEditHead>,
    album_artists: Option<Option<BridgeArtistField>>,
    tracks: Option<Option<Vec<BridgeTrackTableSide>>>,
    files: Option<Option<Vec<BridgeMappingFileRow>>>,
    images: Option<Option<Vec<BridgeReleaseImage>>>,
    filed_album: Option<Option<BridgeDraftAlbum>>,
    files_to_read: Option<Option<Vec<String>>>,
}

/// The wait until the editor's parts show the form they were last pointed at: one wait for
/// each part.
type FormShown = JoinAll<ImportAnswer<()>>;

/// What a command's answer leaves to do once the session has taken it.
#[derive(Default)]
struct Answered {
    /// What waits until the parts show the form the answer gave; `None` when there is nothing
    /// to wait for.
    shown: Option<FormShown>,
    /// What the session says once the command has ended.
    then: Option<ReleaseSessionChange>,
}

/// One release editor's working state: every editor holds its own, so two editors on one release
/// never share an edit.
pub(crate) struct ReleaseMetadataEditSession<E: ReleaseEditing> {
    editing: Rc<E>,
    release: String,
    form: E::Form,
    services: ReleaseEditServices,
    /// The window whose alert says why a save failed after its editor closed.
    window: WindowId,
    part_calls: Vec<ReleaseEditPartCalls<E::Form>>,
    reads: Vec<ScreenSubscription>,
    parts: PartValues,
    operation: Option<Operation>,
    failure: Option<DisplayError>,
    /// Off once the editor closed, which leaves a running save going.
    open: bool,
}

impl<E: ReleaseEditing + 'static> EventEmitter<ReleaseSessionChange>
    for ReleaseMetadataEditSession<E>
{
}

impl<E: ReleaseEditing + 'static> ReleaseMetadataEditSession<E> {
    /// The session of the form that `editing` opened on `release`.
    pub(crate) fn new(
        editing: Rc<E>,
        release: String,
        form: E::Form,
        services: ReleaseEditServices,
        window: WindowId,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut session = Self {
            editing: editing.clone(),
            release,
            form,
            services,
            window,
            part_calls: Vec::new(),
            reads: Vec::new(),
            parts: PartValues::default(),
            operation: None,
            failure: None,
            open: true,
        };
        session.follow(editing.head(), cx, |session, head, cx| {
            let Some(head) = head else {
                cx.emit(ReleaseSessionChange::Gone);
                return Delivery::Unchanged;
            };
            take(&mut session.parts.head, head, ReleaseSessionChange::Head, cx)
        });
        session.follow(editing.album_artists(), cx, |session, value, cx| {
            take(&mut session.parts.album_artists, value, ReleaseSessionChange::AlbumArtists, cx)
        });
        session.follow(editing.tracks(), cx, |session, value, cx| {
            take(&mut session.parts.tracks, value, ReleaseSessionChange::Tracks, cx)
        });
        session.follow(editing.files(), cx, |session, value, cx| {
            take(&mut session.parts.files, value, ReleaseSessionChange::Files, cx)
        });
        session.follow(editing.images(), cx, |session, value, cx| {
            take(&mut session.parts.images, value, ReleaseSessionChange::Images, cx)
        });
        session.follow(editing.filed_album(), cx, |session, value, cx| {
            take(&mut session.parts.filed_album, value, ReleaseSessionChange::FiledAlbum, cx)
        });
        session.follow(editing.files_to_read(), cx, |session, value, cx| {
            take(&mut session.parts.files_to_read, value, ReleaseSessionChange::Command, cx)
        });
        session.point_reads(cx);
        session
    }

    fn follow<V: 'static>(
        &mut self,
        read: ReleaseEditRead<E::Form, V>,
        cx: &mut Context<Self>,
        store: fn(&mut Self, V, &mut Context<Self>) -> Delivery,
    ) where
        PulledValues<V>: PulledSubscription<Value = V>,
    {
        let ReleaseEditRead { calls, values } = read;
        let subscription = self.subscribe(values, cx, store);
        self.part_calls.push(calls);
        self.reads.push(subscription);
    }

    /// Reads `values`, handing each to `store`; a failed read shows with the commands' failures.
    fn subscribe<V: 'static>(
        &self,
        values: Arc<PulledValues<V>>,
        cx: &mut Context<Self>,
        store: fn(&mut Self, V, &mut Context<Self>) -> Delivery,
    ) -> ScreenSubscription
    where
        PulledValues<V>: PulledSubscription<Value = V>,
    {
        let cancel_failed = self.services.cancel_failed.clone();
        let mut subscription = ScreenSubscription::default();
        subscription.start_with_context(
            values,
            &self.services.unanswered,
            cx,
            move |session: &mut Self, answer, cx| match answer {
                Ok(value) => store(session, value, cx),
                Err(error) => {
                    session.fail(&error, cx);
                    Delivery::Changed
                }
            },
            |_| {},
            move |error| cancel_failed(error),
        );
        subscription
    }

    pub(crate) fn release_id(&self) -> &str {
        &self.release
    }

    pub(crate) fn form(&self) -> &E::Form {
        &self.form
    }

    /// The release's head once every part has its first value, so the editor can show.
    pub(crate) fn loaded_head(&self) -> Option<&BridgeReleaseEditHead> {
        let parts = &self.parts;
        let answered = parts.album_artists.is_some()
            && parts.tracks.is_some()
            && parts.files.is_some()
            && parts.images.is_some()
            && parts.filed_album.is_some()
            && parts.files_to_read.is_some();
        self.head().filter(|_| answered)
    }

    pub(crate) fn head(&self) -> Option<&BridgeReleaseEditHead> {
        self.parts.head.as_ref()
    }

    pub(crate) fn album_artists(&self) -> Option<&BridgeArtistField> {
        self.parts.album_artists.as_ref()?.as_ref()
    }

    pub(crate) fn tracks(&self) -> Option<&Vec<BridgeTrackTableSide>> {
        self.parts.tracks.as_ref()?.as_ref()
    }

    pub(crate) fn files(&self) -> Option<&Vec<BridgeMappingFileRow>> {
        self.parts.files.as_ref()?.as_ref()
    }

    pub(crate) fn images(&self) -> Option<&Vec<BridgeReleaseImage>> {
        self.parts.images.as_ref()?.as_ref()
    }

    pub(crate) fn filed_album(&self) -> Option<&BridgeDraftAlbum> {
        self.parts.filed_album.as_ref()?.as_ref()
    }

    pub(crate) fn is_busy(&self) -> bool {
        self.operation.is_some()
    }

    /// The line a save shows while it reads the audio files the form binds CUE sheets to.
    pub(crate) fn reading_line(&self, strings: &Strings) -> Option<String> {
        if !matches!(self.operation, Some(Operation::Saving { .. })) {
            return None;
        }
        let names = self.parts.files_to_read.as_ref()?.as_ref()?;
        let names = strings.and_list(names.iter().map(String::as_str));
        Some(text!(strings, Core, "ui.release_edit.reading_files", names).into_owned())
    }

    /// Whether the save that runs waits on a busy MusicBrainz.
    pub(crate) fn save_waits(&self) -> bool {
        matches!(self.operation, Some(Operation::Saving { waits: true, .. }))
    }

    /// Stop the save that waits on a busy MusicBrainz: it writes nothing, and the form keeps the
    /// changes.
    pub(crate) fn stop_save(&self) {
        if let Some(Operation::Saving { stop, .. }) = &self.operation {
            stop();
        }
    }

    /// The step a running catalog apply waits on; `None` while no apply runs or its read has
    /// named no step.
    pub(crate) fn applying_step(&self) -> Option<BridgeCatalogApplyStep> {
        match self.operation {
            Some(Operation::Applying { step, .. }) => step,
            _ => None,
        }
    }

    /// Why the form can't be saved, or else why the last command or read failed.
    pub(crate) fn notice(&self, strings: &Strings) -> Option<DisplayError> {
        match self.form.invalid() {
            Some(reason) => Some(DisplayError::new(
                strings
                    .message(&BridgeMessage {
                        key: bridge_validation_reason_key(reason),
                        args: Vec::new(),
                    })
                    .into_owned(),
            )),
            None => self.failure.clone(),
        }
    }

    /// Makes one change of the form, at once, and answers it stored once the parts show it. A
    /// stored change clears the last failure, except while a command runs: the command cleared
    /// the older one as it started, so a failure held then, such as why core refused a field's
    /// text, is the command's own.
    pub(crate) fn change(
        &mut self,
        change: ReleaseFormChange,
        cx: &mut Context<Self>,
    ) -> Task<Stored> {
        match self.form.changing(change) {
            Ok(form) => {
                if self.operation.is_none() {
                    self.failure = None;
                }
                let Some(shown) = self.hold(form, cx) else {
                    return Task::ready(Ok(()));
                };
                let mut command = self.services.unanswered.command();
                let session = cx.entity();
                cx.spawn(async move |_, cx| {
                    Self::wait_until_shown(&session, &mut command, shown, cx).await;
                    Ok(())
                })
            }
            Err(error) => {
                self.fail(&error, cx);
                Task::ready(Err(FieldNotStored))
            }
        }
    }

    /// Waits, as part of `command`, until the parts show the form that `shown` waits for. The
    /// form stands either way, so a wait that fails only shows its error.
    async fn wait_until_shown(
        session: &Entity<Self>,
        command: &mut UnansweredCommand,
        shown: FormShown,
        cx: &mut AsyncApp,
    ) {
        for answer in command.run(shown).await {
            match answer {
                Err(error) if !error.is_silent() => {
                    session.update(cx, |session, cx| session.fail(&error, cx))
                }
                // A cancelled call and a closing runtime end the wait.
                Ok(()) | Err(_) => {}
            }
        }
    }

    /// Stop the reads of the parts and what replaces the form: the editor no longer shows. A
    /// save goes on.
    pub(crate) fn close(&mut self) {
        self.open = false;
        self.reads.clear();
        match self.operation.take() {
            Some(Operation::Replacing { stop } | Operation::Applying { stop, .. }) => stop.abort(),
            saving => self.operation = saving,
        }
    }

    fn fail(&mut self, error: &BridgeError, cx: &mut Context<Self>) {
        tracing::error!(?error, "The release editor could not read or change the release");
        self.failure = error.display_error(self.services.strings.read(cx));
        cx.emit(ReleaseSessionChange::Command);
    }

    /// Holds `form` and points the reads of the parts at it; answers what waits until they
    /// show it. A closed editor has no part left to point or to wait for.
    fn hold(&mut self, form: E::Form, cx: &mut Context<Self>) -> Option<FormShown> {
        self.form = form;
        let shown = self.open.then(|| {
            self.point_reads(cx);
            join_all(self.part_calls.iter().map(|part| (part.form_delivered)()))
        });
        cx.emit(ReleaseSessionChange::Values);
        cx.emit(ReleaseSessionChange::Command);
        shown
    }

    fn point_reads(&mut self, cx: &mut Context<Self>) {
        for index in 0..self.part_calls.len() {
            if let Err(error) = (self.part_calls[index].set_form)(self.form.clone()) {
                self.fail(&error, cx);
            }
        }
    }

    /// Save the form; the session then holds the form opened on what the save wrote. Core
    /// refuses a save that would delete track data unless `accepts_track_data_loss`.
    pub(crate) fn save(
        session: &Entity<Self>,
        writer: &ReleaseFieldWriter,
        accepts_track_data_loss: bool,
        window: &mut Window,
        cx: &mut App,
    ) {
        let editing = session.read(cx).editing.clone();
        let (save, waits) = editing.release_save();
        let stop: Rc<dyn Fn()> = {
            let save = save.clone();
            Rc::new(move || editing.stop_save(&save))
        };
        let reading = session.update(cx, |session, cx| {
            session.subscribe(waits, cx, |session, answered, cx| {
                if let Some(Operation::Saving { waits, .. }) = &mut session.operation {
                    if *waits != answered {
                        *waits = answered;
                        cx.emit(ReleaseSessionChange::Command);
                    }
                }
                Delivery::Changed
            })
        });
        Self::command(
            session,
            writer,
            move |_| Operation::Saving { stop, waits: false, _waits: reading },
            move |editing, form| editing.save(form, accepts_track_data_loss, save),
            |session, answer, cx| match answer {
                Ok(SavedReleaseEdit { album_id, form }) => Answered {
                    shown: session.hold(form, cx),
                    then: Some(ReleaseSessionChange::Saved { album_id }),
                },
                // The person stopped the save as it waited, or the library closed under it:
                // no failure to log or show.
                Err(error) if error.is_silent() => Answered::default(),
                Err(BridgeError::Diagnostic {
                    category: BridgeErrorCategory::TrackDataWouldBeLost,
                    ..
                }) if session.open => Answered {
                    then: Some(ReleaseSessionChange::TrackDataWouldBeLost),
                    ..Answered::default()
                },
                Err(error) => {
                    session.save_failed(&error, cx);
                    Answered::default()
                }
            },
            window,
            cx,
        );
    }

    /// Discard every change: the form opens again on the release as the library holds it.
    pub(crate) fn cancel_changes(
        session: &Entity<Self>,
        writer: &ReleaseFieldWriter,
        window: &mut Window,
        cx: &mut App,
    ) {
        Self::replace(session, writer, |editing, form| editing.open(form.release_id()), window, cx);
    }

    /// Replace the form's values with what the release's files say, unsaved until Save.
    pub(crate) fn reset_to_file_metadata(
        session: &Entity<Self>,
        writer: &ReleaseFieldWriter,
        window: &mut Window,
        cx: &mut App,
    ) {
        Self::replace(session, writer, |editing, form| editing.apply_file_tags(form), window, cx);
    }

    /// Clear the metadata, keeping the tracks' places and the records, unsaved until Save.
    pub(crate) fn clear_metadata(
        session: &Entity<Self>,
        writer: &ReleaseFieldWriter,
        window: &mut Window,
        cx: &mut App,
    ) {
        Self::replace(session, writer, |editing, form| editing.clear(form), window, cx);
    }

    /// Apply the catalog release `link` picks to the form, unsaved until Save.
    pub(crate) fn apply_catalog(
        session: &Entity<Self>,
        writer: &ReleaseFieldWriter,
        link: BridgePressingLink,
        window: &mut Window,
        cx: &mut App,
    ) {
        let CatalogApply { apply, steps } = session.read(cx).editing.catalog_apply();
        let reading = session.update(cx, |session, cx| {
            session.subscribe(steps, cx, |session, answered, cx| {
                if let Some(Operation::Applying { step, .. }) = &mut session.operation {
                    *step = answered;
                    cx.emit(ReleaseSessionChange::Command);
                }
                Delivery::Changed
            })
        });
        Self::command(
            session,
            writer,
            move |stop| Operation::Applying { stop, step: None, _steps: reading },
            move |editing, form| editing.apply_catalog(form, link, apply),
            Self::replaced,
            window,
            cx,
        );
    }

    fn replace(
        session: &Entity<Self>,
        writer: &ReleaseFieldWriter,
        work: impl FnOnce(&E, E::Form) -> ImportAnswer<E::Form> + 'static,
        window: &mut Window,
        cx: &mut App,
    ) {
        Self::command(
            session,
            writer,
            |stop| Operation::Replacing { stop },
            work,
            Self::replaced,
            window,
            cx,
        );
    }

    /// Holds the form that a command answered in place of the one held, or shows why it did
    /// not answer one.
    fn replaced(
        &mut self,
        answer: Result<E::Form, BridgeError>,
        cx: &mut Context<Self>,
    ) -> Answered {
        match answer {
            Ok(form) => Answered { shown: self.hold(form, cx), then: None },
            // A cancelled call or a closing library: no failure to log or show.
            Err(error) if error.is_silent() => Answered::default(),
            Err(error) => {
                self.fail(&error, cx);
                Answered::default()
            }
        }
    }

    /// Runs `work` on the form as `operation`, once the field with the focus has sent its text
    /// and the changes before it have answered. The command does nothing when that text is
    /// refused. `operation` takes what ends the run. The command ends once the parts show the
    /// form it left.
    fn command<T: 'static>(
        session: &Entity<Self>,
        writer: &ReleaseFieldWriter,
        operation: impl FnOnce(AbortHandle) -> Operation,
        work: impl FnOnce(&E, E::Form) -> ImportAnswer<T> + 'static,
        answered: impl FnOnce(&mut Self, Result<T, BridgeError>, &mut Context<Self>) -> Answered
            + 'static,
        window: &mut Window,
        cx: &mut App,
    ) {
        let services = session.read(cx).services.clone();
        let (stop, stopped) = AbortHandle::new_pair();
        session.update(cx, |session, cx| {
            session.operation = Some(operation(stop));
            session.failure = None;
            cx.emit(ReleaseSessionChange::Command);
        });
        let mut command = services.unanswered.command();
        let committed = services.commit.commit_active_edits(cx);
        let (session, writer) = (session.clone(), writer.clone());
        window
            .spawn(cx, async move |cx| {
                if command.run(await_answer(committed)).await.is_err() {
                    // The refused write says why.
                    session.update(cx, |session, cx| {
                        session.operation = None;
                        cx.emit(ReleaseSessionChange::Command);
                    });
                    return;
                }
                let run = cx.update(|window, cx| {
                    let step = move |_: &mut Window, cx: &mut App| {
                        let answer = {
                            let session = session.read(cx);
                            work(&session.editing, session.form.clone())
                        };
                        cx.spawn(async move |cx| {
                            let answer = Abortable::new(answer, stopped);
                            // Without an answer, the editor closed and stopped the run.
                            if let Ok(answer) = command.run(answer).await {
                                // With nothing to wait for, the command ends in the update
                                // that takes its answer.
                                let waits = session.update(cx, |session, cx| {
                                    let Answered { shown, then } = answered(session, answer, cx);
                                    match shown {
                                        Some(shown) => Some((shown, then)),
                                        None => {
                                            session.end_command(then, cx);
                                            None
                                        }
                                    }
                                });
                                if let Some((shown, then)) = waits {
                                    Self::wait_until_shown(&session, &mut command, shown, cx).await;
                                    session.update(cx, |session, cx| session.end_command(then, cx));
                                }
                            }
                            Ok(())
                        })
                    };
                    writer.run(step, window, cx)
                });
                match run {
                    // The queue keeps the run going.
                    Ok(run) => drop(run),
                    Err(error) => warn_unsent_write(&error),
                }
            })
            .detach();
    }

    /// Ends the command under way, then says `then`.
    fn end_command(&mut self, then: Option<ReleaseSessionChange>, cx: &mut Context<Self>) {
        self.operation = None;
        cx.emit(ReleaseSessionChange::Command);
        // A closed editor has nobody left to tell.
        if let Some(then) = then.filter(|_| self.open) {
            cx.emit(then);
        }
    }

    fn save_failed(&mut self, error: &BridgeError, cx: &mut Context<Self>) {
        tracing::error!(?error, "Saving the release failed");
        let strings = self.services.strings.read(cx);
        let failure = error.display_error(strings).map(|failure| {
            failure
                .rewording(|line| text!(strings, Localizable, "Save failed: %@", line).into_owned())
        });
        if self.open {
            self.failure = failure;
            cx.emit(ReleaseSessionChange::Command);
        } else if let Some(failure) = failure {
            let window = self.window;
            self.services.ui.update(cx, |ui, cx| ui.show_error(window, failure, None, cx));
        }
    }
}

/// Stores a part's answer, and says it changed when it differs from the last.
fn take<V: PartialEq, T: EventEmitter<ReleaseSessionChange>>(
    held: &mut Option<V>,
    value: V,
    change: ReleaseSessionChange,
    cx: &mut Context<T>,
) -> Delivery {
    if held.as_ref() == Some(&value) {
        return Delivery::Unchanged;
    }
    *held = Some(value);
    cx.emit(change);
    Delivery::Changed
}
