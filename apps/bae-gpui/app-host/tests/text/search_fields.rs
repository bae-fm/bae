//! A search field with a text longer than its room, without the keyboard and with it.

use bae_gpui_bae_kit::theme::{AccentChoice, GpuiWindowTheme};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::{GpuiSearchField, SearchFieldKind};
use bae_gpui_form_fields::{EditorOptions, InputKind};
use gpui::{
    div, px, App, AppContext, Context, Entity, IntoElement, Modifiers, ParentElement, Render,
    Styled, TestAppContext, Window,
};

use crate::{
    component_window::{dark_theme, painted_caret, ComponentWindow},
    field_reading::at_the_left,
    painted_scene::Painter,
    painted_texts::{from_left, paint},
};

const LONG_WORDS: &str = "Harbour lights over the quiet water and the hanging gardens";

struct NarrowSearch {
    field: Entity<GpuiSearchField>,
}

impl Render for NarrowSearch {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        ViewWorkCounter::root(at_the_left(div().w(px(200.)).child(self.field.clone())), cx)
    }
}

impl NarrowSearch {
    /// A search field with [`LONG_WORDS`], 200 points wide and without the focus.
    fn new(window: &mut Window, cx: &mut App) -> Self {
        let theme = GpuiWindowTheme::fixed(dark_theme(AccentChoice::Orchid), cx);
        let strings = cx.new(|_| crate::test_strings::english());
        let options = EditorOptions {
            id: "search".into(),
            label: "Search".into(),
            placeholder: "Search".into(),
            input: InputKind::Text,
        };
        let field = cx.new(|cx| {
            GpuiSearchField::new(
                SearchFieldKind::Search,
                options,
                LONG_WORDS.into(),
                theme,
                strings,
                window,
                cx,
            )
        });
        Self { field }
    }
}

#[test]
fn a_long_search_without_the_focus_ends_with_an_ellipsis() {
    let painted = Painter::new().paint(|window, cx| {
        let search = NarrowSearch::new(window, cx);
        cx.new(|_| search)
    });
    let letters = from_left(painted.sprites);
    let last = letters.last().expect("the field paints letters");
    let ellipsis = paint("…", None).sprites[0].bounds.size.height;
    assert_eq!(last.bounds.size.height, ellipsis);
}

#[gpui::test]
async fn a_long_search_with_the_focus_shows_its_end_at_the_caret(_cx: &mut TestAppContext) {
    let mut window = ComponentWindow::open(|window, cx| NarrowSearch::new(window, cx)).await;
    let field = window.app.cx.read(|cx| window.window.read(cx).unwrap().field.clone());
    let editor = window.app.cx.read(|cx| field.read(cx).editor().clone());
    editor.update(&mut window.app.cx, |editor, _| editor.freeze_caret());
    let end = LONG_WORDS.encode_utf16().count();
    let start = painted_caret(&mut window.input, &editor, 0);
    window.input("Click in the search field", |window| {
        window.visual.simulate_click(start.center(), Modifiers::none());
    });
    window.input("Move to the end", |window| window.shortcut("end"));

    // A value shown cut has the carets past its cut at one place.
    let shown_end = painted_caret(&mut window.input, &editor, end);
    assert!(shown_end.left() > painted_caret(&mut window.input, &editor, end - 5).left());
    assert!(shown_end.right() <= px(200.), "the end is in the field: {shown_end:?}");
    window.finish();
}
