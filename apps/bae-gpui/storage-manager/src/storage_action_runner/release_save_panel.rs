//! The *Save as* sheet of releases, and the folder panel that follows it.

use std::{path::PathBuf, rc::Rc};

use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit_services::{Downloads, ReleaseEditor, Sync};
use bae_gpui_bae_kit_views::{EntitySheet, WindowAction};
use bae_gpui_components::{GpuiSaveAsSheet, SaveAsButton, SaveFormatPicker, SaveFormatPickerParts};
use bae_gpui_services::{
    file_panels::{FilePanel, FilePanelResult, PathAnswer},
    outputs::OutputCalls,
};
use gpui::{AnyElement, App, AppContext, Context, Entity, FocusHandle, Window};

use super::StorageActionRunner;
use crate::storage_action_targets::Asked;

/// The sheet with the format to save releases in. *Continue…* opens the folder panel, and
/// cancelling that panel returns here.
pub(super) struct ReleaseSavePanel<E, S, D, C: OutputCalls> {
    runner: StorageActionRunner<E, S, D, C>,
    asked: Asked,
    picker: Entity<SaveFormatPicker>,
    presented: Option<EntitySheet>,
    /// Whether this sheet's folder panel is on screen.
    panel_open: bool,
    cancel: FocusHandle,
    proceed: FocusHandle,
}

impl<E, S, D, C> ReleaseSavePanel<E, S, D, C>
where
    E: ReleaseEditor,
    S: Sync,
    D: Downloads,
    C: OutputCalls,
{
    pub(super) fn open(
        runner: StorageActionRunner<E, S, D, C>,
        asked: Asked,
        window: &mut Window,
        cx: &mut App,
    ) {
        let services = &runner.services;
        let failures = runner.failures(window);
        let picker = SaveFormatPicker::new(
            &services.outputs,
            SaveFormatPickerParts {
                last_used: services.last_save_preset.read(cx).clone(),
                open_formats: runner.edit_formats(),
                failed: Rc::new(move |error, cx| failures.show(&error, cx)),
                stack: services.stack.clone(),
                theme: services.theme.clone(),
                strings: services.strings.clone(),
            },
            services.unanswered.clone(),
            cx,
        );
        let stack = services.stack.clone();
        let proceed = cx.focus_handle().tab_stop(true);
        let focus = proceed.clone();
        let panel = cx.new(|cx| Self {
            runner: runner.clone(),
            asked,
            picker,
            presented: None,
            panel_open: false,
            cancel: cx.focus_handle().tab_stop(true),
            proceed,
        });
        let presented =
            EntitySheet::open(&stack, &panel, focus, Self::face, Self::close, window, cx);
        panel.update(cx, |panel, _| panel.presented = Some(presented));
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(presented) = &self.presented {
            presented.withdraw(window, cx);
        }
    }

    fn choose_folder(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.panel_open {
            return;
        }
        let panel = cx.weak_entity();
        let answer: PathAnswer = Box::new(move |chosen, window, cx| {
            // A cancelled sheet saves nothing.
            panel.update_unless_released(cx, |panel, cx| panel.answered(chosen, window, cx));
        });
        let folder = self.runner.services.output_folder.read();
        self.panel_open =
            self.runner.ask_for_folder(FilePanel::output_directory(folder), answer, window, cx);
    }

    fn answered(
        &mut self,
        chosen: FilePanelResult<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.panel_open = false;
        let Some(folder) = self.runner.chosen(chosen, window, cx) else { return };
        self.runner.remember_folder(&folder, window, cx);
        let preset = self.picker.read(cx).chosen().id.clone();
        let runner = self.runner.clone();
        let failures = runner.export_failures(window, cx);
        self.asked.clone().accept(cx, move |release_ids, cx| {
            runner.queue_saves(release_ids, folder, preset, failures, cx);
        });
        self.close(window, cx);
    }

    fn face(
        &self,
        panel: &Entity<Self>,
        cancel: &WindowAction,
        covered: bool,
        cx: &App,
    ) -> AnyElement {
        let services = &self.runner.services;
        let theme: GpuiTheme = services.theme.read(cx).theme();
        let strings = services.strings.read(cx);
        let panel = panel.downgrade();
        GpuiSaveAsSheet {
            pop_up: SaveFormatPicker::embed(&self.picker),
            cancel: SaveAsButton { id: "release-save-cancel", focus: &self.cancel },
            proceed: SaveAsButton { id: "release-save-continue", focus: &self.proceed },
            covered,
        }
        .element(
            cancel.clone(),
            move |window, cx| {
                // A released sheet has closed.
                panel.update_unless_released(cx, |panel, cx| panel.choose_folder(window, cx));
            },
            theme,
            strings,
            cx,
        )
    }
}
