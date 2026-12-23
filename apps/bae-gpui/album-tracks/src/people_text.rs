//! A row's names as one sentence, each linked to the person's page.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{NameRun, NameSentence},
    theme::GpuiTheme,
    BridgePersonLink,
};
use bae_gpui_bae_kit_views::shot_elements::shot_text;
use bae_gpui_components::GpuiLinkText;
use gpui::{
    div, App, ElementId, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window,
};

/// Opens the page a name links to.
pub type OpenLink = Rc<dyn Fn(BridgePersonLink, &mut Window, &mut App)>;

/// The names of a row as one sentence, joined as the viewer's language joins a
/// list, with each name linked to the person's page. The names and the words
/// between them take the color of the text around them.
#[derive(IntoElement)]
pub struct GpuiPeopleText {
    /// Tells these names' links from the page's other links.
    pub id: SharedString,
    pub sentence: NameSentence,
    pub theme: GpuiTheme,
    pub open: OpenLink,
}

impl RenderOnce for GpuiPeopleText {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        // A line breaks before a name, so the words after a name stay with it.
        let mut phrases: Vec<Vec<(usize, NameRun)>> = Vec::new();
        for run in self.sentence.runs.into_iter().enumerate() {
            match phrases.last_mut().filter(|_| run.1.page.is_none()) {
                Some(phrase) => phrase.push(run),
                None => phrases.push(vec![run]),
            }
        }
        let phrases = phrases.into_iter().map(|phrase| {
            div().flex().children(phrase.into_iter().map(|(index, run)| match run.page {
                Some(page) => {
                    let open = self.open.clone();
                    GpuiLinkText {
                        id: ElementId::NamedInteger(self.id.clone(), index as u64),
                        text: run.text.into(),
                        tint: None,
                        theme: self.theme,
                        open: Rc::new(move |window, cx| open(page.clone(), window, cx)),
                    }
                    .into_any_element()
                }
                None => shot_text(run.text, cx),
            }))
        });
        div().flex().flex_wrap().children(phrases)
    }
}
