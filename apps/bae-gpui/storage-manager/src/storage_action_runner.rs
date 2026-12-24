//! The actions on the files of a selection of releases.

mod release_save_panel;

use std::{
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure, strings::Strings, theme::GpuiWindowTheme, BridgeConfig,
    BridgeError, BridgeReleaseStorageAction, BridgeSavePreset, BridgeUploadReleasesOutcome,
};
use bae_gpui_bae_kit_services::{Downloads, ReleaseEditor, Sync, UnpinAnswer, UnpinAsk, UnpinStep};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{Presentations, WindowAction};
use bae_gpui_services::{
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

/// What the actions call, ask with and show their failures with.
struct Services<E, S, D, C: OutputCalls> {
    release_editor: Arc<E>,
    sync: Arc<S>,
    downloads: Arc<D>,
    outputs: Entity<Outputs<C>>,
    config: Entity<BridgeConfig>,
    last_save_preset: Entity<BridgeSavePreset>,
    output_folder: OutputFolderFile,
    choose_folder: ChooseFolder,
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
/// Core refuses a release it can't act on, and the window shows the refusal.
pub struct StorageActionRunner<E, S, D, C: OutputCalls>(Rc<Services<E, S, D, C>>);

impl<E, S, D, C: OutputCalls> Clone for StorageActionRunner<E, S, D, C> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

/// Where the failures of one window's actions show, which outlives the window.
#[derive(Clone)]
struct Failures {
    ui: Entity<UiStore>,
    strings: Entity<Strings>,
    window: WindowId,
}

impl Failures {
    fn show(&self, error: &impl LocalizedFailure, cx: &mut App) {
        let Some(error) = error.display_error(self.strings.read(cx)) else { return };
        self.ui.update(cx, |ui, cx| ui.show_error(self.window, error, None, cx));
    }
}

impl<E, S, D, C> StorageActionRunner<E, S, D, C>
where
    E: ReleaseEditor,
    S: Sync,
    D: Downloads,
    C: OutputCalls,
{
    /// `last_save_preset` is the format the last save used, which the Save as sheet starts
    /// with. *Edit formats…* selects Save as in `settings`, then `open_settings` shows Settings.
    /// `stack` is the window's, which shows the alerts and the sheet.
    pub fn new(
        release_editor: Arc<E>,
        sync: Arc<S>,
        downloads: Arc<D>,
        outputs: Entity<Outputs<C>>,
        config: Entity<BridgeConfig>,
        last_save_preset: Entity<BridgeSavePreset>,
        output_folder: OutputFolderFile,
        choose_folder: ChooseFolder,
        settings: Entity<SettingsNavigation>,
        open_settings: WindowAction,
        stack: Entity<Presentations>,
        ui: Entity<UiStore>,
        unanswered: UnansweredCount,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
    ) -> Self {
        Self(Rc::new(Services {
            release_editor,
            sync,
            downloads,
            outputs,
            config,
            last_save_preset,
            output_folder,
            choose_folder,
            settings,
            open_settings,
            stack,
            ui,
            unanswered,
            theme,
            strings,
        }))
    }

    /// Run `action` on the targets. Moving to the cloud asks first, moving to this computer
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
                let pins = self.0.downloads.clone().queue_pins(asked.into_release_ids());
                self.call(pins, self.failures(window), cx);
            }
            BridgeReleaseStorageAction::Unpin => {
                if self.0.config.read(cx).ask_before_unpinning {
                    self.ask_to_unpin(asked, window, cx);
                } else {
                    let failures = self.failures(window);
                    self.unpin(asked.into_release_ids(), UnpinAsk::WITHOUT_ASKING, failures, cx);
                }
            }
        }
    }

    /// Export each release's files into a folder chosen once for them all, queued in order.
    pub fn export(&self, targets: StorageActionTargets, window: &mut Window, cx: &mut App) {
        let Some(asked) = targets.asked(None, cx) else { return };
        let folder = self.0.output_folder.read();
        let runner = self.clone();
        let answer: PathAnswer = Box::new(move |chosen, window, cx| {
            let Some(folder) = runner.chosen(chosen, window, cx) else { return };
            runner.remember_folder(&folder, window, cx);
            let failures = runner.failures(window);
            asked.accept(cx, move |release_ids, cx| {
                let outputs = runner.0.outputs.clone();
                runner.queue(release_ids, failures, cx, move |release, cx| {
                    outputs.read(cx).enqueue_export(release, &folder)
                });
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
        let cancelling = self.0.downloads.clone().cancel_download(release_id);
        self.call(cancelling, self.failures(window), cx);
    }

    /// Cancel each release's pin, upload or move, which leaves it where it was.
    pub fn cancel_transitions(&self, release_ids: Vec<String>, window: &Window, cx: &mut App) {
        let sync = self.0.sync.clone();
        self.queue(release_ids, self.failures(window), cx, move |release, _| {
            sync.clone().cancel_release_transition(release)
        });
    }

    fn failures(&self, window: &Window) -> Failures {
        Failures {
            ui: self.0.ui.clone(),
            strings: self.0.strings.clone(),
            window: window.window_handle().window_id(),
        }
    }

    /// Show Settings at Save as.
    fn edit_formats(&self) -> WindowAction {
        let settings = self.0.settings.clone();
        let open = self.0.open_settings.clone();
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
        let outputs = self.0.outputs.clone();
        self.queue(release_ids, failures, cx, move |release, cx| {
            outputs.read(cx).enqueue_release_save(release, &folder, preset.clone())
        });
    }

    /// Keep `folder` for the next export or release save. When that fails, the window says so,
    /// and this output goes to the folder all the same.
    fn remember_folder(&self, folder: &Path, window: &Window, cx: &mut App) {
        if let Err(error) = self.0.output_folder.write(folder) {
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
        match (self.0.choose_folder)(panel, answer, window, cx) {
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
        let failures = self.failures(window);
        let confirm: WindowAction = Rc::new(move |_, cx| {
            let runner = runner.clone();
            let failures = failures.clone();
            asked.clone().accept(cx, move |release_ids, cx| {
                let moving = runner.0.release_editor.clone().move_releases_to_cloud(release_ids);
                let moving = async move {
                    match moving.await? {
                        BridgeUploadReleasesOutcome::Complete { .. } => Ok(()),
                        BridgeUploadReleasesOutcome::Partial { failure, .. } => Err(failure.error),
                    }
                };
                runner.call(moving, failures, cx);
            });
        });
        let alert = move_to_cloud_confirmation(self.0.strings.read(cx), confirm);
        self.0.stack.update(cx, |stack, cx| stack.open_alert(alert, window, cx));
    }

    fn ask_to_unpin(&self, asked: Asked, window: &mut Window, cx: &mut App) {
        let pending = asked.unpin().clone();
        let runner = self.clone();
        let failures = self.failures(window);
        let answered = Rc::new(move |answer: UnpinAnswer, _: &mut Window, cx: &mut App| {
            let steps = UnpinAsk::steps(answer);
            if steps.is_empty() {
                return;
            }
            let runner = runner.clone();
            let failures = failures.clone();
            asked.clone().accept(cx, move |release_ids, cx| {
                runner.unpin(release_ids, steps, failures, cx);
            });
        });
        let alert = unpin_confirmation(&pending, &self.0.strings, answered, cx);
        self.0.stack.update(cx, |stack, cx| stack.open_alert(alert, window, cx));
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
        let downloads = self.0.downloads.clone();
        let stop = downloads.clone();
        let unpinning = async move {
            UnpinAsk::run(
                steps,
                || stop.clone().set_ask_before_unpinning(false),
                || downloads.clone().unpin_releases(release_ids.clone()),
            )
            .await
        };
        self.call(unpinning, failures, cx);
    }

    fn move_to_this_device(&self, asked: Asked, window: &mut Window, cx: &mut App) {
        let runner = self.clone();
        let answer: PathAnswer = Box::new(move |chosen, window, cx| {
            let Some(folder) = runner.chosen(chosen, window, cx) else { return };
            let failures = runner.failures(window);
            asked.accept(cx, move |release_ids, cx| {
                let editor = runner.0.release_editor.clone();
                let moving = editor.move_releases_to_this_device(release_ids, folder);
                runner.call(moving, failures, cx);
            });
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
        let mut command = self.0.unanswered.command();
        cx.spawn(async move |cx| {
            if let Err(error) = command.run(call).await {
                cx.update(|cx| failures.show(&error, cx));
            }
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
