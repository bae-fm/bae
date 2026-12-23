//! A test host's window over the fake core, from which the storage actions open.

use std::{cell::Cell, cell::RefCell, path::PathBuf, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{AccentChoice, GpuiWindowTheme},
    BridgeConfig, BridgeReleaseStorageAction, BridgeSaveBitDepth, BridgeSaveCodec,
    BridgeSavePreset, BridgeStorageFilter,
};
use bae_gpui_bae_kit_services::{LibrarySessionHandle, PreparedLibrary, StorageManagerStore};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{
    fake_config, FakeAppHandleDownloads, FakeAppHandleSync, FakeLibrary, FakeOutputs,
    FakeReleaseEditor, FakeStorage, RecordedCall,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    desktop_services::DesktopServices,
    file_panels::{FilePanel, PathAnswer},
    outputs::Outputs,
    settings_navigation::SettingsNavigation,
    ui_store::UiStore,
};
use bae_gpui_storage_manager::{
    ChooseFolder, OutputFolderFile, StorageActionRunner, StorageActionTargets,
};
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    Window,
};

use super::storage_manager_store_tests::{request, selection};
use crate::{
    component_window::{dark_theme, ComponentWindow},
    test_strings::english,
};

pub(super) type Runner =
    StorageActionRunner<FakeReleaseEditor, FakeAppHandleSync, FakeAppHandleDownloads, FakeOutputs>;

/// A window with nothing in it but its presentations.
pub(super) struct Stage {
    root: FocusHandle,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    pub(super) strings: Entity<Strings>,
}

impl Render for Stage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content = div().size_full().relative().child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// The folder panels that wait for an answer.
type OpenPanels = Rc<RefCell<Vec<(FilePanel<PathBuf>, PathAnswer)>>>;

/// The runner over a fake library, with the folder panels it asked for waiting for the test's
/// answer.
pub(super) struct Actions {
    pub(super) stage: ComponentWindow<Stage>,
    pub(super) runner: Runner,
    pub(super) config: Entity<BridgeConfig>,
    pub(super) settings: Entity<SettingsNavigation>,
    pub(super) opened_settings: Rc<Cell<usize>>,
    panels: OpenPanels,
    alert: Entity<AppErrorAlert>,
    count: UnansweredCount,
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
    pub(super) async fn open(
        script: impl FnOnce(&mut FakeLibrary, &mut FakeReleaseEditor),
    ) -> Self {
        let mut stage = ComponentWindow::open(|window, cx| {
            focus::bind_keys(cx);
            let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::STANDARD), cx);
            let strings = cx.new(|_| english());
            let root = cx.focus_handle();
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings.clone(), true, window, cx)
            });
            Stage { root, stack, theme, strings }
        })
        .await;
        let line = stage.app.host.line.clone();
        let mut library = FakeLibrary::new("actions");
        let saving = &mut library.seed.as_mut().unwrap().saving;
        saving.save_presets = vec![format("a", "Archive"), format("b", "Car")];
        saving.can_delete_save_preset = true;
        saving.last_save_preset = format("b", "Car");
        let mut release_editor = FakeReleaseEditor::new(line);
        script(&mut library, &mut release_editor);
        let handle = stage.app.host.prepared(Arc::new(library)).open(false).unwrap();
        let outputs = handle.outputs(stage.app.host.clone());
        let preferences = tempfile::tempdir().unwrap();
        let panels = Rc::new(RefCell::new(Vec::new()));
        let asked = panels.clone();
        let choose_folder: ChooseFolder = Rc::new(move |panel, answer, _, _| {
            asked.borrow_mut().push((panel, answer));
            Some(Ok(()))
        });
        let opened_settings = Rc::new(Cell::new(0));
        let opened = opened_settings.clone();
        let count = UnansweredCount::default();
        let awaited = count.clone();
        let unanswered = count.clone();
        stage.app.also_await(move |_| awaited.value());
        let window = stage.window;
        let (runner, config, settings, alert) = stage
            .app
            .cx
            .update(|cx| {
                window.update(cx, |stage, window, cx| {
                    let alert = cx.new(AppErrorAlert::new);
                    let id = window.window_handle().window_id();
                    alert.update(cx, |alert, cx| alert.place_pending(id, cx));
                    let config = cx.new(|_| fake_config("actions"));
                    let settings = cx.new(|_| SettingsNavigation::default());
                    let runner = StorageActionRunner::new(
                        Arc::new(release_editor),
                        LibrarySessionHandle::sync(handle.as_ref()),
                        handle.downloads(),
                        cx.new(|_| Outputs::new(outputs)),
                        config.clone(),
                        cx.new(|_| format("b", "Car")),
                        OutputFolderFile::new(preferences.path()),
                        choose_folder,
                        settings.clone(),
                        Rc::new(move |_, _| opened.set(opened.get() + 1)),
                        stage.stack.clone(),
                        cx.new(|cx| UiStore::new(alert.clone(), cx)),
                        count,
                        stage.theme.clone(),
                        stage.strings.clone(),
                    );
                    (runner, config, settings, alert)
                })
            })
            .unwrap();
        stage.app.settle().unwrap();
        Self {
            stage,
            runner,
            config,
            settings,
            opened_settings,
            panels,
            alert,
            count: unanswered,
            preferences,
        }
    }

    /// The Storage Manager's store over the stage's fake core, and the fake that answers it.
    pub(super) fn storage_manager(&mut self) -> (Entity<StorageManagerStore>, FakeStorage) {
        let storage = FakeStorage::new(self.stage.app.host.line.clone());
        let reads = storage.manager_reads();
        let count = self.count.clone();
        let manager = self.stage.app.cx.update(|cx| {
            cx.new(|_| StorageManagerStore::new(reads, count, |error| panic!("{error}")))
        });
        (manager, storage)
    }

    /// Run `action` on one release, as an album page's menu does.
    pub(super) fn run(&mut self, action: BridgeReleaseStorageAction, release: &str, title: &str) {
        self.run_on(action, named(release, title));
    }

    /// A Storage Manager's list with `releases` selected, each of which allows `action`.
    pub(super) fn selected(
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
    pub(super) fn accept_prompt(
        &mut self,
        label: &'static str,
        id: &'static str,
        selected: &Selected,
    ) {
        self.stage.input(label, |window| {
            window.click(id);
            selected.answer();
        });
    }

    /// Answer the folder panel with `folder`, and hand on core's next read of `selected`.
    pub(super) fn answer_panel_for(&mut self, folder: &str, selected: &Selected) {
        let (_, answer) = self.panels.borrow_mut().remove(0);
        self.stage.update("Answer the folder panel", |_, window, cx| {
            answer(Ok(Some(folder.into())), window, cx);
            selected.answer();
        });
    }

    pub(super) fn run_on(
        &mut self,
        action: BridgeReleaseStorageAction,
        targets: StorageActionTargets,
    ) {
        let runner = self.runner.clone();
        self.stage.update("Run a storage action", move |_, window, cx| {
            runner.run(action, targets, window, cx);
        });
    }

    /// The calls core received by any of `names`, in order.
    pub(super) fn calls(&self, names: &[&str]) -> Vec<RecordedCall> {
        let calls = self.stage.app.host.line.calls();
        calls.into_iter().filter(|call| names.iter().any(|name| call.name == *name)).collect()
    }

    /// Keep the output folder from being saved: a folder stands where its file goes.
    #[expect(clippy::disallowed_methods, reason = "the test breaks its own temporary folder")]
    pub(super) fn block_output_folder(&self) {
        std::fs::create_dir(self.preferences.path().join("output-folder")).unwrap();
    }

    /// The line of the error the window shows.
    pub(super) fn error(&mut self) -> Option<String> {
        let id = self.stage.window.window_id();
        self.stage
            .app
            .cx
            .update(|cx| self.alert.read(cx).shown(id).map(|shown| shown.error.line.clone()))
    }

    /// The panel that waits for an answer.
    pub(super) fn panel(&self) -> String {
        let panels = self.panels.borrow();
        assert_eq!(panels.len(), 1, "one folder panel is open");
        format!("{:?}", panels[0].0)
    }

    pub(super) fn no_panel(&self) -> bool {
        self.panels.borrow().is_empty()
    }

    /// Answer the folder panel: a folder, or none as a cancelled panel does.
    pub(super) fn answer_panel(&mut self, folder: Option<PathBuf>) {
        let (_, answer) = self.panels.borrow_mut().remove(0);
        self.stage.update("Answer the folder panel", move |_, window, cx| {
            answer(Ok(folder), window, cx);
        });
    }

    /// Release the runner, and with it the fake library and the reads its sync opened, then
    /// close the window.
    pub(super) fn finish(self) {
        let Self { stage, runner, .. } = self;
        drop(runner);
        stage.app.cx.update(|_| {});
        stage.app.settle().unwrap();
        stage.finish();
    }
}

/// The releases selected in a Storage Manager's list over the fake core, as the table's
/// targets.
pub(super) struct Selected {
    manager: Entity<StorageManagerStore>,
    storage: FakeStorage,
    releases: &'static [&'static str],
    action: BridgeReleaseStorageAction,
}

impl Selected {
    pub(super) fn targets(&self) -> StorageActionTargets {
        StorageActionTargets::Selection(self.manager.clone())
    }

    /// Hand on core's answer to the selection's latest read, in which the list still has each
    /// selected release.
    pub(super) fn answer(&self) {
        self.answer_holding(self.releases);
    }

    /// Hand on core's answer to the selection's latest read, in which the list has `held`.
    pub(super) fn answer_holding(&self, held: &[&str]) {
        let mut answer = selection(self.releases, held);
        if let Some(held) = &mut answer.held {
            held.actions = vec![self.action];
        }
        self.storage.selection_read().owe(Ok(answer));
    }
}

/// One release a screen names, as the album page's targets.
pub(super) fn named(release: &str, title: &str) -> StorageActionTargets {
    StorageActionTargets::Release { release_id: release.into(), title: title.into() }
}

pub(super) fn ids(releases: &[&str]) -> Vec<String> {
    releases.iter().map(|release| (*release).to_owned()).collect()
}
