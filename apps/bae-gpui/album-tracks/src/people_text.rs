//! A row's names as one sentence, each linked to the person's page.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{NameRun, NameSentence},
    text_direction::TextDirection,
    theme::GpuiTheme,
    BridgePersonLink,
};
use bae_gpui_bae_kit_views::shot_elements::{shown_painted_text, unspoken};
use bae_gpui_components::GpuiLinkText;
use gpui::{
    div, prelude::FluentBuilder, App, ElementId, InteractiveElement, IntoElement, ParentElement,
    RenderOnce, Rgba, Role, SharedString, StatefulInteractiveElement, Styled, Window,
};

/// Opens the page a name links to.
pub type OpenLink = Rc<dyn Fn(BridgePersonLink, &mut Window, &mut App)>;

/// The names of a row as one sentence, joined as the viewer's language joins a
/// list, with each name linked to the person's page. The names follow each other
/// in the translation's direction. The words between them take the color of the
/// text around them, as the names do unless `tint` colors them.
#[derive(IntoElement)]
pub struct GpuiPeopleText {
    /// Tells these names' links from the page's other links.
    pub id: SharedString,
    pub sentence: NameSentence,
    /// The names' color.
    pub tint: Option<Rgba>,
    /// Cut the sentence with an ellipsis where it would take a second line.
    pub one_line: bool,
    pub direction: TextDirection,
    pub theme: GpuiTheme,
    pub open: OpenLink,
}

impl RenderOnce for GpuiPeopleText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        // A shot reads names with words between or before them as one sentence.
        let words = self.sentence.runs.iter().any(|run| run.page.is_none()).then(|| {
            SharedString::from(
                self.sentence.runs.iter().map(|run| run.text.as_str()).collect::<String>(),
            )
        });
        // A line breaks before a name, so the words after a name stay with it.
        let mut phrases: Vec<Vec<(usize, NameRun)>> = Vec::new();
        for run in self.sentence.runs.into_iter().enumerate() {
            match phrases.last_mut().filter(|_| run.1.page.is_none()) {
                Some(phrase) => phrase.push(run),
                None => phrases.push(vec![run]),
            }
        }
        let phrases = phrases.into_iter().map(|phrase| {
            let view = self.direction.row(div());
            let view = view.when(self.one_line, |view| view.min_w_0().truncate());
            view.children(phrase.into_iter().map(|(index, run)| {
                match run.page {
                    Some(page) => {
                        let open = self.open.clone();
                        GpuiLinkText {
                            id: ElementId::NamedInteger(self.id.clone(), index as u64),
                            text: run.text.into(),
                            tint: self.tint,
                            theme: self.theme,
                            open: Rc::new(move |window, cx| open(page.clone(), window, cx)),
                        }
                        .into_any_element()
                    }
                    // Not `shown_text`: a shot records the sentence these words
                    // are part of, below.
                    None => {
                        // Words with no letters of their own, such as a comma,
                        // read in the translation's direction.
                        let shown = match self.direction {
                            TextDirection::LeftToRight => run.text.clone(),
                            TextDirection::RightToLeft => format!("{}\u{200F}", run.text),
                        };
                        div()
                            .id(ElementId::NamedInteger(self.id.clone(), index as u64))
                            .role(Role::Label)
                            .aria_value(SharedString::from(run.text))
                            .child(shown)
                            .into_any_element()
                    }
                }
            }))
        });
        let view = self
            .direction
            .row(div())
            .when(!self.one_line, |view| view.flex_wrap())
            .when(self.one_line, |view| view.min_w_0().overflow_hidden())
            .children(phrases);
        match words {
            // A screen reader reads the sentence's names and words one by one.
            Some(words) => unspoken(shown_painted_text(view, words, cx)),
            None => view.into_any_element(),
        }
    }
}
