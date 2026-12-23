use bae_gpui_bae_kit::{text_direction::TextDirection, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{control::Control, GpuiRow, GpuiSwitch};
use gpui::{AnyElement, App, SharedString, Window};

/// A settings switch whose explanation is the row's second line, with room
/// after the title for a help button.
pub struct SettingToggleRow {
    /// The switch, whose label is the row's title. The help button stays
    /// usable while the switch is disabled.
    pub control: Control,
    pub note: Option<SharedString>,
    pub info: Option<AnyElement>,
    pub on: bool,
}

impl SettingToggleRow {
    /// The row, whose switch hands the value the person turns it to to `set`.
    pub fn row(
        self,
        set: impl Fn(bool, &mut Window, &mut App) + 'static,
        direction: TextDirection,
        theme: GpuiTheme,
        cx: &App,
    ) -> GpuiRow {
        let Self { control, note, info, on } = self;
        let mut row = GpuiRow::new(control.label.clone());
        row.note = note.map(Into::into);
        row.info = info;
        row.controls.push(GpuiSwitch { control, on, direction, theme }.on_change(set, cx));
        row
    }
}
