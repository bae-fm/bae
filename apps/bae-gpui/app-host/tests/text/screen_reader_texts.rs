//! A screen reader reads each text a window shows, once.

use bae_gpui_bae_kit_views::{
    shot_elements::{shown_mark, shown_text, unspoken},
    view_work_counter::ViewWorkCounter,
};
use bae_gpui_form_fields::InputKind;
use gpui::{
    div, AnyElement, App, AppContext, Context, Entity, InteractiveElement, IntoElement,
    ParentElement, Render, Role, StatefulInteractiveElement, StyleRefinement, Styled,
    TestAppContext, Window,
};

use crate::{component_window::ComponentWindow, field_reading::Field};

/// A view that draws what `draw` returns.
struct Drawn {
    draw: fn(&App) -> AnyElement,
}

impl Render for Drawn {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        (self.draw)(cx)
    }
}

/// The role and the words of each node a screen reader reads, in order.
fn read<View: Render>(window: &mut ComponentWindow<View>) -> Vec<(String, String)> {
    let nodes = window.input.read_aria().into_iter();
    nodes
        .map(|aria| {
            let words = aria["label"].as_str().or_else(|| aria["value"].as_str());
            (aria["role"].as_str().unwrap_or_default().into(), words.unwrap_or_default().into())
        })
        .collect()
}

async fn assert_reads(draw: fn(&App) -> AnyElement, expected: &[(&str, &str)]) {
    let mut window = ComponentWindow::open(move |_, _| Drawn { draw }).await;
    window.input.activate_accessibility();
    window.app.settle().unwrap();
    let expected: Vec<(String, String)> =
        expected.iter().map(|(role, words)| (role.to_string(), words.to_string())).collect();
    assert_eq!(read(&mut window), expected);
    window.finish();
}

fn line(words: &'static str, cx: &App) -> AnyElement {
    shown_text(words, cx)
}

#[gpui::test]
async fn equal_texts_from_one_helper_are_each_read_in_the_order_drawn(_cx: &mut TestAppContext) {
    let draw = |cx: &App| {
        let lines = [line("Same", cx), line("Other", cx), line("Same", cx)];
        div().children(lines).into_any_element()
    };
    assert_reads(draw, &[("Label", "Same"), ("Label", "Other"), ("Label", "Same")]).await;
}

#[gpui::test]
async fn a_text_is_read_without_the_marks_that_set_its_direction(_cx: &mut TestAppContext) {
    let draw = |cx: &App| shown_text("Play \u{2068}Name\u{2069}", cx);
    assert_reads(draw, &[("Label", "Play Name")]).await;
}

#[gpui::test]
async fn a_name_and_a_value_are_read_without_the_marks(_cx: &mut TestAppContext) {
    let draw = |_: &App| {
        let button = div()
            .id("button")
            .role(Role::Button)
            .aria_label("Play \u{2068}Name\u{2069}")
            .aria_description("\u{2067}More\u{2069}");
        let pop_up = div().id("pop-up").role(Role::ComboBox).aria_value("\u{2066}Chosen\u{2069}");
        div().child(button).child(pop_up).into_any_element()
    };
    let mut window = ComponentWindow::open(move |_, _| Drawn { draw }).await;
    window.input.activate_accessibility();
    window.app.settle().unwrap();
    let nodes = window.input.read_aria();
    assert_eq!(nodes[0]["label"], "Play Name");
    assert_eq!(nodes[0]["description"], "More");
    assert_eq!(nodes[1]["value"], "Chosen");
    window.finish();
}

#[gpui::test]
async fn a_field_reads_the_marks_that_the_person_typed(_cx: &mut TestAppContext) {
    const TYPED: &str = "\u{2067}abc\u{2069}";
    let mut field = Field::open(InputKind::Text, TYPED).await;
    assert_eq!(field.read(), TYPED);
    let nodes = field.base.input.read_aria();
    let input =
        nodes.iter().find(|node| node["role"] == "TextInput").expect("the field has a node");
    assert_eq!(input["value"], TYPED);
}

#[gpui::test]
async fn a_named_button_speaks_for_the_text_inside_it(_cx: &mut TestAppContext) {
    let draw = |cx: &App| {
        div()
            .id("button")
            .role(Role::Button)
            .aria_label("Save")
            .child(div().child(shown_text("Save changes", cx)))
            .into_any_element()
    };
    assert_reads(draw, &[("Button", "Save")]).await;
}

#[gpui::test]
async fn a_named_groups_text_is_read_after_its_name(_cx: &mut TestAppContext) {
    let draw = |cx: &App| {
        div()
            .id("group")
            .role(Role::Group)
            .aria_label("Volume")
            .child(shown_text("Loud", cx))
            .into_any_element()
    };
    assert_reads(draw, &[("Group", "Volume"), ("Label", "Loud")]).await;
}

#[gpui::test]
async fn a_mark_and_words_spoken_elsewhere_are_not_read(_cx: &mut TestAppContext) {
    let draw = |cx: &App| {
        div()
            .child(shown_text("Read", cx))
            .child(shown_mark("·", cx))
            .child(unspoken(div().child(shown_text("A copy", cx))))
            .into_any_element()
    };
    assert_reads(draw, &[("Label", "Read")]).await;
}

struct Kept;

impl Render for Kept {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div().child(shown_text("Kept", cx))
    }
}

struct Around {
    kept: Entity<Kept>,
}

impl Render for Around {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div()
            .child(shown_text("Around", cx))
            .child(self.kept.clone().cached(StyleRefinement::default().size_full()))
    }
}

#[gpui::test]
async fn a_cached_views_text_is_read_after_the_window_redraws(_cx: &mut TestAppContext) {
    let mut window = ComponentWindow::open(|_, cx| Around { kept: cx.new(|_| Kept) }).await;
    window.input.activate_accessibility();
    window.app.settle().unwrap();
    let before = read(&mut window);
    assert_eq!(before, [("Label".into(), "Around".into()), ("Label".into(), "Kept".into())]);

    let handle = window.window;
    window.app.cx.update(|cx| handle.update(cx, |_, _, cx| cx.notify())).unwrap();
    window.app.settle().unwrap();

    assert_eq!(read(&mut window), before);
    window.finish();
}
