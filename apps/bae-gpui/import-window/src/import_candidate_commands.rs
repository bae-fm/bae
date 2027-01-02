//! The commands of the import list, a row's menu, the pane for several folders and the pane's
//! *Import*.

use std::{
    collections::{BTreeSet, HashMap},
    future::Future,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, path_from_bytes, strings::Strings, text, BridgeCandidateAction,
    BridgeError, BridgeFolderReleaseDecisionKey, BridgeWatchedFolder,
};
use bae_gpui_bae_kit_store::{await_answer, UnansweredCount};
use bae_gpui_services::{
    commit_fields::SendFieldTexts,
    import_candidate_action_offer::ImportCandidateActionOffer,
    import_candidate_combine_action::ImportCandidateCombineAction,
    import_selection::ImportSelection,
    importer::{Importer, ImporterWrites},
    ui_store::{run_command, show_error, show_reworded_error, UiStore},
};
use gpui::{App, Entity, Task, Window};

mod commit_editing;

/// Shows the folder at a path in the system's file manager.
pub type RevealFolder = Rc<dyn Fn(&Path, &mut App)>;

/// What one of the import screen's candidate commands acts on.
#[derive(PartialEq, Eq, Hash)]
enum ImportTaskKey {
    /// A write to one candidate, by its key.
    Candidate(Vec<u8>),
    /// Revealing one candidate's folders.
    RevealSources(Vec<u8>),
    /// Reading every release below a folder as one.
    CombineFolder(BridgeFolderReleaseDecisionKey),
    /// Revealing the selection's folders.
    RevealSelection,
    /// Reading the watched folder at coven's bytes for its path again.
    RefreshFolder(Vec<u8>),
    /// Stopping the watch of the folder at coven's bytes for its path, which leaves a read of it
    /// to end and turn its menu line back on.
    RemoveFolder(Vec<u8>),
    /// Taking every candidate off the identification queue.
    CancelIdentification,
    /// Cancelling every import that has not begun writing its release.
    CancelImports,
}

/// The candidate commands of one import screen. A repeated command cancels the one it replaces,
/// and one run over the selection goes at a time. The view drops the commands as the person
/// leaves it, which ends the reads that reveal folders and leaves the writes running.
pub struct ImportCandidateCommands<I: Importer> {
    importer: Arc<I>,
    selection: Entity<ImportSelection>,
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
    /// Sends the text of the field with the focus before a command.
    send_texts: SendFieldTexts,
    /// The writes of each folder's draft and cover, which the folder's pane shares.
    writes: ImporterWrites,
    reveal: RevealFolder,
    unanswered: UnansweredCount,
    tasks: HashMap<ImportTaskKey, Task<()>>,
}

impl<I: Importer> ImportCandidateCommands<I> {
    pub fn new(
        importer: Arc<I>,
        selection: Entity<ImportSelection>,
        ui: Entity<UiStore>,
        strings: Entity<Strings>,
        send_texts: SendFieldTexts,
        writes: ImporterWrites,
        reveal: RevealFolder,
        unanswered: UnansweredCount,
    ) -> Self {
        Self {
            importer,
            selection,
            ui,
            strings,
            send_texts,
            writes,
            reveal,
            unanswered,
            tasks: HashMap::new(),
        }
    }

    /// Runs an action the selection or a row's menu offers. One that replaces what a person may
    /// have chosen sends nothing and comes back as the question the window asks, whose yes calls
    /// [`Self::perform`].
    #[must_use]
    pub fn request(
        &mut self,
        offer: ImportCandidateActionOffer,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<ImportCandidateActionOffer> {
        if !offer.enabled {
            return None;
        }
        if offer.needs_confirmation() {
            return Some(offer);
        }
        self.perform(offer, window, cx);
        None
    }

    /// Every action runs over the selected rows, so a row's own action first makes that row the
    /// selection.
    pub fn perform(
        &mut self,
        offer: ImportCandidateActionOffer,
        window: &mut Window,
        cx: &mut App,
    ) {
        if let (BridgeCandidateAction::RevealFolder, Some(key)) = (offer.action, &offer.row_key) {
            self.reveal_candidate_sources(key.clone(), window, cx);
            return;
        }
        // One run over the selection at a time; the pane shows it running.
        if self.selection.read(cx).is_running() {
            return;
        }
        if let Some(key) = offer.row_key {
            let row = BTreeSet::from([key]);
            if !self.selection.update(cx, |selection, cx| selection.select_only(row, cx)) {
                return;
            }
        }
        let keys: Vec<_> = self.selection.read(cx).keys().iter().cloned().collect();
        let id = window.window_handle().window_id();
        match offer.action {
            BridgeCandidateAction::Combine => {
                let committed = self.commit_and_end_editing_over(keys, id, cx);
                ImportCandidateCombineAction::run(&self.selection, &self.ui, committed, cx);
            }
            BridgeCandidateAction::RevealFolder => self.reveal_selection_sources(window, cx),
            action @ (BridgeCandidateAction::ResetToFileMetadata
            | BridgeCandidateAction::ClearMetadata) => {
                let selection = self.selection.clone();
                self.change_drafts(keys, window, cx, move |before, cx| {
                    selection
                        .update(cx, |selection, cx| selection.run_answering(action, before, cx))
                });
            }
            action @ BridgeCandidateAction::Import => {
                let committed = self.commit_and_end_editing_to_import(keys, id, cx);
                self.selection.update(cx, |selection, cx| selection.run(action, committed, cx));
            }
            action @ (BridgeCandidateAction::Identify
            | BridgeCandidateAction::CancelIdentification
            | BridgeCandidateAction::CancelImport
            | BridgeCandidateAction::RetryIdentification
            | BridgeCandidateAction::Separate
            | BridgeCandidateAction::Skip
            | BridgeCandidateAction::Restore) => {
                let committed = self.commit_and_end_editing_over(keys, id, cx);
                self.selection.update(cx, |selection, cx| selection.run(action, committed, cx));
            }
        }
    }

    /// Shows the folders the release at `key` is read from.
    pub fn reveal_candidate_sources(&mut self, key: Vec<u8>, window: &Window, cx: &mut App) {
        let folders = self.importer.clone().candidate_source_folders(key.clone());
        self.reveal_folders(ImportTaskKey::RevealSources(key), folders, window, cx);
    }

    /// Shows every selected folder.
    fn reveal_selection_sources(&mut self, window: &Window, cx: &mut App) {
        match self.selection.read(cx).source_folders() {
            Ok(folders) => {
                self.reveal_folders(ImportTaskKey::RevealSelection, folders, window, cx);
            }
            Err(error) => {
                let window = window.window_handle().window_id();
                show_error(&self.ui, &self.strings, window, &error, None, cx);
            }
        }
    }

    fn reveal_folders(
        &mut self,
        task: ImportTaskKey,
        folders: impl Future<Output = Result<Vec<Vec<u8>>, BridgeError>> + 'static,
        window: &Window,
        cx: &mut App,
    ) {
        let reveal = self.reveal.clone();
        let paths = async move {
            let paths = folders.await?.into_iter().map(path_from_bytes);
            paths.collect::<Result<Vec<PathBuf>, _>>()
        };
        self.start(task, window, cx, paths, move |folders, cx| {
            for folder in &folders {
                reveal(folder, cx);
            }
        });
    }

    /// Reads the release at `key` as the folders it is made of: a broken combined row's *Keep as
    /// separate releases*.
    pub fn separate_candidate(&mut self, key: Vec<u8>, window: &mut Window, cx: &mut App) {
        let id = window.window_handle().window_id();
        let committed = self.commit_and_end_editing_over(vec![key.clone()], id, cx);
        let importer = self.importer.clone();
        let candidate = key.clone();
        let separate = async move {
            await_answer(committed).await?;
            importer.separate_candidate(candidate).await
        };
        self.start(ImportTaskKey::Candidate(key), window, cx, separate, |(), _| {});
    }

    /// Reads the release at `key`, which the pane shows, as the folders it is made of: the pane's
    /// *Keep as separate releases*. [`ImportSelection`] selects the releases it returns.
    pub fn separate_shown_candidate(&mut self, key: Vec<u8>, window: &Window, cx: &mut App) {
        let id = window.window_handle().window_id();
        let committed = self.commit_and_end_editing_over(vec![key.clone()], id, cx);
        self.selection.update(cx, |selection, cx| selection.separate(key, committed, cx));
    }

    /// Reads every release below the folder `key` names as one: a group header's *Combine as one
    /// release*. The release it makes is selected and revealed.
    pub fn combine_folder(
        &mut self,
        key: BridgeFolderReleaseDecisionKey,
        window: &mut Window,
        cx: &mut App,
    ) {
        let committed = self.commit_and_end_editing_before_combining_folder(cx);
        let importer = self.importer.clone();
        let ui = self.ui.clone();
        let folder = key.clone();
        let task = ImportTaskKey::CombineFolder(key);
        let combine = async move {
            await_answer(committed).await?;
            importer.combine_folder(folder).await
        };
        self.start(task, window, cx, combine, move |release, cx| {
            ui.update(cx, |ui, cx| ui.reveal_import_candidate_if_importing(release, cx));
        });
    }

    /// Reads the watched folder again. Its menu line is off until the read ends, and a failure
    /// names the folder.
    pub fn refresh_watched_folder(
        &mut self,
        folder: BridgeWatchedFolder,
        window: &Window,
        cx: &mut App,
    ) {
        let BridgeWatchedFolder { path, path_text, name } = folder;
        let (ui, strings) = (self.ui.clone(), self.strings.clone());
        ui.update(cx, |ui, cx| ui.set_watched_folder_refreshing(path.clone(), true, cx));
        let refresh = self.importer.clone().refresh_watched_folder(path.clone());
        let task = ImportTaskKey::RefreshFolder(path.clone());
        let id = window.window_handle().window_id();
        let answered = async move { Ok(refresh.await) };
        self.start(task, window, cx, answered, move |answer, cx| {
            ui.update(cx, |ui, cx| ui.set_watched_folder_refreshing(path, false, cx));
            let Err(error) = answer else { return };
            let shown = {
                let strings = strings.read(cx);
                let context = format!("{name} ({path_text})");
                error.display_error(strings).map(|error| error.adding_context(&context, strings))
            };
            if let Some(shown) = shown {
                ui.update(cx, |ui, cx| ui.show_error(id, shown, None, cx));
            }
        });
    }

    /// Stops watching the folder at `path`.
    pub fn remove_watched_folder(&mut self, path: Vec<u8>, window: &Window, cx: &mut App) {
        let (ui, strings) = (self.ui.clone(), self.strings.clone());
        let remove = self.importer.clone().remove_watched_folder(path.clone());
        let id = window.window_handle().window_id();
        let answered = async move { Ok(remove.await) };
        let task = ImportTaskKey::RemoveFolder(path);
        self.start(task, window, cx, answered, move |answer, cx| {
            let Err(error) = answer else { return };
            let removing = |strings: &Strings, line: &str| {
                text!(strings, Localizable, "Could not remove folder: %@", line).into_owned()
            };
            show_reworded_error(&ui, &strings, id, &error, None, removing, cx);
        });
    }

    /// Shows the watched folder or the group's folder at coven's bytes for its path.
    pub fn show_folder(&self, path: &[u8], window: &Window, cx: &mut App) {
        match path_from_bytes(path.to_vec()) {
            Ok(folder) => (self.reveal)(&folder, cx),
            Err(error) => {
                let window = window.window_handle().window_id();
                show_error(&self.ui, &self.strings, window, &error, None, cx);
            }
        }
    }

    /// Takes every candidate off the identification queue.
    pub fn cancel_all_identification(&mut self, window: &Window, cx: &mut App) {
        let cancel = self.importer.clone().cancel_all_identification();
        self.start(ImportTaskKey::CancelIdentification, window, cx, cancel, |(), _| {});
    }

    /// Cancels every import that has not begun writing its release.
    pub fn cancel_all_imports(&mut self, window: &Window, cx: &mut App) {
        let cancel = self.importer.clone().cancel_all_imports();
        self.start(ImportTaskKey::CancelImports, window, cx, cancel, |(), _| {});
    }

    /// Imports the candidate at `key`; core holds everything it imports. The pane states why an
    /// import did not start, from what core stored.
    pub fn start_import(&mut self, key: Vec<u8>, window: &mut Window, cx: &mut App) {
        let id = window.window_handle().window_id();
        let committed = self.commit_and_end_editing_to_import(vec![key.clone()], id, cx);
        let importer = self.importer.clone();
        let candidate = key.clone();
        let import = async move {
            await_answer(committed).await?;
            importer.start_import(candidate).await
        };
        self.start(ImportTaskKey::Candidate(key), window, cx, import, |_, _| {});
    }

    /// Runs `call` under `task`, which [`run_command`] counts and reports.
    fn start<T: 'static>(
        &mut self,
        task: ImportTaskKey,
        window: &Window,
        cx: &mut App,
        call: impl Future<Output = Result<T, BridgeError>> + 'static,
        done: impl FnOnce(T, &mut App) + 'static,
    ) {
        let window = window.window_handle().window_id();
        let running =
            run_command(&self.unanswered, &self.ui, &self.strings, window, call, cx, done);
        self.tasks.insert(task, running);
    }
}

impl<I: Importer> Drop for ImportCandidateCommands<I> {
    /// Lets the writes run on. The reads that reveal folders end as their tasks drop.
    fn drop(&mut self) {
        for (task, running) in self.tasks.drain() {
            match task {
                ImportTaskKey::Candidate(_)
                | ImportTaskKey::CombineFolder(_)
                | ImportTaskKey::RefreshFolder(_)
                | ImportTaskKey::RemoveFolder(_)
                | ImportTaskKey::CancelIdentification
                | ImportTaskKey::CancelImports => running.detach(),
                ImportTaskKey::RevealSources(_) | ImportTaskKey::RevealSelection => {}
            }
        }
    }
}
