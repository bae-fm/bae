//! The actions on the files of a selection of releases.

mod release_save_panel;

use std::{
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    strings::Strings,
    text,
    theme::GpuiWindowTheme,
    BridgeConfig, BridgeError, BridgeRefusedUpload, BridgeReleaseStorageAction, BridgeSavePreset,
    BridgeUploadReleasesOutcome, LibraryHome,
};
use bae_gpui_bae_kit_services::{Downloads, ReleaseEditor, Sync, UnpinAnswer, UnpinAsk, UnpinStep};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{Presentations, WindowAction};
use bae_gpui_services::{
    file_manager::ShowInFileManager,
    file_panels::{FilePanel, FilePanelError, FilePanelResult, PathAnswer},
    outputs::{OutputCalls, Outputs},
    settings_navigation::{SettingsNavigation, SettingsPage},
    ui_store::UiStore,
};
use gpui::{App, AsyncApp, Entity, Window, WindowId};

use self::release_save_panel::ReleaseSavePanel;
use crate::{
    move_to_cloud_confirmation, storage_action_targets::Asked, unpin_confirmation,
    OutputFolderFile, StorageActionTargets,
};

/// Shows a folder panel, none when the library has closed.
pub type ChooseFolder = Rc<
    dyn Fn(
        FilePanel<PathBuf>,
        PathAnswer,
        &mut Window,
        &mut App,
    ) -> Option<Result<(), FilePanelError>>,
>;

/// Shows the original of a release's file, by the release's id and the file's name, in the file
/// manager.
pub type ShowOriginal = Rc<dyn Fn(String, String, &mut Window, &mut App)>;

/// What the actions call, ask with and show their failures with.
struct Services<E, S, D, C: OutputCalls> {
    release_editor: Arc<E>,
    sync: Arc<S>,
    downloads: Arc<D>,
    outputs: Entity<Outputs<C>>,
    home: Entity<LibraryHome>,
    config: Entity<BridgeConfig>,
    last_save_preset: Entity<BridgeSavePreset>,
    output_folder: OutputFolderFile,
    choose_folder: ChooseFolder,
    show_in_file_manager: ShowInFileManager,
    settings: Entity<SettingsNavigation>,
    open_settings: WindowAction,
    stack: Entity<Presentations>,
    ui: Entity<UiStore>,
    unanswered: UnansweredCount,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
}

/// Runs the Storage Manager's and the album page's actions on releases' files, in the window
/// whose presentations it was given.
///
/// Core runs an action on the releases that still offer it. The window shows each release coven
/// refused to move, and says so when a confirmed action ran on no release.
pub struct StorageActionRunner<E, S, D, C: OutputCalls> {
    services: Rc<Services<E, S, D, C>>,
    /// Whether the alert of a failed action says whether a transfer or an export failed, for a
    /// window that doesn't show which release it failed on.
    titles_failures: bool,
}

impl<E, S, D, C: OutputCalls> Clone for StorageActionRunner<E, S, D, C> {
    fn clone(&self) -> Self {
        Self { services: self.services.clone(), titles_failures: self.titles_failures }
    }
}

impl<E, S, D, C: OutputCalls> StorageActionRunner<E, S, D, C> {
    /// These actions, whose failures' alerts say whether a transfer or an export failed, as
    /// the album page's do.
    pub fn titling_failures(self) -> Self {
        Self { titles_failures: true, ..self }
    }
}

/// Where the failures of one window's actions show, which outlives the window.
#[derive(Clone)]
struct Failures {
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
    window: WindowId,
    title: Option<String>,
}

impl Failures {
    fn show(&self, error: &impl LocalizedFailure, cx: &mut App) {
        let Some(error) = error.display_error(self.strings.read(cx)) else { return };
        self.report(error, cx);
    }

    /// Shows the releases core refused to move, each named by its album with why.
    fn show_refusals(&self, refusals: &[BridgeRefusedUpload], cx: &mut App) {
        let strings = self.strings.read(cx);
        let shown: Vec<_> = refusals
            .iter()
            .filter_map(|refusal| {
                let error = refusal.error.display_error(strings)?;
                Some(match &refusal.album_title {
                    Some(title) => error.adding_context(title, strings),
                    None => error,
                })
            })
            .collect();
        if let Some(joined) = DisplayError::joined(&shown) {
            self.report(joined, cx);
        }
    }

    /// Shows that an action ran on no release: each stopped offering it before core's write.
    /// No transfer or export ran, so the alert takes neither's title.
    fn show_nothing_changed(&self, cx: &mut App) {
        let strings = self.strings.read(cx);
        let line = text!(strings, Core, "ui.storage.nothing_changed").into_owned();
        let error = DisplayError { offers_retry: false, ..DisplayError::new(line) };
        self.ui.update(cx, |ui, cx| ui.show_error(self.window, error, None, cx));
    }

    /// Shows that the library no longer has the release whose original the person asked for.
    fn show_release_gone(&self, cx: &mut App) {
        let strings = self.strings.read(cx);
        let line = text!(strings, Localizable, "This release is no longer in the library.");
        self.report(DisplayError::new(line.into_owned()), cx);
    }

    fn report(&self, error: DisplayError, cx: &mut App) {
        self.ui.update(cx, |ui, cx| ui.show_error(self.window, error, self.title.clone(), cx));
    }
}

impl<E, S, D, C> StorageActionRunner<E, S, D, C>
where
    E: ReleaseEditor,
    S: Sync,
    D: Downloads,
    C: OutputCalls,
{
    /// `home` is where the library is kept, which the alerts name.
    /// `last_save_preset` is the format the last save used, which the Save as sheet starts
    /// with. *Edit formats…* selects Save as in `settings`, then `open_settings` shows Settings.
    /// `stack` is the window's, which shows the alerts and the sheet.
    pub fn new(
        release_editor: Arc<E>,
        sync: Arc<S>,
        downloads: Arc<D>,
        outputs: Entity<Outputs<C>>,
        home: Entity<LibraryHome>,
        config: Entity<BridgeConfig>,
        last_save_preset: Entity<BridgeSavePreset>,
        output_folder: OutputFolderFile,
        choose_folder: ChooseFolder,
        show_in_file_manager: ShowInFileManager,
        settings: Entity<SettingsNavigation>,
        open_settings: WindowAction,
        stack: Entity<Presentations>,
        ui: Entity<UiStore>,
        unanswered: UnansweredCount,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
    ) -> Self {
        let services = Services {
            release_editor,
            sync,
            downloads,
            outputs,
            home,
            config,
            last_save_preset,
            output_folder,
            choose_folder,
            show_in_file_manager,
            settings,
            open_settings,
            stack,
            ui,
            unanswered,
            theme,
            strings,
        };
        Self { services: Rc::new(services), titles_failures: false }
    }

    /// Run `action` on the targets. Moving to the library's home asks first, moving to this computer
    /// asks for a folder, and unpinning asks while the setting says to.
    pub fn run(
        &self,
        action: BridgeReleaseStorageAction,
        targets: StorageActionTargets,
        window: &mut Window,
        cx: &mut App,
    ) {
        let Some(asked) = targets.asked(Some(action), cx) else { return };
        match action {
            BridgeReleaseStorageAction::Upload => self.ask_to_move_to_cloud(asked, window, cx),
            BridgeReleaseStorageAction::MoveToThisDevice => {
                self.move_to_this_device(asked, window, cx)
            }
            BridgeReleaseStorageAction::Pin => {
                let pins = self.services.downloads.clone().queue_pins(asked.into_release_ids());
                self.call(pins, self.transfer_failures(window, cx), cx);
            }
            BridgeReleaseStorageAction::Unpin => {
                if self.services.config.read(cx).ask_before_unpinning {
                    self.ask_to_unpin(asked, window, cx);
                } else {
                    let failures = self.transfer_failures(window, cx);
                    self.unpin(asked.into_release_ids(), UnpinAsk::WITHOUT_ASKING, failures, cx);
                }
            }
        }
    }

    /// Export each release's files into a folder chosen once for them all, queued in order.
    pub fn export(&self, targets: StorageActionTargets, window: &mut Window, cx: &mut App) {
        let Some(asked) = targets.asked(None, cx) else { return };
        let folder = self.services.output_folder.read();
        let runner = self.clone();
        let answer: PathAnswer = Box::new(move |chosen, window, cx| {
            let Some(folder) = runner.chosen(chosen, window, cx) else { return };
            runner.remember_folder(&folder, window, cx);
            let failures = runner.export_failures(window, cx);
            let outputs = runner.services.outputs.clone();
            runner.queue(asked.into_release_ids(), failures, cx, move |release, cx| {
                outputs.read(cx).enqueue_export(release, &folder)
            });
        });
        self.ask_for_folder(FilePanel::output_directory(folder), answer, window, cx);
    }

    /// Save each release in one format, chosen in the Save as sheet, into one folder.
    pub fn save_as(&self, targets: StorageActionTargets, window: &mut Window, cx: &mut App) {
        let Some(asked) = targets.asked(None, cx) else { return };
        ReleaseSavePanel::open(self.clone(), asked, window, cx);
    }

    /// Cancel the release's pin, which leaves it in the cloud, unpinned.
    pub fn cancel_pin(&self, release_id: String, window: &Window, cx: &mut App) {
        let cancelling = self.services.downloads.clone().cancel_download(release_id);
        self.call(cancelling, self.transfer_failures(window, cx), cx);
    }

    /// Ask again for the release's pin, which waits for an original.
    pub fn retry_pin(&self, release_id: String, window: &Window, cx: &mut App) {
        let retrying = self.services.downloads.clone().retry_download(release_id);
        self.call(retrying, self.transfer_failures(window, cx), cx);
    }

    /// Cancel each release's pin, upload or move, which leaves it where it was.
    pub fn cancel_transitions(&self, release_ids: Vec<String>, window: &Window, cx: &mut App) {
        let sync = self.services.sync.clone();
        self.queue(release_ids, self.transfer_failures(window, cx), cx, move |release, _| {
            sync.clone().cancel_release_transition(release)
        });
    }

    /// Show the original of the file `file_name` of the release in the file manager, or the nearest
    /// folder above it that is there.
    pub fn show_original(
        &self,
        release_id: String,
        file_name: String,
        window: &Window,
        cx: &mut App,
    ) {
        let place = self.services.release_editor.clone().original_place(release_id, file_name);
        let (shown_in, show) = (window.window_handle(), self.services.show_in_file_manager.clone());
        let take = move |place: Option<Vec<u8>>, failures: &Failures, cx: &mut App| {
            let Some(place) = place else { return failures.show_release_gone(cx) };
            let failures = failures.clone();
            // A closed window shows no file manager.
            let _ = shown_in.update(cx, |_, window, cx| {
                let showing = show(place, window, cx);
                cx.spawn(async move |cx| {
                    if let Err(error) = showing.await {
                        cx.update(|cx| {
                            let line = error.message(failures.strings.read(cx)).into_owned();
                            failures.report(DisplayError::new(line), cx);
                        });
                    }
                })
                .detach();
            });
        };
        self.call_then(place, self.failures(window), take, cx);
    }

    /// [`Self::show_original`], for a view that has no runner.
    pub fn original_shower(&self) -> ShowOriginal {
        let runner = self.clone();
        Rc::new(move |release, file, window, cx| runner.show_original(release, file, window, cx))
    }

    fn failures(&self, window: &Window) -> Failures {
        Failures {
            ui: self.services.ui.clone(),
            strings: self.services.strings.clone(),
            window: window.window_handle().window_id(),
            title: None,
        }
    }

    /// Where the failures of a pin, an unpin or a move of a release show.
    fn transfer_failures(&self, window: &Window, cx: &App) -> Failures {
        let words = self.services.strings.read(cx);
        self.titled(window, text!(words, Localizable, "Transfer failed").into_owned())
    }

    /// Where the failures of an export or a release save show.
    fn export_failures(&self, window: &Window, cx: &App) -> Failures {
        let words = self.services.strings.read(cx);
        self.titled(window, text!(words, Localizable, "Export failed").into_owned())
    }

    fn titled(&self, window: &Window, title: String) -> Failures {
        Failures { title: self.titles_failures.then_some(title), ..self.failures(window) }
    }

    /// Show Settings at Save as.
    fn edit_formats(&self) -> WindowAction {
        let settings = self.services.settings.clone();
        let open = self.services.open_settings.clone();
        Rc::new(move |window, cx| {
            settings.update(cx, |settings, cx| {
                settings.select(SettingsPage::SaveAs);
                cx.notify();
            });
            open(window, cx);
        })
    }

    /// Queue a release save of each release under `preset` into `folder`, in order.
    fn queue_saves(
        &self,
        release_ids: Vec<String>,
        folder: PathBuf,
        preset: String,
        failures: Failures,
        cx: &mut App,
    ) {
        let outputs = self.services.outputs.clone();
        self.queue(release_ids, failures, cx, move |release, cx| {
            outputs.read(cx).enqueue_release_save(release, &folder, preset.clone())
        });
    }

    /// Keep `folder` for the next export or release save. When that fails, the window says so,
    /// and this output goes to the folder all the same.
    fn remember_folder(&self, folder: &Path, window: &Window, cx: &mut App) {
        if let Err(error) = self.services.output_folder.write(folder) {
            tracing::warn!(%error, "Could not remember the output folder");
            self.failures(window).show(&BridgeError::config(error.to_string()), cx);
        }
    }

    /// Show `panel`. A panel that can't be shown says why.
    fn ask_for_folder(
        &self,
        panel: FilePanel<PathBuf>,
        answer: PathAnswer,
        window: &mut Window,
        cx: &mut App,
    ) -> bool {
        match (self.services.choose_folder)(panel, answer, window, cx) {
            Some(Ok(())) => true,
            Some(Err(error)) => {
                self.failures(window).show(&error, cx);
                false
            }
            None => false,
        }
    }

    /// The folder a panel answered with: none for a cancelled panel, and none, shown, for one
    /// that failed.
    fn chosen(
        &self,
        answer: FilePanelResult<PathBuf>,
        window: &Window,
        cx: &mut App,
    ) -> Option<PathBuf> {
        match answer {
            Ok(folder) => folder,
            Err(error) => {
                self.failures(window).show(&error, cx);
                None
            }
        }
    }

    fn ask_to_move_to_cloud(&self, asked: Asked, window: &mut Window, cx: &mut App) {
        let runner = self.clone();
        let failures = self.transfer_failures(window, cx);
        let confirm: WindowAction = Rc::new(move |_, cx| {
            let release_ids = asked.clone().into_release_ids();
            let moving = runner.services.release_editor.clone().move_releases_to_cloud(release_ids);
            let take = |outcome: BridgeUploadReleasesOutcome, failures: &Failures, cx: &mut App| {
                if outcome.release_ids.is_empty() && outcome.refusals.is_empty() {
                    failures.show_nothing_changed(cx);
                } else {
                    failures.show_refusals(&outcome.refusals, cx);
                }
            };
            runner.call_then(moving, failures.clone(), take, cx);
        });
        let alert = move_to_cloud_confirmation(
            self.services.home.read(cx),
            self.services.strings.read(cx),
            confirm,
        );
        self.services.stack.update(cx, |stack, cx| stack.open_alert(alert, window, cx));
    }

    fn ask_to_unpin(&self, asked: Asked, window: &mut Window, cx: &mut App) {
        let pending = asked.unpin().clone();
        let runner = self.clone();
        let failures = self.transfer_failures(window, cx);
        let answered = Rc::new(move |answer: UnpinAnswer, _: &mut Window, cx: &mut App| {
            let steps = UnpinAsk::steps(answer);
            if steps.is_empty() {
                return;
            }
            runner.unpin(asked.clone().into_release_ids(), steps, failures.clone(), cx);
        });
        let alert =
            unpin_confirmation(&pending, &self.services.home, &self.services.strings, answered, cx);
        self.services.stack.update(cx, |stack, cx| stack.open_alert(alert, window, cx));
    }

    /// Run `steps`: turn the question off first when the person asked to, and unpin once that
    /// write holds.
    fn unpin(
        &self,
        release_ids: Vec<String>,
        steps: &'static [UnpinStep],
        failures: Failures,
        cx: &mut App,
    ) {
        let downloads = self.services.downloads.clone();
        let stop = downloads.clone();
        let unpinning = async move {
            UnpinAsk::run(
                steps,
                || stop.clone().set_ask_before_unpinning(false),
                || downloads.clone().unpin_releases(release_ids.clone()),
            )
            .await
        };
        let take = |unpinned: Option<Vec<String>>, failures: &Failures, cx: &mut App| {
            if unpinned.is_some_and(|unpinned| unpinned.is_empty()) {
                failures.show_nothing_changed(cx);
            }
        };
        self.call_then(unpinning, failures, take, cx);
    }

    fn move_to_this_device(&self, asked: Asked, window: &mut Window, cx: &mut App) {
        let runner = self.clone();
        let answer: PathAnswer = Box::new(move |chosen, window, cx| {
            let Some(folder) = runner.chosen(chosen, window, cx) else { return };
            let failures = runner.transfer_failures(window, cx);
            let editor = runner.services.release_editor.clone();
            let moving = editor.move_releases_to_this_device(asked.into_release_ids(), folder);
            let take = |queued: Vec<String>, failures: &Failures, cx: &mut App| {
                if queued.is_empty() {
                    failures.show_nothing_changed(cx);
                }
            };
            runner.call_then(moving, failures, take, cx);
        });
        self.ask_for_folder(FilePanel::directory(None), answer, window, cx);
    }

    /// Run one call to core, showing its failure. The call runs to its end after the window
    /// closes.
    fn call(
        &self,
        call: impl std::future::Future<Output = Result<(), BridgeError>> + 'static,
        failures: Failures,
        cx: &mut App,
    ) {
        self.call_then(call, failures, |(), _, _| {}, cx);
    }

    /// [`Self::call`] for a call whose answer `take` reads, which may show failures of its own.
    fn call_then<T: 'static>(
        &self,
        call: impl std::future::Future<Output = Result<T, BridgeError>> + 'static,
        failures: Failures,
        take: impl FnOnce(T, &Failures, &mut App) + 'static,
        cx: &mut App,
    ) {
        let mut command = self.services.unanswered.command();
        cx.spawn(async move |cx| {
            let answer = command.run(call).await;
            cx.update(|cx| match answer {
                Ok(answer) => take(answer, &failures, cx),
                Err(error) => failures.show(&error, cx),
            });
        })
        .detach();
    }

    /// Run `call` for each release in order, stopping at the first that core refuses.
    fn queue<F>(
        &self,
        release_ids: Vec<String>,
        failures: Failures,
        cx: &mut App,
        call: impl Fn(String, &App) -> F + 'static,
    ) where
        F: std::future::Future<Output = Result<(), BridgeError>> + 'static,
    {
        let app: AsyncApp = cx.to_async();
        let calls = async move {
            for release in release_ids {
                app.update(|cx| call(release, cx)).await?;
            }
            Ok(())
        };
        self.call(calls, failures, cx);
    }
}
