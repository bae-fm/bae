use std::{io, path::Path};

use bae_gpui_bae_kit::{
    bridge_words::DisplayError, diagnostics::error_preference_save, strings::Strings, text,
    theme::GpuiWindowTheme, BridgeConfig,
};
use bae_gpui_bae_kit_store::{UnansweredCommand, UnansweredCount};
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_services::ui_store::UiStore;
use gpui::{App, Entity, Window};

use crate::ReportFailure;

/// What each Settings pane takes from its window, beside the stores it reads.
#[derive(Clone)]
pub struct SettingsPaneParts {
    pub(crate) strings: Entity<Strings>,
    pub(crate) theme: Entity<GpuiWindowTheme>,
    /// The window's menus, sheets and alerts.
    pub(crate) presentations: Entity<Presentations>,
    pub(crate) config: Entity<BridgeConfig>,
    unanswered: UnansweredCount,
    pub(crate) ui: Entity<UiStore>,
    pub(crate) report: ReportFailure,
}

impl SettingsPaneParts {
    pub fn new(
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        presentations: Entity<Presentations>,
        config: Entity<BridgeConfig>,
        unanswered: UnansweredCount,
        ui: Entity<UiStore>,
        report: ReportFailure,
    ) -> Self {
        Self { strings, theme, presentations, config, unanswered, ui, report }
    }

    /// Counts a command that a pane sends core, until the command ends.
    pub(crate) fn command(&self) -> UnansweredCommand {
        self.unanswered.command()
    }

    /// Where the reads and commands of a pane's stores count.
    pub(crate) fn unanswered(&self) -> &UnansweredCount {
        &self.unanswered
    }

    /// Says in `window`'s alert that a choice bae keeps on this computer, in the file at `path`,
    /// was not saved.
    pub(crate) fn preference_not_saved(
        &self,
        path: &Path,
        error: &io::Error,
        window: &Window,
        cx: &mut App,
    ) {
        error_preference_save(path, error);
        let strings = self.strings.read(cx);
        let line = text!(strings, Core, "ui.gpui.settings.not_saved");
        let error = DisplayError {
            detail: Some(error.to_string()),
            ..DisplayError::new(line.into_owned())
        };
        let window = window.window_handle().window_id();
        self.ui.update(cx, |ui, cx| ui.show_error(window, error, None, cx));
    }
}
