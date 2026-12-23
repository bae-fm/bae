//! The *Save as* sheet of a track, and the system's save dialog that follows it.

use std::{path::PathBuf, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_save_codec_extension,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeSavePreset,
};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, GpuiButton, PresentationId, Presentations,
    SheetFace, SheetRequest, WindowAction,
};
use bae_gpui_components::{
    GpuiSavePanelFormat, GpuiSheet, GpuiSheetFooter, SaveFormatPicker, SaveFormatPickerParts,
    SheetHeading, SheetLayout,
};
use bae_gpui_services::{
    file_panels::{FilePanelError, FilePanelResult},
    outputs::OutputCalls,
    track_save::TrackSave,
};
use gpui::{
    px, AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, WeakEntity, Window,
};

use crate::track_save_as::{
    ChooseSaveFile, SaveDialogAnswer, SaveFailed, SaveFailure, TrackSaveAs,
};

/// The sheet with the format to save in. *Continue…* opens the system's save
/// dialog, where the person names the file: the dialog takes no control of the
/// app.
pub(crate) struct TrackSavePanel<E> {
    export: Arc<E>,
    track: String,
    /// The file's name without its extension: core's suggestion, then what the
    /// person typed in the dialog.
    stem: String,
    /// The folder of the dialog's last answer, none before it answered.
    folder: Option<PathBuf>,
    picker: Entity<SaveFormatPicker>,
    choose_file: ChooseSaveFile,
    failed: SaveFailed,
    unanswered: UnansweredCount,
    stack: WeakEntity<Presentations>,
    presentation: Option<PresentationId>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    cancel: FocusHandle,
    proceed: FocusHandle,
}

impl<E: TrackSave> TrackSavePanel<E> {
    /// Show the sheet for `track`, whose file core suggests naming `stem`.
    pub(crate) fn open<C: OutputCalls>(
        save: TrackSaveAs<C, E>,
        track: String,
        stem: String,
        unanswered: UnansweredCount,
        failed: SaveFailed,
        window: &mut Window,
        cx: &mut App,
    ) {
        let read_failed = failed.clone();
        let picker = SaveFormatPicker::new(
            &save.outputs,
            SaveFormatPickerParts {
                last_used: save.last_save_preset.read(cx).clone(),
                open_formats: save.open_formats,
                failed: Rc::new(move |error, cx| read_failed(SaveFailure::Core(error), cx)),
                stack: save.stack.clone(),
                theme: save.theme.clone(),
                strings: save.strings.clone(),
            },
            unanswered.clone(),
            cx,
        );
        let proceed = cx.focus_handle().tab_stop(true);
        let focus = proceed.clone();
        let panel = cx.new(|cx| Self {
            export: save.export,
            track,
            stem,
            folder: None,
            picker,
            choose_file: save.choose_file,
            failed,
            unanswered,
            stack: save.stack.downgrade(),
            presentation: None,
            theme: save.theme,
            strings: save.strings,
            cancel: cx.focus_handle().tab_stop(true),
            proceed,
        });
        let weak = panel.downgrade();
        let cancel: WindowAction = Rc::new(move |window, cx| {
            // A released sheet has closed already.
            drop(weak.update(cx, |panel, cx| panel.close(window, cx)));
        });
        let shown = panel.clone();
        let close = cancel.clone();
        let face: SheetFace =
            Rc::new(move |covered, _, cx| shown.read(cx).face(&shown, &close, covered, cx));
        let presentation = save.stack.update(cx, |stack, cx| {
            let request = SheetRequest { face, focus, cancel: Some(cancel), scrim: true };
            stack.open_sheet(request, window, cx)
        });
        panel.update(cx, |panel, _| panel.presentation = Some(presentation));
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let (Some(stack), Some(presentation)) = (self.stack.upgrade(), self.presentation) {
            stack.update(cx, |stack, cx| stack.withdraw(presentation, window, cx));
        }
    }

    /// Ask the system where to save, under the name and the chosen format's
    /// extension.
    fn choose_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let chosen = self.picker.read(cx).chosen().clone();
        let name = format!("{}.{}", self.stem, bridge_save_codec_extension(&chosen.codec));
        let panel = cx.weak_entity();
        let answer: SaveDialogAnswer = Box::new(move |result, window, cx| {
            // A cancelled sheet saves nothing.
            drop(panel.update(cx, |panel, cx| panel.answered(chosen, result, window, cx)));
        });
        match (self.choose_file)(self.folder.clone(), name, answer, window, cx) {
            // The dialog of an earlier press is on screen.
            Some(Ok(()) | Err(FilePanelError::AlreadyOpen)) => {}
            Some(Err(error)) => (self.failed)(SaveFailure::Dialog(error), cx),
            // The library has closed.
            None => self.close(window, cx),
        }
    }

    /// Save to the dialog's answer when it names a file in the format the
    /// dialog was opened for, which is still the chosen one. Otherwise keep the
    /// name and ask again, so the person confirms the path that is written.
    fn answered(
        &mut self,
        asked: BridgeSavePreset,
        result: FilePanelResult<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let path = match result {
            Ok(Some(path)) => path,
            // The person cancelled the dialog.
            Ok(None) => return,
            Err(error) => return (self.failed)(SaveFailure::Dialog(error), cx),
        };
        let Some(name) = path.file_name().map(|name| name.to_string_lossy().into_owned()) else {
            let error = FilePanelError::InvalidSelection;
            return (self.failed)(SaveFailure::Dialog(error), cx);
        };
        let picker = self.picker.read(cx);
        let chosen = picker.chosen();
        let extension = bridge_save_codec_extension(&chosen.codec);
        let typed = name.rsplit_once('.');
        let named = typed.is_some_and(|(_, typed)| typed.eq_ignore_ascii_case(&extension));
        if named && chosen.id == asked.id && chosen.codec == asked.codec {
            let preset = chosen.id.clone();
            self.save(path, preset, cx);
            self.close(window, cx);
            return;
        }
        // The extension of any format gives way to the chosen one's. Other dots
        // are part of the name.
        let stem = typed.filter(|(_, typed)| {
            picker.formats().iter().chain([&asked]).any(|format| {
                bridge_save_codec_extension(&format.codec).eq_ignore_ascii_case(typed)
            })
        });
        self.stem = stem.map_or(name.as_str(), |(stem, _)| stem).to_owned();
        self.folder = path.parent().map(Into::into);
        self.choose_file(window, cx);
    }

    /// Write the file in a task that nothing cancels: the person asked for it,
    /// so closing the screen or another save leaves this one running.
    fn save(&self, path: PathBuf, preset: String, cx: &mut Context<Self>) {
        let write = self.export.clone().save_track(self.track.clone(), &path, preset);
        let mut command = self.unanswered.command();
        let failed = self.failed.clone();
        cx.spawn(async move |_, cx| {
            if let Err(error) = command.run(write).await {
                cx.update(|cx| failed(SaveFailure::Core(error), cx));
            }
        })
        .detach();
    }

    fn face(
        &self,
        panel: &Entity<Self>,
        cancel: &WindowAction,
        covered: bool,
        cx: &App,
    ) -> AnyElement {
        let theme: GpuiTheme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let cancel = cancel.clone();
        let cancel = GpuiButton::default().element(
            Control::new(
                "save-cancel",
                text!(strings, Localizable, "Cancel").into_owned(),
                &self.cancel,
            ),
            theme,
            ButtonAction::Press,
            move |window, cx| cancel(window, cx),
            cx,
        );
        let panel = panel.downgrade();
        let proceed = GpuiButton { kind: ButtonKind::Primary, ..Default::default() }.element(
            Control::new(
                "save-continue",
                text!(strings, Core, "ui.gpui.save_as.continue").into_owned(),
                &self.proceed,
            ),
            theme,
            ButtonAction::Default,
            move |window, cx| {
                // A released sheet has closed.
                drop(panel.update(cx, |panel, cx| panel.choose_file(window, cx)));
            },
            cx,
        );
        GpuiSheet {
            width: px(560.),
            layout: SheetLayout::Content(Some(SheetHeading {
                title: text!(strings, Localizable, "Save as").into_owned().into(),
                message: None,
            })),
            content: GpuiSavePanelFormat {
                label: text!(strings, Localizable, "Format:").into_owned().into(),
                pop_up: self.picker.clone().into_any_element(),
                direction: TextDirection::translated(strings),
                theme,
            }
            .into_any_element(),
            footer: Some(
                GpuiSheetFooter {
                    leading: Vec::new(),
                    trailing: vec![cancel.into_any_element(), proceed.into_any_element()],
                }
                .into_any_element(),
            ),
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }
}
