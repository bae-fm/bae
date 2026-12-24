//! The Storage Manager's inspector, footer and toolbar.

mod fast_value_glide_tests;
mod inspector_window;
mod redundant_icons_hidden_tests;
mod storage_footer_tests;
mod storage_inspector_tests;
mod storage_manager_action_tests;
mod storage_manager_column_tests;
mod storage_manager_layout_tests;
mod storage_manager_list_tests;
mod storage_manager_restore_tests;
mod storage_manager_selection_tests;
mod storage_toolbar_tests;
mod window_stage;

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::DesktopTimeZone,
    theme::{AccentChoice, GpuiWindowTheme},
};
use bae_gpui_bae_kit_services::DeviceTimeZone;
use bae_gpui_storage_manager::StorageBarLook;
use gpui::{App, AppContext, Render};

use crate::{
    component_window::{dark_theme, ComponentWindow},
    test_strings::strings_in,
};

/// The look of the footer and toolbar under test, in `language` and at UTC.
fn look(language: &str, cx: &mut App) -> StorageBarLook {
    let strings = strings_in(language);
    let time_zone = DeviceTimeZone::default();
    time_zone.set(Some(DesktopTimeZone::UTC));
    let time_zone = cx.new(|_| time_zone);
    StorageBarLook {
        strings: cx.new(|_| strings),
        theme: GpuiWindowTheme::fixed(dark_theme(AccentChoice::Mint), cx),
        time_zone,
        report_bug: Rc::new(|bug| panic!("{bug}")),
    }
}

/// The names of the controls that the next `stops` steps of keyboard focus reach, in a window
/// whose accessibility tree is active.
fn tab_stops<View: Render>(test: &mut ComponentWindow<View>, stops: usize) -> Vec<String> {
    (0..stops)
        .map(|_| {
            test.input.visual.update(|window, cx| window.focus_next(cx));
            test.app.settle().unwrap();
            let tree = test.input.tree();
            let focused = tree["gpui_focus"].as_str().expect("a control has focus");
            tree["nodes"][focused]["aria"]["label"].as_str().expect("it has a name").to_owned()
        })
        .collect()
}
