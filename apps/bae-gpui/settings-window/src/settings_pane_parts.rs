use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme, BridgeConfig};
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_bae_kit_views::Presentations;
use bae_gpui_services::ui_store::UiStore;
use gpui::Entity;

use crate::ReportFailure;

/// What each Settings pane takes from its window, beside the stores it reads.
#[derive(Clone)]
pub(crate) struct SettingsPaneParts {
    pub(crate) strings: Entity<Strings>,
    pub(crate) theme: Entity<GpuiWindowTheme>,
    /// The window's menus, sheets and alerts.
    pub(crate) presentations: Entity<Presentations>,
    pub(crate) config: Entity<BridgeConfig>,
    pub(crate) unanswered: UnansweredCount,
    pub(crate) ui: Entity<UiStore>,
    pub(crate) report: ReportFailure,
}
