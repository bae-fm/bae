use bae_gpui_bae_kit_views::{control::Control, AnchorBounds, GpuiRow, GpuiSwitch};
use bae_gpui_components::{BoxRow, GpuiBox};
use bae_gpui_settings_window::GpuiInfoTip;
use bae_gpui_shots_harness::{BaeShotLook, Scene};

use crate::scenes::{component, preview, ComponentDraw};

pub(super) const SCENES: [Scene<ComponentDraw>; 1] =
    [component("gpui.component.info-tip.after-a-row-name", |window, cx| {
        let look = BaeShotLook::COMPONENT;
        let theme = look.theme();
        let focus = cx.focus_handle();
        let tip = GpuiInfoTip {
            control: Control::new("about-discogs", "About Discogs", &focus),
            anchor: AnchorBounds::default(),
            theme,
        };
        let switch = GpuiSwitch {
            control: Control::new("search-discogs", "Search Discogs", &cx.focus_handle()),
            on: false,
            direction: bae_gpui_bae_kit::text_direction::TextDirection::LeftToRight,
            theme,
        };
        let mut row = GpuiRow::new("Search Discogs");
        row.info = Some(tip.element(|_, _, _| (), cx));
        row.controls.push(switch.on_change(|_, _, _| (), cx));
        let rows = vec![BoxRow::Row(Box::new(row))];
        preview(GpuiBox { rows, empty: None }.element(theme, &look.strings(), window, cx))
    })];
