//! What the import editor's parts do to a candidate. Separate from the views, so what each part
//! sends is exercised without one.

use std::{cell::RefCell, collections::BTreeSet, future::Future, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, strings::Strings, text, BridgeCoverSelection, BridgeError,
    BridgePaneOutcome, BridgeSheetLineId,
};
use bae_gpui_bae_kit_services::{ImportAnswer, PreviewAudio, ReleaseFormChange};
use bae_gpui_bae_kit_store::{await_answer, UnansweredCount};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_import_confirmation::SaveCover;
use bae_gpui_services::{
    app_error_alert::ShowWordedError,
    candidate_pane_state::{CandidatePaneState, FindOnlineSection, PaneMove},
    candidate_picks::CandidatePicks,
    commit_fields::{CommitFields, FieldNotStored, SendFieldTexts, Stored},
    desktop_subscriptions::{move_pane_of, Candidate, ImportSelectionObservation},
    importer::{Importer, ImporterWrites},
    serial_commands::{all_stored, SerialCommands},
};
use futures_util::future::FutureExt;
use gpui::{App, AppContext, Context, Entity, Subscription, Task, Window};

use crate::{
    import_mapping_actions::{
        ImportMappingActions, OpenDocument, ReadingActions, SheetCaptionActions,
        SheetLineChoicesRead, SheetLineSource,
    },
    sheet_line_read::SheetLineRead,
    AuditionActions, ReleaseFieldWriter,
};

/// Shows a candidate's document: the candidate's key, the file's name, then its file id.
pub type OpenDocumentOfCandidate = Rc<dyn Fn(Vec<u8>, String, String, &mut Window, &mut App)>;

/// Opens a candidate's picture: the candidate's key, then the file's id.
pub type OpenImagesOfCandidate = Rc<dyn Fn(Vec<u8>, String, &mut Window, &mut App)>;

/// Looks a candidate's covers up.
type CoverRefresh = Rc<dyn Fn() -> ImportAnswer<()>>;

/// The services the import editor's actions drive.
pub struct ImportMappingServices<I: Importer, P: PreviewAudio> {
    importer: Arc<I>,
    /// The candidate pane, whose state a command moves.
    pane: Entity<ImportSelectionObservation>,
    /// The metadata picks, which read a candidate's file tags into its draft.
    picks: Entity<CandidatePicks<I>>,
    /// Stores the text of the field with the focus before a command replaces what it edits.
    commit: CommitFields,
    /// The writes of each folder's draft and cover, which the import list shares.
    writes: ImporterWrites,
    preview_audio: Arc<P>,
    /// Shows a candidate's document (a log, a text file, a track sheet) in the viewer.
    open_document: OpenDocumentOfCandidate,
    /// Shows the folder's images in the lightbox at the image the person clicked.
    open_images: OpenImagesOfCandidate,
    /// Tells the person about a failed call, in words the flow chose around core's.
    on_error: ShowWordedError,
    strings: Entity<Strings>,
    unanswered: UnansweredCount,
}

impl<I: Importer, P: PreviewAudio> ImportMappingServices<I, P> {
    pub fn new(
        importer: Arc<I>,
        pane: Entity<ImportSelectionObservation>,
        picks: Entity<CandidatePicks<I>>,
        commit: CommitFields,
        writes: ImporterWrites,
        preview_audio: Arc<P>,
        open_document: OpenDocumentOfCandidate,
        open_images: OpenImagesOfCandidate,
        on_error: ShowWordedError,
        strings: Entity<Strings>,
        unanswered: UnansweredCount,
    ) -> Self {
        Self {
            importer,
            pane,
            picks,
            commit,
            writes,
            preview_audio,
            open_document,
            open_images,
            on_error,
            strings,
            unanswered,
        }
    }
}

impl<I: Importer, P: PreviewAudio> ImportMappingServices<I, P> {
    /// Tells `view` when the selected candidate's reads change.
    pub(crate) fn observe_selection<V: 'static>(
        &self,
        window: &mut Window,
        cx: &mut Context<V>,
        mut changed: impl FnMut(&mut V, &mut Window, &mut Context<V>) + 'static,
    ) -> Subscription {
        cx.observe_in(&self.pane, window, move |view, _, window, cx| changed(view, window, cx))
    }

    /// Tells `view` when a pick starts or ends.
    pub(crate) fn observe_picks<V: 'static>(
        &self,
        cx: &mut Context<V>,
        mut changed: impl FnMut(&mut V, &mut Context<V>) + 'static,
    ) -> Subscription {
        cx.observe(&self.picks, move |view, _, cx| changed(view, cx))
    }

    /// The reads of the candidate the pane shows, and where its pane stands.
    pub(crate) fn shown(&self, cx: &App) -> Option<(Candidate, Entity<CandidatePaneState>)> {
        let pane = self.pane.read(cx);
        let reads = pane.shown(cx)?.clone();
        let state = pane.state().expect("a candidate the pane shows has a pane state");
        Some((reads, state.clone()))
    }

    /// The read of what a `FILE` line of the shown candidate's sheets can play from, for the
    /// menus in `stack`.
    pub(crate) fn sheet_line_read(
        &self,
        stack: Entity<Presentations>,
        cx: &mut App,
    ) -> Entity<SheetLineRead> {
        let (pane, unanswered) = (self.pane.clone(), self.unanswered.clone());
        cx.new(|cx| SheetLineRead::new(stack, pane, unanswered, cx))
    }

    /// Whether the candidate at `key` is the one selected.
    pub(crate) fn is_selected(&self, key: &[u8], cx: &App) -> bool {
        self.pane.read(cx).is_selected(key)
    }

    /// Whether a pick for the candidate at `key` waits for its answer.
    pub(crate) fn is_applying(&self, key: &[u8], cx: &App) -> bool {
        self.picks.read(cx).is_applying(key)
    }
}

/// The words around core's line in a failure.
type Say = Box<dyn FnOnce(&Strings, &str) -> String>;

/// What the import editor's controls do to a candidate.
pub enum ImportMappingFlow {}

impl ImportMappingFlow {
    /// Moves the pane as the person asked. Moving starts nothing.
    pub fn move_pane<I: Importer, P: PreviewAudio>(
        pane_move: PaneMove,
        key: &[u8],
        services: &ImportMappingServices<I, P>,
        cx: &mut App,
    ) {
        move_pane_of(&services.pane, key, pane_move, cx);
    }

    /// Shows identification's results for this candidate. Core decides what that takes: the
    /// stored verdict as it stood, picked row and all, when there is one, and a run started when
    /// there is none.
    pub fn identify<I: Importer, P: PreviewAudio>(
        key: Vec<u8>,
        services: &ImportMappingServices<I, P>,
        cx: &mut App,
    ) {
        // Stored before the pane leaves the draft, and the field with it.
        let committed = (services.commit)(cx);
        let pane = services.pane.clone();
        let moved = cx.spawn(async move |cx| {
            committed.await?;
            let pane_move = PaneMove::Open(FindOnlineSection::Automatic);
            cx.update(|cx| move_pane_of(&pane, &key, pane_move, cx));
            Ok::<_, FieldNotStored>(key)
        });
        let importer = services.importer.clone();
        let command = async move {
            let key = await_answer(moved).await?;
            importer.identify_automatically(key).await
        };
        Self::send(services, command, as_is, cx).detach();
    }

    /// Replaces the draft with what the candidate's own files say. The tags are read and applied
    /// in one command.
    pub fn reset_to_file_metadata<I: Importer, P: PreviewAudio>(
        key: Vec<u8>,
        services: &Rc<ImportMappingServices<I, P>>,
        window: &Window,
        cx: &mut App,
    ) {
        let Some(audio) = services.pane.read(cx).audio_of(&key, cx) else {
            tracing::debug!("The pane no longer shows the candidate to reset");
            return;
        };
        let picks = services.picks.clone();
        let folder = key.clone();
        Self::replace(
            &services.commit,
            &services.writes,
            &folder,
            window,
            cx,
            move |before, cx| {
                picks.update(cx, |picks, cx| picks.read_file_tags(key, audio, before, cx))
            },
        );
    }

    /// Empties the draft's metadata.
    pub fn clear_metadata<I: Importer, P: PreviewAudio>(
        key: Vec<u8>,
        services: &Rc<ImportMappingServices<I, P>>,
        window: &Window,
        cx: &mut App,
    ) {
        let services = services.clone();
        let (commit, writes) = (services.commit.clone(), services.writes.clone());
        let folder = key.clone();
        Self::replace(&commit, &writes, &folder, window, cx, move |before, cx| {
            let importer = services.importer.clone();
            let command = async move {
                await_answer(before).await?;
                importer.clear_candidate_metadata(key).await.map(|_| ())
            };
            let sent = Self::send(&services, command, could_not_save, cx);
            cx.spawn(async move |_| sent.await.ok_or(FieldNotStored))
        });
    }

    /// Unlinks the candidate from its release. The pane states why core refused, from what core
    /// stored, and the draft stays as it is.
    pub fn unlink<I: Importer, P: PreviewAudio>(
        key: Vec<u8>,
        services: &Rc<ImportMappingServices<I, P>>,
        window: &Window,
        cx: &mut App,
    ) {
        let services = services.clone();
        let (commit, writes) = (services.commit.clone(), services.writes.clone());
        let folder = key.clone();
        Self::replace(&commit, &writes, &folder, window, cx, move |before, cx| {
            Self::change(&services, key, ReleaseFormChange::Unlinked, before, cx)
        });
    }

    /// Asks core for `command`, which replaces what the fields and cover of the folder at `key`
    /// show, after the text of the field with the focus, the changes sent before it and the
    /// covers dropped or picked before it, and gives it a place among the changes, where commit
    /// requests and later changes wait for it. `command` takes the task that answers whether core
    /// stored what came before, and answers whether core did what it asks.
    pub(crate) fn replace(
        commit: &CommitFields,
        writes: &ImporterWrites,
        key: &[u8],
        window: &Window,
        cx: &mut App,
        command: impl FnOnce(Task<Stored>, &mut App) -> Task<Stored> + 'static,
    ) {
        let draft = writes.draft_writes.of(key);
        let (drafts, covers) = (draft.clone(), writes.cover_writes.of(key));
        Self::replace_behind(
            commit,
            window,
            cx,
            move || all_stored([drafts.drain(), covers.drain()]),
            // The fields' writes are among the folder's, so `before` answers for them.
            move |_, before, cx| vec![(draft, command(before, cx))],
        );
    }

    /// Runs `action`, which replaces the drafts of the folders at `keys`, as one change to each
    /// of them, after the text of the field with the focus and the changes and covers of those
    /// folders sent before it. `action` takes the task that answers, once core has answered
    /// those changes too, whether core stored the text, and the keys of the folders of which it
    /// refused one of those changes. `action` answers the keys of the folders core did not change.
    /// The commit requests and later changes of each folder at `keys` wait for that answer, and
    /// take a folder among those keys as a refused change.
    pub fn replace_drafts(
        send_texts: &SendFieldTexts,
        writes: &ImporterWrites,
        keys: Vec<Vec<u8>>,
        window: &Window,
        cx: &mut App,
        action: impl FnOnce(Task<(Stored, BTreeSet<Vec<u8>>)>, &mut App) -> Task<Vec<Vec<u8>>> + 'static,
    ) {
        let (folders, replacing) = (writes.clone(), keys.clone());
        let ahead = move || folders.drain_changes(&replacing);
        let writes = writes.clone();
        Self::replace_behind(send_texts, window, cx, ahead, move |sent, ahead, cx| {
            let before = cx.spawn(async move |_| {
                let refused = ahead.await;
                (sent.answered().await, refused)
            });
            let answered = action(before, cx).shared();
            let replaced = keys.into_iter().map(|key| {
                let draft = writes.draft_writes.of(&key);
                let answered = answered.clone();
                let change = cx.spawn(async move |_| {
                    if answered.await.contains(&key) {
                        Err(FieldNotStored)
                    } else {
                        Ok(())
                    }
                });
                (draft, change)
            });
            replaced.collect()
        });
    }

    /// Asks core for `command`, which replaces what folders' fields and covers show, after the
    /// text of the field with the focus and the writes sent before it that `ahead` waits for.
    /// `command` takes what `commit` answers for the field and the task that gives the answer of
    /// `ahead`, and answers, for each folder it replaces, the writes of its draft with whether
    /// core did what it asks there. The command gets a place among those writes, where commit
    /// requests and later changes wait for it.
    fn replace_behind<T: 'static, A: Future + 'static>(
        commit: &Rc<dyn Fn(&mut App) -> T>,
        window: &Window,
        cx: &mut App,
        ahead: impl FnOnce() -> A + 'static,
        command: impl FnOnce(T, Task<A::Output>, &mut App) -> Vec<(SerialCommands, Task<Stored>)>
            + 'static,
    ) {
        Self::behind_field(commit, window, cx, move |field, window, cx| {
            // Called before the command joins the writes, so that it does not wait for itself.
            let sent = ahead();
            let before = cx.spawn(async move |_| sent.await);
            for (draft, answered) in command(field, before, cx) {
                drop(draft.push(move |_, _| answered, window, cx));
            }
        });
    }

    /// Calls `send`, which puts a change among a folder's writes, once the field with the focus
    /// has sent its text there. `send` takes what `commit` answers. A `commit` that waits for
    /// the folder's changes waits for the change `send` puts among them too, so that change
    /// does not wait for the answer.
    fn behind_field<T: 'static>(
        commit: &Rc<dyn Fn(&mut App) -> T>,
        window: &Window,
        cx: &mut App,
        send: impl FnOnce(T, &mut Window, &mut App) + 'static,
    ) {
        let field = commit(cx);
        // The field takes the commit request before this runs.
        window.defer(cx, move |window, cx| send(field, window, cx));
    }

    /// Asks core to make `cover` the cover of the candidate at `key`, once core has answered the
    /// writes of the candidate's draft that it has not answered at this call. Make it at the
    /// person's press: a write asked for later can wait for this cover, which must not wait for
    /// that write.
    pub(crate) fn cover_write<I: Importer, P: PreviewAudio>(
        key: Vec<u8>,
        cover: BridgeCoverSelection,
        services: &ImportMappingServices<I, P>,
    ) -> impl Future<Output = Result<(), BridgeError>> + 'static {
        let drafts = services.writes.draft_writes.of(&key).drain();
        let importer = services.importer.clone();
        async move {
            // A refused write stops no cover, which depends on none of what it would have stored.
            let (Ok(()) | Err(FieldNotStored)) = await_answer(drafts).await;
            importer.set_candidate_cover(key, cover).await
        }
    }

    /// Sends `write`, the [`Self::cover_write`] of a dropped picture, and tells the person why
    /// core refused it.
    pub(crate) fn send_dropped_cover<I: Importer, P: PreviewAudio>(
        write: impl Future<Output = Result<(), BridgeError>> + 'static,
        services: &ImportMappingServices<I, P>,
        cx: &mut App,
    ) -> Task<Stored> {
        let sent = Self::send(services, write, could_not_change_cover, cx);
        cx.spawn(async move |_| sent.await.ok_or(FieldNotStored))
    }

    /// What the Change cover sheet of the candidate at `key` asks of core: to look its covers up,
    /// and to store the one the person picks, which takes its turn among the folder's covers.
    pub(crate) fn cover_calls<I: Importer, P: PreviewAudio>(
        key: Vec<u8>,
        services: &Rc<ImportMappingServices<I, P>>,
    ) -> (CoverRefresh, SaveCover) {
        let (importer, candidate) = (services.importer.clone(), key.clone());
        let refresh = Rc::new(move || -> ImportAnswer<()> {
            Box::pin(importer.clone().refresh_candidate_covers(candidate.clone()))
        });
        let services = services.clone();
        let save = Rc::new(move |cover, window: &mut Window, cx: &mut App| -> ImportAnswer<()> {
            let write = Self::cover_write(key.clone(), cover, &services);
            // Core's error, for the sheet to show: the queue keeps only whether core stored it.
            let refusal = Rc::new(RefCell::new(None));
            let (refused, unanswered) = (refusal.clone(), services.unanswered.clone());
            let send = move |_: &mut Window, cx: &mut App| {
                let mut sent = unanswered.command();
                cx.spawn(async move |_| {
                    sent.run(write).await.map_err(|error| {
                        refused.replace(Some(error));
                        FieldNotStored
                    })
                })
            };
            let stored = services.writes.cover_writes.of(&key).push(send, window, cx);
            Box::pin(async move {
                await_answer(stored).await.map_err(|FieldNotStored| {
                    // With no error of core's, the write never ran: the window had closed.
                    refusal.take().unwrap_or(BridgeError::Cancelled)
                })
            })
        });
        (refresh, save)
    }

    /// Runs `then` once the field with the focus is stored and no change to the folder is
    /// unanswered, the changes made while this waits included, while the caller keeps the task.
    /// A refused one of them runs nothing.
    pub(crate) fn after_commit<I: Importer, P: PreviewAudio>(
        services: &ImportMappingServices<I, P>,
        window: &Window,
        cx: &mut App,
        then: impl FnOnce(&mut Window, &mut App) + 'static,
    ) -> Task<()> {
        let committed = (services.commit)(cx);
        let mut sent = services.unanswered.command();
        window.spawn(cx, async move |cx| {
            if sent.run(await_answer(committed)).await.is_ok() {
                // A closed window has no pane left to act for.
                if let Err(closed) = cx.update(then) {
                    tracing::debug!("No window to import in: {closed}");
                }
            }
        })
    }

    /// What a pane that sends no change opens and plays of the candidate at `key`.
    pub(crate) fn reading_actions<I: Importer, P: PreviewAudio>(
        key: Vec<u8>,
        services: &Rc<ImportMappingServices<I, P>>,
    ) -> ReadingActions {
        let open_services = services.clone();
        let (images_services, images_key) = (services.clone(), key.clone());
        let preview_services = services.clone();
        let stop_services = services.clone();
        ReadingActions {
            open_document: Rc::new(move |name, file_id, window, cx| {
                (open_services.open_document)(key.clone(), name, file_id, window, cx);
            }),
            open_images: Rc::new(move |file_id, window, cx| {
                (images_services.open_images)(images_key.clone(), file_id, window, cx);
            }),
            audition: AuditionActions {
                preview: Rc::new(move |target, cx| {
                    if let Err(error) = preview_services.preview_audio.preview_play(target) {
                        let strings = preview_services.strings.read(cx);
                        if let Some(failure) = error.display_error(strings) {
                            (preview_services.on_error)(failure, cx);
                        }
                    }
                }),
                stop_preview: Rc::new(move |_| stop_services.preview_audio.preview_stop()),
            },
        }
    }

    /// A writer of changes to the candidate at `key`, in turn with the other writes of its
    /// draft.
    pub(crate) fn writer<I: Importer, P: PreviewAudio>(
        key: Vec<u8>,
        services: &Rc<ImportMappingServices<I, P>>,
    ) -> ReleaseFieldWriter {
        let draft = services.writes.draft_writes.of(&key);
        let services = services.clone();
        ReleaseFieldWriter::over(draft, move |change, _, cx| {
            Self::change(&services, key.clone(), change, Task::ready(Ok(())), cx)
        })
    }

    /// The editor's actions on the candidate at `key`, whose changes go through `writer` and
    /// whose `FILE` lines' choices `lines` reads.
    pub(crate) fn actions<I: Importer, P: PreviewAudio>(
        key: Vec<u8>,
        writer: ReleaseFieldWriter,
        lines: &Entity<SheetLineRead>,
        services: &Rc<ImportMappingServices<I, P>>,
    ) -> ImportMappingActions {
        let ReadingActions { open_document, open_images, audition } =
            Self::reading_actions(key.clone(), services);
        let sheet_caption = Self::sheet_caption(key, open_document, &writer, lines, services);
        ImportMappingActions { writer, sheet_caption, open_images, audition }
    }

    fn sheet_caption<I: Importer, P: PreviewAudio>(
        key: Vec<u8>,
        open: OpenDocument,
        writer: &ReleaseFieldWriter,
        lines: &Entity<SheetLineRead>,
        services: &Rc<ImportMappingServices<I, P>>,
    ) -> SheetCaptionActions {
        let lines = lines.clone();
        let choices = SheetLineChoicesRead {
            read: Rc::new(move |menu, sheet_id, file_reference, take, cx| {
                let candidate_key = key.clone();
                let line = BridgeSheetLineId { candidate_key, sheet_id, file_reference };
                lines.update(cx, |lines, cx| lines.read(menu, line, take, cx))
            }),
            show_details: services.on_error.clone(),
        };
        let (place_commit, place_writer) = (services.commit.clone(), writer.clone());
        let (bind_commit, bind_writer) = (services.commit.clone(), writer.clone());
        SheetCaptionActions {
            open,
            place: Rc::new(move |sheet_file_id, place, window, cx| {
                let change = ReleaseFormChange::SheetPlace { sheet_file_id, place };
                Self::change_sheet(&place_commit, &place_writer, change, window, cx);
            }),
            bind: Rc::new(move |sheet_file_id, file_reference, audio_file_id, window, cx| {
                let change =
                    ReleaseFormChange::SheetFile { sheet_file_id, file_reference, audio_file_id };
                Self::change_sheet(&bind_commit, &bind_writer, change, window, cx);
            }),
            choices: SheetLineSource::Read(choices),
        }
    }

    /// Sends a sheet's `change` through `writer`, whose changes commit requests wait for. A place
    /// and a binding change which tracks the folder's audio makes, so the text of the field with
    /// the focus is stored first, while its row is still there, and a refused text keeps the
    /// change from being made.
    fn change_sheet(
        commit: &CommitFields,
        writer: &ReleaseFieldWriter,
        change: ReleaseFormChange,
        window: &Window,
        cx: &mut App,
    ) {
        let writer = writer.clone();
        Self::behind_field(commit, window, cx, move |_, window, cx| {
            writer.send_if_stored(change, window, cx)
        });
    }

    /// The folders the candidate at `key` is read from, as core lists them; `None` when it
    /// can't, which the person is told.
    pub(crate) fn source_folders<I: Importer, P: PreviewAudio>(
        key: Vec<u8>,
        services: &ImportMappingServices<I, P>,
        cx: &mut App,
    ) -> Task<Option<Vec<Vec<u8>>>> {
        let command = services.importer.clone().candidate_source_folders(key);
        Self::send(services, command, as_is, cx)
    }

    /// Stores one change to the candidate at `key` once `before` stores the field.
    fn change<I: Importer, P: PreviewAudio>(
        services: &ImportMappingServices<I, P>,
        key: Vec<u8>,
        change: ReleaseFormChange,
        before: Task<Stored>,
        cx: &mut App,
    ) -> Task<Stored> {
        let say = failure_words(&change);
        let importer = services.importer.clone();
        let command = async move {
            await_answer(before).await?;
            let stored = match change {
                ReleaseFormChange::Field { field, value } => {
                    importer.set_candidate_edit_field(key, field, value).await
                }
                ReleaseFormChange::Labels(changes) => {
                    importer.change_candidate_labels(key, changes).await
                }
                ReleaseFormChange::Barcodes(changes) => {
                    importer.change_candidate_barcodes(key, changes).await
                }
                ReleaseFormChange::PressingFact(fact) => {
                    importer.set_candidate_pressing_fact(key, fact).await
                }
                ReleaseFormChange::AlbumPeople(edit) => {
                    importer.edit_candidate_album_people(key, edit).await
                }
                ReleaseFormChange::Track { id, file, change } => {
                    importer.change_candidate_track(key, id, file, change).await
                }
                ReleaseFormChange::Album(pick) => importer.set_candidate_album(key, pick).await,
                ReleaseFormChange::SheetPlace { sheet_file_id, place } => {
                    importer.set_sheet_place(key, sheet_file_id, place).await
                }
                ReleaseFormChange::SheetFile { sheet_file_id, file_reference, audio_file_id } => {
                    importer
                        .set_sheet_binding(key, sheet_file_id, file_reference, audio_file_id)
                        .await
                }
                ReleaseFormChange::Unlinked => return importer.unlink_candidate_release(key).await,
            };
            stored.map(|()| BridgePaneOutcome::Done)
        };
        let sent = Self::send(services, command, say, cx);
        cx.spawn(async move |_| match sent.await {
            Some(BridgePaneOutcome::Done) => Ok(()),
            Some(BridgePaneOutcome::Failed) | None => Err(FieldNotStored),
        })
    }

    /// Runs a command the person asked for, counted until it ends, and tells the person why it
    /// failed, in the words `say` puts around core's line. Answers what core did, or `None` when
    /// it failed.
    fn send<I: Importer, P: PreviewAudio, T: 'static>(
        services: &ImportMappingServices<I, P>,
        command: impl Future<Output = Result<T, BridgeError>> + 'static,
        say: impl FnOnce(&Strings, &str) -> String + 'static,
        cx: &mut App,
    ) -> Task<Option<T>> {
        let mut sent = services.unanswered.command();
        let strings = services.strings.clone();
        let on_error = services.on_error.clone();
        cx.spawn(async move |cx| {
            let error = match sent.run(command).await {
                Ok(value) => return Some(value),
                Err(error) => error,
            };
            if !matches!(error, BridgeError::Cancelled | BridgeError::ShuttingDown) {
                cx.update(|cx| {
                    let strings = strings.read(cx);
                    let failure = error
                        .display_error(strings)
                        .map(|failure| failure.rewording(|line| say(strings, line)));
                    if let Some(failure) = failure {
                        on_error(failure, cx);
                    }
                });
            }
            None
        })
    }
}

/// The words the Mac puts around core's line when a change fails.
fn failure_words(change: &ReleaseFormChange) -> Say {
    match change {
        ReleaseFormChange::Field { .. }
        | ReleaseFormChange::Labels(_)
        | ReleaseFormChange::Barcodes(_)
        | ReleaseFormChange::PressingFact(_)
        | ReleaseFormChange::AlbumPeople(_)
        | ReleaseFormChange::Album(_) => Box::new(could_not_save),
        ReleaseFormChange::Track { .. } => Box::new(|strings: &Strings, line: &str| {
            text!(strings, Localizable, "Could not change that track: %@", line).into_owned()
        }),
        ReleaseFormChange::SheetPlace { sheet_file_id, .. } => {
            let sheet = sheet_file_id.clone();
            Box::new(move |strings: &Strings, line: &str| {
                text!(
                    strings,
                    Localizable,
                    "Could not change which side or disc %@ is on: %@",
                    sheet.as_str(),
                    line
                )
                .into_owned()
            })
        }
        ReleaseFormChange::SheetFile { sheet_file_id, .. } => {
            let sheet = sheet_file_id.clone();
            Box::new(move |strings: &Strings, line: &str| {
                text!(
                    strings,
                    Localizable,
                    "Could not change what %@ describes: %@",
                    sheet.as_str(),
                    line
                )
                .into_owned()
            })
        }
        ReleaseFormChange::Unlinked => Box::new(as_is),
    }
}

fn could_not_change_cover(strings: &Strings, line: &str) -> String {
    text!(strings, Localizable, "Could not change the cover: %@", line).into_owned()
}

fn as_is(_: &Strings, line: &str) -> String {
    line.to_owned()
}

fn could_not_save(strings: &Strings, line: &str) -> String {
    text!(strings, Localizable, "Could not save that change: %@", line).into_owned()
}
