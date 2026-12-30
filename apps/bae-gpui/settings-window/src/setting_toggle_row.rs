use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit_views::{control::Control, GpuiRow, GpuiSwitch};
use gpui::{App, SharedString, Window};

/// A settings switch whose explanation is the row's second line.
pub struct SettingToggleRow {
    /// The switch, whose label is the row's title.
    pub control: Control,
    pub note: Option<SharedString>,
    pub on: bool,
}

impl SettingToggleRow {
    /// The row, whose switch hands the value the person turns it to to `set`.
    pub fn row(
        self,
        set: impl Fn(bool, &mut Window, &mut App) + 'static,
        theme: GpuiTheme,
        cx: &App,
    ) -> GpuiRow {
        let Self { control, note, on } = self;
        let mut row = GpuiRow::new(control.label.clone());
        row.note = note.map(Into::into);
        row.controls.push(GpuiSwitch { control, on, theme }.on_change(set, cx));
        row
    }
}
