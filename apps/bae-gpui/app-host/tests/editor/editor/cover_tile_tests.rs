//! Where a cover's tile puts its lines.

use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{AccentChoice, GpuiWindowTheme},
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_import_confirmation::GpuiCoverTile;
use gpui::{
    div, px, Context, Entity, FocusHandle, IntoElement, ParentElement, Render, Styled,
    TestAppContext, Window,
};

use crate::{
    component_window::{dark_theme, ComponentWindow},
    test_strings::strings_in,
};

/// The saved cover's tile alone in a window.
struct SavedCover {
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    focus: FocusHandle,
}

impl Render for SavedCover {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let tile = GpuiCoverTile {
            name: "front.jpg".into(),
            count_line: None,
            cover: true,
            selected: false,
            width: px(200.),
            open: std::rc::Rc::new(|_, _| {}),
            theme: self.theme.read(cx).theme(),
        };
        let picture = div().size_full().into_any_element();
        let strings = self.strings.read(cx);
        let tile = tile.element("saved-cover", &self.focus, true, picture, |_, _| {}, strings, cx);
        ViewWorkCounter::root(div().flex().child(tile), cx)
    }
}

#[gpui::test]
async fn a_cover_tiles_name_starts_at_its_right_edge_in_hebrew(_cx: &mut TestAppContext) {
    let mut window = ComponentWindow::open(|_, cx| SavedCover {
        theme: GpuiWindowTheme::fixed(dark_theme(AccentChoice::STANDARD), cx),
        strings: strings_in("he").into_entity(cx),
        focus: cx.focus_handle(),
    })
    .await;
    let tile = window.input.visual.debug_bounds("saved-cover").expect("the tile is drawn");
    let texts = window.input.painted_texts();
    let name = texts.iter().find(|(words, _)| words == "front.jpg");
    let name = name.unwrap_or_else(|| panic!("the tile names its picture: {texts:?}")).1;
    assert_eq!(name.right(), tile.right(), "{name:?} {tile:?}");
    window.finish();
}
