//! The *Save as* sheet of releases, and the folder panel that follows it.

use std::{path::PathBuf, rc::Rc};

use bae_gpui_bae_kit::{text, text_direction::TextDirection, theme::GpuiTheme};
use bae_gpui_bae_kit_services::{Downloads, ReleaseEditor, Sync};
use bae_gpui_bae_kit_views::{
    control::Control, ButtonAction, ButtonKind, EntitySheet, GpuiButton, WindowAction,
};
use bae_gpui_components::{
    GpuiSavePanelFormat, GpuiSheet, GpuiSheetFooter, SaveFormatPicker, SaveFormatPickerParts,
    SheetHeading, SheetLayout,
};
use bae_gpui_services::{
    file_panels::{FilePanel, FilePanelResult},
    outputs::OutputCalls,
};
use gpui::{px, AnyElement, App, AppContext, Context, Entity, FocusHandle, IntoElement, Window};

use super::{FolderAnswer, StorageActionRunner};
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
        let services = &runner.0;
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
        let answer: FolderAnswer = Box::new(move |chosen, window, cx| {
            // A cancelled sheet saves nothing.
            drop(panel.update(cx, |panel, cx| panel.answered(chosen, window, cx)));
        });
        let folder = self.runner.0.output_folder.read();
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
        self.runner.0.output_folder.write(&folder);
        let preset = self.picker.read(cx).chosen().id.clone();
        let runner = self.runner.clone();
        let failures = runner.failures(window);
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
        let services = &self.runner.0;
        let theme: GpuiTheme = services.theme.read(cx).theme();
        let strings = services.strings.read(cx);
        let cancel = cancel.clone();
        let cancel = GpuiButton::default().element(
            Control::new(
                "release-save-cancel",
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
                "release-save-continue",
                text!(strings, Core, "ui.gpui.save_as.continue").into_owned(),
                &self.proceed,
            ),
            theme,
            ButtonAction::Default,
            move |window, cx| {
                // A released sheet has closed.
                drop(panel.update(cx, |panel, cx| panel.choose_folder(window, cx)));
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
                pop_up: SaveFormatPicker::embed(&self.picker),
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
