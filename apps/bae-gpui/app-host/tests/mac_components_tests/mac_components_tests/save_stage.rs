//! A window over a fake library's save formats, which holds format pop-ups and
//! the Save as sheets of tracks.

use std::{cell::RefCell, future::Future, path::PathBuf, rc::Rc, sync::Arc};

use bae_gpui_album_tracks::{ChooseSaveFile, SaveFailed, TrackSaveAs};
use bae_gpui_bae_kit::{
    bridge_save_codec_extension,
    bridge_words::LocalizedFailure,
    diagnostics::BugReports,
    strings::Strings,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeError, BridgeSaveBitDepth, BridgeSaveCodec, BridgeSavePreset, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{LibrarySessionHandle, PreparedLibrary};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_components::{FormatsFailed, SaveFormatPicker, SaveFormatPickerParts};
use bae_gpui_fake_core::{
    FakeAlbumCommands, FakeAppHandle, FakeLibrary, FakeOutputs, RecordedCall,
};
use bae_gpui_services::{
    desktop_services::DesktopServices,
    file_panels::{FilePanelError, FilePanelResult, PathAnswer},
    outputs::Outputs,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    WeakEntity, Window, WindowAppearance,
};

use crate::{component_window::ComponentWindow, test_strings::english};

pub(crate) fn preset(id: &str, name: &str, codec: BridgeSaveCodec) -> BridgeSavePreset {
    BridgeSavePreset { id: id.into(), name: name.into(), codec }
}

pub(crate) fn flac(id: &str, name: &str) -> BridgeSavePreset {
    let codec = BridgeSaveCodec::Flac { bit_depth: BridgeSaveBitDepth::SameAsSource };
    preset(id, name, codec)
}

pub(crate) fn mp3(id: &str, name: &str) -> BridgeSavePreset {
    preset(id, name, BridgeSaveCodec::Mp3 { bitrate_kbps: 320 })
}

/// The pop-ups and the stack of one window.
pub(crate) struct SaveStage {
    root: FocusHandle,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    pickers: Vec<Entity<SaveFormatPicker>>,
}

impl Render for SaveStage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let content = div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .items_start()
            .children(self.pickers.iter().map(SaveFormatPicker::embed))
            .child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// A save dialog that waits for the test's answer.
pub(crate) struct Asked {
    pub(crate) folder: Option<PathBuf>,
    pub(crate) name: String,
    answer: PathAnswer,
}

pub(crate) struct Saving {
    pub(crate) stage: ComponentWindow<SaveStage>,
    pub(crate) handle: Arc<FakeAppHandle>,
    pub(crate) outputs: Entity<Outputs<FakeOutputs>>,
    pub(crate) last_used: Entity<BridgeSavePreset>,
    /// How many times a pop-up asked for the settings that edit the formats.
    pub(crate) edited: Rc<RefCell<usize>>,
    /// The dialogs a sheet has opened and nothing has answered.
    pub(crate) dialogs: Rc<RefCell<Vec<Asked>>>,
    /// The system's save dialog of each sheet started from now on: the stage's
    /// own, which waits for the test's answer, unless a test sets another.
    pub(crate) choose_file: ChooseSaveFile,
    /// The lines of the failures a Save as reported.
    pub(crate) failures: Rc<RefCell<Vec<String>>>,
    /// Why reads of the formats failed, which the pop-ups and the sheets show.
    pub(crate) formats_failures: Rc<RefCell<Vec<BridgeError>>>,
    /// The bugs that the reads of the formats reported.
    pub(crate) bugs: Arc<RecordingBugReporter>,
}

impl Saving {
    /// The window over a library with `presets`, `last_used` among them, whose
    /// name and write answer as `commands` sets them.
    pub(crate) async fn open(
        presets: Vec<BridgeSavePreset>,
        last_used: &str,
        commands: impl FnOnce(&mut FakeAlbumCommands),
    ) -> Self {
        let mut stage = ComponentWindow::open(|window, cx| {
            focus::bind_keys(cx);
            let theme = GpuiWindowTheme::fixed(
                GpuiTheme::resolve(Default::default(), WindowAppearance::Light),
                cx,
            );
            let strings = english().into_entity(cx);
            let root = cx.focus_handle();
            let stack = cx.new(|cx| {
                Presentations::new(root.clone(), theme.clone(), strings.clone(), true, window, cx)
            });
            SaveStage { root, stack, theme, strings, pickers: Vec::new() }
        })
        .await;
        let last = presets.iter().find(|preset| preset.id == last_used).unwrap().clone();
        let mut library = FakeLibrary::new("save");
        let saving = &mut library.seed.as_mut().unwrap().saving;
        saving.can_delete_save_preset = presets.len() > 1;
        saving.save_presets = presets;
        saving.last_save_preset = last.clone();
        library.album_writes.write = Some(Ok(()));
        library.album_writes.suggested_name = Some(Ok("04 Low Tide Hours".into()));
        commands(&mut library.album_writes);
        let handle = stage.app.host.prepared(Arc::new(library)).open(false).unwrap();
        let calls = handle.outputs();
        let bugs = Arc::new(RecordingBugReporter::default());
        let reporter = BugReports::new(bugs.clone());
        let outputs = stage.app.cx.new(|_| Outputs::new(calls, reporter));
        let last_used = stage.app.cx.new(|_| last);
        stage.app.settle().unwrap();
        let dialogs = Rc::<RefCell<Vec<Asked>>>::default();
        let asked = dialogs.clone();
        let choose_file: ChooseSaveFile = Rc::new(move |folder, name, answer, _, _| {
            // A window shows one dialog at a time.
            if !asked.borrow().is_empty() {
                return Some(Err(FilePanelError::AlreadyOpen));
            }
            asked.borrow_mut().push(Asked { folder, name, answer });
            Some(Ok(()))
        });
        Self {
            stage,
            handle,
            outputs,
            last_used,
            edited: Rc::default(),
            dialogs,
            choose_file,
            failures: Rc::default(),
            formats_failures: Rc::default(),
            bugs,
        }
    }

    /// Draw one more format pop-up in the window.
    pub(crate) fn add_picker(&mut self) -> WeakEntity<SaveFormatPicker> {
        let edited = self.edited.clone();
        let window = self.stage.window;
        let last_used = self.last_used.clone();
        let outputs = self.outputs.clone();
        let failed = self.formats_failed();
        let picker = self
            .stage
            .app
            .cx
            .update(|cx| {
                window.update(cx, |stage, _, cx| {
                    let parts = SaveFormatPickerParts {
                        last_used: last_used.read(cx).clone(),
                        open_formats: Rc::new(move |_, _| *edited.borrow_mut() += 1),
                        failed,
                        stack: stage.stack.clone(),
                        theme: stage.theme.clone(),
                        strings: stage.strings.clone(),
                    };
                    let unanswered = UnansweredCount::default();
                    let picker = SaveFormatPicker::new(&outputs, parts, unanswered, cx);
                    let shown = picker.downgrade();
                    stage.pickers.push(picker);
                    cx.notify();
                    shown
                })
            })
            .unwrap();
        self.stage.app.settle().unwrap();
        picker
    }

    /// Records in `formats_failures` why a read of the formats failed.
    fn formats_failed(&self) -> FormatsFailed {
        let failures = self.formats_failures.clone();
        Rc::new(move |error, _| failures.borrow_mut().push(error))
    }

    fn save_as(&self, stage: &SaveStage) -> TrackSaveAs<FakeOutputs, FakeAlbumCommands> {
        let edited = self.edited.clone();
        TrackSaveAs {
            export: self.handle.export(),
            outputs: self.outputs.clone(),
            last_save_preset: self.last_used.clone(),
            open_formats: Rc::new(move |_, _| *edited.borrow_mut() += 1),
            formats_failed: self.formats_failed(),
            choose_file: self.choose_file.clone(),
            stack: stage.stack.clone(),
            theme: stage.theme.clone(),
            strings: stage.strings.clone(),
        }
    }

    /// Start a track's Save as, as its menu does.
    pub(crate) fn start(&mut self, track: &str) {
        let failures = self.failures.clone();
        let window = self.stage.window;
        let track = track.to_owned();
        self.stage
            .app
            .cx
            .update(|cx| {
                window.update(cx, |stage, window, cx| {
                    let strings = stage.strings.clone();
                    let failed: SaveFailed = Rc::new(move |failure, cx| {
                        let line = failure.localized_line(strings.read(cx)).unwrap();
                        failures.borrow_mut().push(line);
                    });
                    let save = self.save_as(stage);
                    save.start(track, UnansweredCount::default(), failed, window, cx);
                })
            })
            .unwrap();
        self.stage.app.settle().unwrap();
    }

    /// Press the pop-up, which opens its menu.
    pub(crate) fn open_formats(&mut self) {
        self.choose_line("Open the formats", 3, "save-format");
    }

    /// Press a control of the menu, which may draw `draws` times: the press,
    /// the release, then each answer it shows.
    pub(crate) fn choose_line(&mut self, label: &'static str, draws: usize, id: &'static str) {
        let budget = WorkBudget::discrete(label)
            .allow_draws(draws, "GPUI draws the press, the release and each answer");
        self.stage.counted(budget, |window| window.click(id));
    }

    /// Press a control whose press changes what the window shows at most once.
    pub(crate) fn click(&mut self, id: &'static str) {
        self.stage.input("Press a control", |window| window.click(id));
    }

    /// The oldest unanswered dialog's folder and name.
    pub(crate) fn dialog(&self) -> (Option<PathBuf>, String) {
        let dialogs = self.dialogs.borrow();
        assert_eq!(dialogs.len(), 1, "one dialog is open");
        (dialogs[0].folder.clone(), dialogs[0].name.clone())
    }

    /// Answer the open dialog as the system does.
    pub(crate) fn answer(&mut self, result: FilePanelResult<PathBuf>) {
        let asked = self.dialogs.borrow_mut().pop().expect("a dialog is open");
        let budget = WorkBudget::discrete("Answer the save dialog");
        self.stage.counted(budget, |window| {
            window.visual.update(|window, cx| (asked.answer)(result, window, cx));
        });
    }

    /// Choose `path` in the open dialog.
    pub(crate) fn choose(&mut self, path: &str) {
        self.answer(Ok(Some(path.into())));
    }

    /// Each track that core was asked to save.
    pub(crate) fn saves(&self) -> Vec<String> {
        self.stage.app.host.line.arguments("save_track")
    }

    /// The arguments of the save of `track` to `path` in the format `preset`.
    pub(crate) fn saved(track: &str, path: &str, preset: &str) -> String {
        let path = bae_gpui_bae_kit::path_bytes(std::path::Path::new(path));
        format!("{track}, {path:?}, {preset}")
    }

    pub(crate) fn has_called(&self, name: &str, arguments: &str) -> bool {
        self.stage.app.host.line.calls().contains(&RecordedCall::new(name, arguments))
    }

    /// The format's name and extension that the picker shows.
    pub(crate) fn chosen(&self, picker: &WeakEntity<SaveFormatPicker>) -> (String, String) {
        self.stage.app.cx.read(|cx| {
            let picker = picker.upgrade().expect("the window shows the pop-up");
            let chosen = picker.read(cx).chosen();
            (chosen.id.clone(), bridge_save_codec_extension(&chosen.codec))
        })
    }

    /// Add `preset` as Settings does, which every open pop-up hears.
    pub(crate) fn add(&mut self, preset: BridgeSavePreset) {
        let strings = english();
        let new_presets = &self.handle.settings().stored.new_presets;
        new_presets.lock().unwrap().set(strings.zero_digit(), vec![Ok(preset)]);
        let outputs = self.outputs.clone();
        outputs.update(&mut self.stage.app.cx, |outputs, cx| {
            let add = outputs.add_new_save_preset(&strings, cx);
            cx.spawn(async move |_, _| {
                add.await.expect("core saves the format");
            })
            .detach();
        });
        self.stage.app.settle().unwrap();
    }

    /// Make a write of the formats, as Settings does.
    pub(crate) fn run<E: std::fmt::Debug + 'static>(
        &mut self,
        write: impl Future<Output = Result<impl Sized + 'static, E>> + 'static,
    ) {
        let executor = self.stage.app.cx.foreground_executor().clone();
        executor
            .spawn(async move {
                if let Err(error) = write.await {
                    panic!("{error:?}");
                }
            })
            .detach();
        self.stage.app.settle().unwrap();
    }

    /// Take the pop-ups out of the window, as closing their sheets does.
    pub(crate) fn close_pickers(&mut self) {
        let window = self.stage.window;
        self.stage
            .app
            .cx
            .update(|cx| {
                window.update(cx, |stage, _, cx| {
                    stage.pickers.clear();
                    cx.notify();
                })
            })
            .unwrap();
        self.stage.app.settle().unwrap();
    }

    pub(crate) fn finish(self) {
        let failures = self.formats_failures.borrow();
        assert!(failures.is_empty(), "no read of the formats failed: {failures:?}");
        drop(failures);
        self.stage.finish();
    }
}
