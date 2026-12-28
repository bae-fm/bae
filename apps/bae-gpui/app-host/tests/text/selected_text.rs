//! How read-only text marks its selected words.

use bae_gpui_bae_kit::theme::{AccentChoice, GpuiTheme, GpuiThemeTextStyle};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::SelectableText;
use gpui::{
    div, Background, Context, IntoElement, ParentElement, Render, Styled, TestAppContext, Window,
};

use crate::component_window::{dark_theme, ComponentWindow};

struct Words {
    theme: GpuiTheme,
}

impl Render for Words {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let words = SelectableText {
            id: "words".into(),
            text: "Home music".into(),
            cut: None,
            single_line: true,
            theme: self.theme,
        };
        let text = GpuiThemeTextStyle::BODY.styled_div(true).child(words);
        ViewWorkCounter::root(div().p_4().flex().items_start().child(text), cx)
    }
}

#[gpui::test]
async fn selected_read_only_text_is_marked_as_a_fields_is(_cx: &mut TestAppContext) {
    let theme = dark_theme(AccentChoice::Orchid);
    let mut window = ComponentWindow::open(move |_, _| Words { theme }).await;

    window.input("Click the words", |input| input.click("words"));
    window.input("Select the words", |input| input.shortcut("ctrl-a"));

    let marked: Background = theme.text_selection().into();
    window.input.visual.update(|window, _| {
        assert!(window.painted_quads().iter().any(|quad| quad.background == marked));
    });
    window.finish();
}
