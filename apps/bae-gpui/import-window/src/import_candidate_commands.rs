//! The commands of the import list, a row's menu, the pane for several folders and the pane's
//! *Import*.

use std::{
    collections::{BTreeSet, HashMap},
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

use bae_gpui_bae_kit::{
    path_from_bytes, strings::Strings, BridgeCandidateAction, BridgeError,
    BridgeFolderReleaseDecisionKey,
};
use bae_gpui_bae_kit_store::{await_answer, UnansweredCount};
use bae_gpui_services::{
    commit_fields::CommitFields,
    import_candidate_action_offer::ImportCandidateActionOffer,
    import_candidate_combine_action::ImportCandidateCombineAction,
    import_selection::ImportSelection,
    importer::Importer,
    ui_store::{show_error, UiStore},
};
use gpui::{App, AsyncApp, Entity, Task, Window};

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
}

/// The candidate commands of one import screen. A repeated command cancels the one it replaces,
/// and one run over the selection goes at a time. The view drops the commands as the person
/// leaves it, which ends the reads that reveal folders and leaves the writes running.
pub struct ImportCandidateCommands<I: Importer> {
    importer: Arc<I>,
    selection: Entity<ImportSelection>,
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
    commit: CommitFields,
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
        commit: CommitFields,
        reveal: RevealFolder,
        unanswered: UnansweredCount,
    ) -> Self {
        Self { importer, selection, ui, strings, commit, reveal, unanswered, tasks: HashMap::new() }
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
            self.selection.update(cx, |selection, cx| selection.select_only(row.clone(), cx));
            // The selection keeps its rows when core refuses the new ones, and reports why.
            if *self.selection.read(cx).keys() != row {
                return;
            }
        }
        match offer.action {
            BridgeCandidateAction::Combine => {
                let committed = (self.commit)(cx);
                ImportCandidateCombineAction::run(&self.selection, &self.ui, committed, cx);
            }
            BridgeCandidateAction::RevealFolder => self.reveal_selection_sources(window, cx),
            action @ (BridgeCandidateAction::Import
            | BridgeCandidateAction::Identify
            | BridgeCandidateAction::CancelIdentification
            | BridgeCandidateAction::CancelImport
            | BridgeCandidateAction::RetryIdentification
            | BridgeCandidateAction::ResetToFileMetadata
            | BridgeCandidateAction::ClearMetadata
            | BridgeCandidateAction::Separate
            | BridgeCandidateAction::Skip
            | BridgeCandidateAction::Restore) => {
                let committed = (self.commit)(cx);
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
        folders: impl std::future::Future<Output = Result<Vec<Vec<u8>>, BridgeError>> + 'static,
        window: &Window,
        cx: &mut App,
    ) {
        let reveal = self.reveal.clone();
        self.start(task, window, cx, async move |cx: &mut AsyncApp| {
            let folders = folders
                .await?
                .into_iter()
                .map(path_from_bytes)
                .collect::<Result<Vec<PathBuf>, _>>()?;
            cx.update(|cx| {
                for folder in &folders {
                    reveal(folder, cx);
                }
            });
            Ok(())
        });
    }

    /// Reads the release at `key` as the folders it is made of: a broken combined row's *Keep as
    /// separate releases*.
    pub fn separate_candidate(&mut self, key: Vec<u8>, window: &mut Window, cx: &mut App) {
        let committed = (self.commit)(cx);
        let importer = self.importer.clone();
        let candidate = key.clone();
        self.start(ImportTaskKey::Candidate(key), window, cx, async move |_| {
            await_answer(committed).await;
            importer.separate_candidate(candidate).await
        });
    }

    /// Reads the selected release as the folders it is made of: the pane's *Keep as separate
    /// releases*. [`ImportSelection`] selects the releases it returns.
    pub fn separate_selected_candidate(&mut self, cx: &mut App) {
        let committed = (self.commit)(cx);
        self.selection.update(cx, |selection, cx| selection.separate(committed, cx));
    }

    /// Reads every release below the folder `key` names as one: a group header's *Combine as one
    /// release*. The release it makes is selected and revealed.
    pub fn combine_folder(
        &mut self,
        key: BridgeFolderReleaseDecisionKey,
        window: &mut Window,
        cx: &mut App,
    ) {
        let committed = (self.commit)(cx);
        let importer = self.importer.clone();
        let ui = self.ui.clone();
        let folder = key.clone();
        let task = ImportTaskKey::CombineFolder(key);
        self.start(task, window, cx, async move |cx: &mut AsyncApp| {
            await_answer(committed).await;
            let release = importer.combine_folder(folder).await?;
            cx.update(|cx| {
                ui.update(cx, |ui, cx| ui.reveal_import_candidate_if_importing(release, cx));
            });
            Ok(())
        });
    }

    /// Imports the candidate at `key`; core holds everything it imports. The pane states why an
    /// import did not start, from what core stored.
    pub fn start_import(&mut self, key: Vec<u8>, window: &mut Window, cx: &mut App) {
        let committed = (self.commit)(cx);
        let importer = self.importer.clone();
        let candidate = key.clone();
        self.start(ImportTaskKey::Candidate(key), window, cx, async move |_| {
            await_answer(committed).await;
            importer.start_import(candidate).await.map(|_| ())
        });
    }

    /// Runs `work` under `task`, counted until it ends, and shows its failure in `window`.
    fn start(
        &mut self,
        task: ImportTaskKey,
        window: &Window,
        cx: &mut App,
        work: impl AsyncFnOnce(&mut AsyncApp) -> Result<(), BridgeError> + 'static,
    ) {
        let mut sent = self.unanswered.command();
        let ui = self.ui.clone();
        let strings = self.strings.clone();
        let window = window.window_handle().window_id();
        let running = cx.spawn(async move |cx| match sent.run(work(cx)).await {
            Ok(()) | Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => {}
            Err(error) => {
                cx.update(|cx| show_error(&ui, &strings, window, &error, None, cx));
            }
        });
        self.tasks.insert(task, running);
    }
}

impl<I: Importer> Drop for ImportCandidateCommands<I> {
    /// Lets the writes run on. The reads that reveal folders end as their tasks drop.
    fn drop(&mut self) {
        for (task, running) in self.tasks.drain() {
            match task {
                ImportTaskKey::Candidate(_) | ImportTaskKey::CombineFolder(_) => running.detach(),
                ImportTaskKey::RevealSources(_) | ImportTaskKey::RevealSelection => {}
            }
        }
    }
}
