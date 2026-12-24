//! An inline field is as tall as a line of its own font inside the field's padding.

use bae_gpui_bae_kit::theme::{GpuiThemeTextStyle, ThemeSpace};
use gpui::{px, Pixels, TestAppContext};

use super::release_table_fixtures::{open_header, HeaderWindow};

/// The height of an inline field whose line is `style`'s.
fn box_height(style: GpuiThemeTextStyle) -> Pixels {
    let line = style.line_height.expect("the style states its line");
    px(22.).max(line + ThemeSpace::LINE * 2.)
}

fn height(window: &mut HeaderWindow, id: &'static str) -> Pixels {
    window.input.visual.debug_bounds(id).unwrap_or_else(|| panic!("{id} shows")).size.height
}

#[gpui::test]
async fn the_title_field_takes_its_height_from_its_text(_cx: &mut TestAppContext) {
    for _ in 0..2 {
        let mut window = open_header().await;
        assert_eq!(height(&mut window, "album-title"), box_height(GpuiThemeTextStyle::TITLE));
        window.finish();
    }
}

#[gpui::test]
async fn every_field_is_as_tall_as_its_own_font(_cx: &mut TestAppContext) {
    let mut window = open_header().await;
    assert_eq!(height(&mut window, "album-title"), box_height(GpuiThemeTextStyle::TITLE));
    for id in [
        "album-year",
        "release-year",
        "label-name-0",
        "label-catalog-number-0",
        "label-name-1",
        "label-catalog-number-1",
        "barcode-0",
    ] {
        assert_eq!(height(&mut window, id), box_height(GpuiThemeTextStyle::BODY), "{id}");
    }
    window.finish();
}
