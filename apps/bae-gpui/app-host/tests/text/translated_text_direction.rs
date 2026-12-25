//! A translated text reads in its translation's direction, whichever word it starts with.

use std::ops::Range;

use bae_gpui_bae_kit::{
    bridge_words::DisplayError,
    text,
    theme::{AccentChoice, GpuiThemeTextStyle},
};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, GpuiErrorDetailsText};
use bae_gpui_components::SelectableText;
use gpui::{
    div, px, rgb, size, AppContext, Context, HighlightStyle, Hsla, IntoElement, ParentElement,
    Render, SharedString, Styled, StyledText, TestAppContext, Window,
};

use crate::{
    component_window::{dark_theme, ComponentWindow},
    painted_scene::{PaintedSprite, Painter},
    test_strings::strings_in,
};

const RED: u32 = 0xff0000;
const GREEN: u32 = 0x00ff00;

/// A text on one line, with the letters of one range in red and those of another in green.
struct TwoColored {
    text: SharedString,
    red: Range<usize>,
    green: Range<usize>,
}

impl Render for TwoColored {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let color = |color| HighlightStyle { color: Some(rgb(color).into()), ..Default::default() };
        let mut highlights = [(self.red.clone(), color(RED)), (self.green.clone(), color(GREEN))];
        highlights.sort_by_key(|(range, _)| range.start);
        let text = StyledText::new(self.text.clone()).with_highlights(highlights);
        GpuiThemeTextStyle::BODY.styled_div(true).whitespace_nowrap().child(text)
    }
}

/// Where the letters of two parts of a painted line are.
struct Line {
    /// Each letter's color, from left to right.
    colors: Vec<Hsla>,
}

impl Line {
    /// Paints `text`, the first `red` in it in red and the last `green` in it in green.
    fn paint(text: &str, red: &str, green: &str) -> Self {
        let red_start = text.find(red).expect("the text has the red part");
        let green_start = text.rfind(green).expect("the text has the green part");
        let view = TwoColored {
            text: text.to_owned().into(),
            red: red_start..red_start + red.len(),
            green: green_start..green_start + green.len(),
        };
        let mut letters: Vec<PaintedSprite> =
            Painter::new().paint_sized(size(px(800.), px(100.)), |_, cx| cx.new(|_| view)).sprites;
        letters.sort_by(|a, b| a.bounds.origin.x.as_f32().total_cmp(&b.bounds.origin.x.as_f32()));
        Self { colors: letters.iter().map(|letter| letter.color).collect() }
    }

    /// The places of the letters of `color`, counted from the left.
    fn places(&self, color: u32) -> Vec<usize> {
        let color = Hsla::from(rgb(color));
        (0..self.colors.len()).filter(|&place| self.colors[place] == color).collect()
    }

    /// The places of the `count` letters at the right end.
    fn rightmost(&self, count: usize) -> Vec<usize> {
        (self.colors.len() - count..self.colors.len()).collect()
    }
}

#[test]
fn a_hebrew_sentence_that_starts_with_bae_reads_from_the_right() {
    let strings = strings_in("he");
    let note = text!(strings, Core, "ui.gpui.settings.subsonic.password_note");
    let line = Line::paint(&note, "bae", ".");
    assert_eq!(line.places(RED), line.rightmost(3));
    assert_eq!(line.places(GREEN), [0]);
}

/// Checks that `language` paints the first file's name right of the second's, so that the arrow
/// between them points to the second.
fn assert_the_arrow_points_to_the_second_file(language: &str) {
    let strings = strings_in(language);
    let binding = text!(strings, Localizable, "%@ → %@", "ab.cue", "cd.flac");
    let line = Line::paint(&binding, "ab.cue", "cd.flac");
    assert_eq!(line.places(RED), line.rightmost("ab.cue".len()));
    assert_eq!(line.places(GREEN), (0.."cd.flac".len()).collect::<Vec<_>>());
}

#[test]
fn a_hebrew_arrow_between_two_latin_file_names_points_to_the_second() {
    assert_the_arrow_points_to_the_second_file("he");
}

#[test]
fn an_arabic_arrow_between_two_latin_file_names_points_to_the_second() {
    assert_the_arrow_points_to_the_second_file("ar");
}

#[test]
fn a_hebrew_sentence_that_starts_with_a_latin_name_reads_from_the_right() {
    let strings = strings_in("he");
    let busy = text!(strings, Core, "core.error.category.airplay_busy", "Abcd");
    let line = Line::paint(&busy, "Abcd", ".");
    assert_eq!(line.places(RED), line.rightmost(4));
    assert_eq!(line.places(GREEN), [0]);
}

#[test]
fn an_english_sentence_that_starts_with_a_hebrew_name_reads_from_the_left() {
    let strings = strings_in("en-US");
    let busy = text!(strings, Core, "core.error.category.airplay_busy", "אבגד");
    let line = Line::paint(&busy, "אבגד", ".");
    assert_eq!(line.places(RED), [0, 1, 2, 3]);
    assert_eq!(line.places(GREEN), line.rightmost(1));
}

/// A text that the pointer selects.
struct Selectable(SharedString);

impl Render for Selectable {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let words = SelectableText {
            id: "words".into(),
            text: self.0.clone(),
            cut: None,
            single_line: true,
            theme: dark_theme(AccentChoice::Orchid),
        };
        ViewWorkCounter::root(div().child(words), cx)
    }
}

#[gpui::test]
async fn copying_a_translated_text_leaves_the_marks_out(_cx: &mut TestAppContext) {
    let strings = strings_in("he");
    let note = text!(strings, Core, "ui.gpui.settings.subsonic.password_note").into_owned();
    assert!(note.starts_with('\u{2067}'), "{note:?}");
    let text = SharedString::from(note.clone());
    let mut window = ComponentWindow::open(move |_, _| Selectable(text)).await;
    window.input("Focus the words", |window| window.click("words"));
    window.input("Select the whole text", |window| window.shortcut("ctrl-a"));
    window.input("Copy the selection", |window| window.shortcut("ctrl-c"));
    let copied = window.input.visual.read_from_clipboard().and_then(|item| item.text());
    assert_eq!(copied.as_deref(), Some(note.trim_matches(['\u{2067}', '\u{2069}'])));
    window.finish();
}

#[test]
fn copying_error_details_keeps_the_causes_as_they_are() {
    let strings = strings_in("he");
    let line = text!(strings, Core, "core.error.category.airplay_busy", "Abcd").into_owned();
    assert!(line.contains('\u{2068}'), "{line:?}");
    let mut error = DisplayError::new(line);
    error.detail = Some("cause \u{2067}efg\u{2069}".into());

    let details = GpuiErrorDetailsText::from_failure(&error, "Title").expect("there are causes");

    assert_eq!(
        details.original(),
        "Abcd מבצע כעת התאמה עם מכשיר אחר. נסו שוב כשהוא יסיים.\ncause \u{2067}efg\u{2069}"
    );
}
