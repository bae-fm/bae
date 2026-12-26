//! A test host's window over the fake core, from which the storage actions open.

use std::{
    cell::RefCell,
    path::{Path, PathBuf},
    rc::Rc,
    sync::Arc,
};

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure,
    strings::Strings,
    theme::{AccentChoice, GpuiWindowTheme},
    BridgeConfig, BridgeReleaseStorageAction, BridgeSaveBitDepth, BridgeSaveCodec,
    BridgeSavePreset, BridgeStorageFilter,
};
use bae_gpui_bae_kit_services::{LibrarySessionHandle, PreparedLibrary, StorageManagerStore};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    focus, view_work_counter::ViewWorkCounter, Presentations, WindowAction,
};
use bae_gpui_fake_core::{
    fake_config, FakeAppHandle, FakeAppHandleDownloads, FakeAppHandleSync, FakeLibrary,
    FakeOutputs, FakeReleaseEditor, FakeStorage, RecordedCall,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    desktop_services::DesktopServices,
    file_panels::{FilePanel, FilePanelError, FilePanelResult, PathAnswer},
    outputs::Outputs,
    settings_navigation::SettingsNavigation,
    ui_store::UiStore,
};
use bae_gpui_storage_manager::{
    ChooseFolder, OutputFolderFile, StorageActionRunner, StorageActionTargets,
};
use gpui::{
    div, App, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    Window,
};

use crate::storage_fixtures::{request, selection};
use crate::{
    component_window::{dark_theme, ComponentWindow},
    test_strings::english,
};

pub type Runner =
    StorageActionRunner<FakeReleaseEditor, FakeAppHandleSync, FakeAppHandleDownloads, FakeOutputs>;

/// A window with nothing in it but its presentations.
pub struct Stage {
    root: FocusHandle,
    pub stack: Entity<Presentations>,
    pub theme: Entity<GpuiWindowTheme>,
    pub strings: Entity<Strings>,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content = div().size_full().relative().child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// Save presets of two formats, the second used last.
pub fn seed_formats(library: &mut FakeLibrary) {
    let saving = &mut library.seed.as_mut().unwrap().saving;
    saving.save_presets = vec![format("a", "Archive"), format("b", "Car")];
    saving.can_delete_save_preset = true;
    saving.last_save_preset = format("b", "Car");
}

/// The folder panels a window asked for, which wait for the test's answer.
pub type OpenPanels = Rc<RefCell<Vec<(FilePanel<PathBuf>, PathAnswer)>>>;

/// A folder chooser that keeps each panel in `panels`.
pub fn panels_into(panels: &OpenPanels) -> ChooseFolder {
    let asked = panels.clone();
    Rc::new(move |panel, answer, _, _| {
        asked.borrow_mut().push((panel, answer));
        Some(Ok(()))
    })
}

/// What [`runner`] is made of in a window.
pub struct RunnerParts<'a> {
    pub release_editor: Arc<FakeReleaseEditor>,
    pub handle: Arc<FakeAppHandle>,
    pub config: Entity<BridgeConfig>,
    /// Where the runner keeps the output folder.
    pub preferences: &'a Path,
    pub choose_folder: ChooseFolder,
    pub settings: Entity<SettingsNavigation>,
    pub open_settings: WindowAction,
    pub stack: Entity<Presentations>,
    pub ui: Entity<UiStore>,
    pub unanswered: UnansweredCount,
    pub theme: Entity<GpuiWindowTheme>,
    pub strings: Entity<Strings>,
}

/// The storage actions over the fake library `handle`.
pub fn runner(parts: RunnerParts, cx: &mut App) -> Runner {
    let outputs = parts.handle.outputs();
    StorageActionRunner::new(
        parts.release_editor,
        LibrarySessionHandle::sync(parts.handle.as_ref()),
        parts.handle.downloads(),
        cx.new(|_| Outputs::new(outputs)),
        parts.config,
        cx.new(|_| format("b", "Car")),
        OutputFolderFile::new(parts.preferences),
        parts.choose_folder,
        parts.settings,
        parts.open_settings,
        parts.stack,
        parts.ui,
        parts.unanswered,
        parts.theme,
        parts.strings,
    )
}

/// The runner over a fake library, with the folder panels it asked for waiting for the test's
/// answer.
pub struct Actions {
    pub stage: ComponentWindow<Stage>,
    pub runner: Runner,
    pub config: Entity<BridgeConfig>,
    panels: OpenPanels,
    alert: Entity<AppErrorAlert>,
    pub count: UnansweredCount,
    /// Where the runner keeps the output folder, deleted with the test.
    preferences: tempfile::TempDir,
}

fn format(id: &str, name: &str) -> BridgeSavePreset {
    let codec = BridgeSaveCodec::Flac { bit_depth: BridgeSaveBitDepth::SameAsSource };
    BridgeSavePreset { id: id.into(), name: name.into(), codec }
}

impl Actions {
    #[expect(
        clippy::disallowed_methods,
        reason = "the test uses a temporary device preferences directory"
    )]
    pub async fn open(script: impl FnOnce(&mut FakeLibrary, &mut FakeReleaseEditor)) -> Self {
        let mut stage = ComponentWindow::open(|window, cx| {
            focus::bind_keys(cx);
            let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::STANDARD), cx);
            let strings = english().into_entity(cx);
            let root = cx.focus_handle();
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings.clone(), true, window, cx)
            });
            Stage { root, stack, theme, strings }
        })
        .await;
        let line = stage.app.host.line.clone();
        let mut library = FakeLibrary::new("actions");
        seed_formats(&mut library);
        let mut release_editor = FakeReleaseEditor::new(line);
        script(&mut library, &mut release_editor);
        let handle = stage.app.host.prepared(Arc::new(library)).open(false).unwrap();
        let preferences = tempfile::tempdir().unwrap();
        let panels = Rc::new(RefCell::new(Vec::new()));
        let choose_folder = panels_into(&panels);
        let count = UnansweredCount::default();
        let awaited = count.clone();
        let unanswered = count.clone();
        stage.app.also_await(move |_| awaited.value());
        let window = stage.window;
        let (runner, config, alert) = stage
            .app
            .cx
            .update(|cx| {
                window.update(cx, |stage, window, cx| {
                    let alert = cx.new(AppErrorAlert::new);
                    let id = window.window_handle().window_id();
                    alert.update(cx, |alert, cx| alert.place_pending(id, cx));
                    let config = cx.new(|_| fake_config("actions"));
                    let settings = cx.new(|_| SettingsNavigation::default());
                    let parts = RunnerParts {
                        release_editor: Arc::new(release_editor),
                        handle,
                        config: config.clone(),
                        preferences: preferences.path(),
                        choose_folder,
                        settings,
                        open_settings: Rc::new(|_, _| {}),
                        stack: stage.stack.clone(),
                        ui: cx.new(|cx| UiStore::new(alert.clone(), cx)),
                        unanswered: count,
                        theme: stage.theme.clone(),
                        strings: stage.strings.clone(),
                    };
                    (runner(parts, cx), config, alert)
                })
            })
            .unwrap();
        stage.app.settle().unwrap();
        Self { stage, runner, config, panels, alert, count: unanswered, preferences }
    }

    /// The Storage Manager's store over the stage's fake core, and the fake that answers it.
    pub fn storage_manager(&mut self) -> (Entity<StorageManagerStore>, FakeStorage) {
        let storage = FakeStorage::new(self.stage.app.host.line.clone());
        let reads = storage.manager_reads();
        let count = self.count.clone();
        let manager = self.stage.app.cx.update(|cx| {
            cx.new(|_| StorageManagerStore::new(reads, count, |error| panic!("{error}")))
        });
        (manager, storage)
    }

    /// Run `action` on one release, as an album page's menu does.
    pub fn run(&mut self, action: BridgeReleaseStorageAction, release: &str, title: &str) {
        self.run_on(action, named(release, title));
    }

    /// A Storage Manager's list with `releases` selected, each of which allows `action`.
    pub fn selected(
        &mut self,
        releases: &'static [&'static str],
        action: BridgeReleaseStorageAction,
    ) -> Selected {
        let (manager, storage) = self.storage_manager();
        manager.update(&mut self.stage.app.cx, |store, cx| {
            store.select(ids(releases).into_iter().collect(), cx);
            store.update(request(BridgeStorageFilter::Local), cx);
        });
        let selected = Selected { manager, storage, releases, action };
        selected.answer();
        self.stage.app.settle().unwrap();
        selected
    }

    /// Click `id`, which accepts a prompt about `selected`, and hand on core's next read of the
    /// selection.
    pub fn accept_prompt(&mut self, label: &'static str, id: &'static str, selected: &Selected) {
        self.stage.input(label, |window| {
            window.click(id);
            selected.answer();
        });
    }

    /// Answer the folder panel with `folder`, and hand on core's next read of `selected`.
    pub fn answer_panel_for(&mut self, folder: &str, selected: &Selected) {
        let (_, answer) = self.panels.borrow_mut().remove(0);
        self.stage.update("Answer the folder panel", |_, window, cx| {
            answer(Ok(Some(folder.into())), window, cx);
            selected.answer();
        });
    }

    pub fn run_on(&mut self, action: BridgeReleaseStorageAction, targets: StorageActionTargets) {
        let runner = self.runner.clone();
        self.stage.update("Run a storage action", move |_, window, cx| {
            runner.run(action, targets, window, cx);
        });
    }

    /// The calls core received by any of `names`, in order.
    pub fn calls(&self, names: &[&str]) -> Vec<RecordedCall> {
        let calls = self.stage.app.host.line.calls();
        calls.into_iter().filter(|call| names.iter().any(|name| call.name == *name)).collect()
    }

    /// Keep the output folder from being saved: a folder stands where its file goes.
    #[expect(clippy::disallowed_methods, reason = "the test breaks its own temporary folder")]
    pub fn block_output_folder(&self) {
        std::fs::create_dir(self.preferences.path().join("output-folder")).unwrap();
    }

    /// The line of the error the window shows.
    pub fn error(&mut self) -> Option<String> {
        let id = self.stage.window.window_id();
        self.stage
            .app
            .cx
            .update(|cx| self.alert.read(cx).shown_error(id).map(|error| error.line.clone()))
    }

    /// The panel that waits for an answer.
    pub fn panel(&self) -> String {
        let panels = self.panels.borrow();
        assert_eq!(panels.len(), 1, "one folder panel is open");
        format!("{:?}", panels[0].0)
    }

    pub fn no_panel(&self) -> bool {
        self.panels.borrow().is_empty()
    }

    /// Answer the folder panel: a folder, or none as a cancelled panel does.
    pub fn answer_panel(&mut self, folder: Option<PathBuf>) {
        self.end_panel(Ok(folder));
    }

    /// Fail the folder panel with `error`, as a panel that the system can't show does.
    pub fn fail_panel(&mut self, error: FilePanelError) {
        self.end_panel(Err(error));
    }

    fn end_panel(&mut self, result: FilePanelResult<PathBuf>) {
        let (_, answer) = self.panels.borrow_mut().remove(0);
        self.stage.update("Answer the folder panel", move |_, window, cx| {
            answer(result, window, cx);
        });
    }

    /// The line that the window's alert shows for `failure`.
    pub fn line_of(&mut self, failure: &impl LocalizedFailure) -> Option<String> {
        let window = self.stage.window;
        self.stage
            .app
            .cx
            .update(|cx| {
                window.update(cx, |stage, _, cx| failure.localized_line(stage.strings.read(cx)))
            })
            .unwrap()
    }

    /// Release the runner, and with it the fake library and the reads its sync opened, then
    /// close the window.
    pub fn finish(self) {
        let Self { stage, runner, .. } = self;
        drop(runner);
        stage.app.cx.update(|_| {});
        stage.app.settle().unwrap();
        stage.finish();
    }
}

/// The releases selected in a Storage Manager's list over the fake core, as the table's
/// targets.
pub struct Selected {
    manager: Entity<StorageManagerStore>,
    storage: FakeStorage,
    releases: &'static [&'static str],
    action: BridgeReleaseStorageAction,
}

impl Selected {
    pub fn targets(&self) -> StorageActionTargets {
        StorageActionTargets::Selection(self.manager.clone())
    }

    /// Hand on core's answer to the selection's latest read, in which the list still has each
    /// selected release.
    pub fn answer(&self) {
        self.answer_holding(self.releases);
    }

    /// Hand on core's answer to the selection's latest read, in which the list has `held`.
    pub fn answer_holding(&self, held: &[&str]) {
        let mut answer = selection(self.releases, held);
        if let Some(held) = &mut answer.held {
            held.actions = vec![self.action];
        }
        self.storage.selection_read().owe(Ok(answer));
    }
}

/// One release a screen names, as the album page's targets.
pub fn named(release: &str, title: &str) -> StorageActionTargets {
    StorageActionTargets::Release { release_id: release.into(), title: title.into() }
}

pub fn ids(releases: &[&str]) -> Vec<String> {
    releases.iter().map(|release| (*release).to_owned()).collect()
}
