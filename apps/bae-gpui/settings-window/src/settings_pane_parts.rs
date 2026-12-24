use std::{future::Future, io, path::Path};

use bae_gpui_bae_kit::{
    bridge_words::DisplayError,
    device_preferences::not_saved,
    strings::Strings,
    theme::{GpuiTheme, GpuiWindowTheme},
    BridgeConfig, BridgeError,
};
use bae_gpui_bae_kit_services::report_command;
use bae_gpui_bae_kit_store::{UnansweredCommand, UnansweredCount};
use bae_gpui_bae_kit_views::{focus::kept_focus, FailureNotice, NoticeLook, Presentations};
use bae_gpui_services::ui_store::UiStore;
use gpui::{AnyElement, App, Entity, Window};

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

    /// Sends a command that the pane draws no answer of. Its failure is
    /// reported as `operation`'s, also after the pane has closed.
    pub(crate) fn send(
        &self,
        operation: &'static str,
        command: impl Future<Output = Result<(), BridgeError>> + 'static,
        cx: &App,
    ) {
        let report = self.report.clone();
        report_command(&self.unanswered, command, cx, move |error, cx| {
            report(operation, &error, cx)
        });
    }

    /// Where the reads and commands of a pane's stores count.
    pub(crate) fn unanswered(&self) -> &UnansweredCount {
        &self.unanswered
    }

    /// A pane's notice of a failed read, with no Retry: the receivers' read answers again by
    /// itself, and choosing again replaces a saved choice that can't be read.
    pub(crate) fn failure_notice(
        &self,
        id: &'static str,
        failure: &DisplayError,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let details_focus = kept_focus(id, window, cx);
        let notice = FailureNotice {
            id,
            title: None,
            error: failure,
            look: NoticeLook::Filled(Default::default()),
            retry: None,
            details_focus,
        };
        notice.element(self.presentations.downgrade(), &self.strings, theme, cx)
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
        let error = not_saved(path, error, self.strings.read(cx));
        let window = window.window_handle().window_id();
        self.ui.update(cx, |ui, cx| ui.show_error(window, error, None, cx));
    }
}
