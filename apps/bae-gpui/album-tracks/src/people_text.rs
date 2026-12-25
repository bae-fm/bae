//! A row's names as one sentence, each linked to the person's page.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::{NameRun, NameSentence},
    text_direction::TextDirection,
    theme::GpuiTheme,
    BridgePersonLink,
};
use bae_gpui_bae_kit_views::WindowAction;
use bae_gpui_components::{
    link_under_pointer, GpuiLinkText, HoverLink, LinkBox, LinkedText, TextLink,
};
use gpui::{
    div, prelude::FluentBuilder, App, ElementId, IntoElement, ParentElement, RenderOnce, Rgba,
    SharedString, Styled, Window,
};

/// Opens the page a name links to.
pub type OpenLink = Rc<dyn Fn(BridgePersonLink, &mut Window, &mut App)>;

/// The names of a row as one sentence, joined as the viewer's language joins a
/// list, with each name linked to the person's page. The sentence reads in the
/// translation's direction. The words between the names take the color of the
/// text around them, as the names do unless `tint` colors them.
#[derive(IntoElement)]
pub struct GpuiPeopleText {
    /// Tells these names' links from the page's other links.
    pub id: SharedString,
    pub sentence: NameSentence,
    /// The names' color.
    pub tint: Option<Rgba>,
    /// Keep the sentence to one line and cut it at its end with an ellipsis.
    pub one_line: bool,
    pub direction: TextDirection,
    pub theme: GpuiTheme,
    pub open: OpenLink,
}

impl RenderOnce for GpuiPeopleText {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let (one_line, direction) = (self.one_line, self.direction);
        let sentence = match self.sentence.runs.as_slice() {
            // A sentence that is one name is a link, not a text with a link in it.
            [NameRun { text, page: Some(page) }] => GpuiLinkText {
                id: self.link_id(0),
                text: text.clone().into(),
                tint: self.tint,
                theme: self.theme,
                open: self.open_page(page.clone()),
            }
            .into_any_element(),
            _ => self.linked_text(window, cx).into_any_element(),
        };
        let line = div()
            .min_w_0()
            .when(one_line, |view| view.truncate())
            .when(direction.is_rtl(), |view| view.text_right())
            .child(sentence);
        div().flex().min_w_0().child(line)
    }
}

impl GpuiPeopleText {
    /// The id of the link of the run at `index`.
    fn link_id(&self, index: usize) -> ElementId {
        ElementId::NamedInteger(self.id.clone(), index as u64)
    }

    fn open_page(&self, page: BridgePersonLink) -> WindowAction {
        let open = self.open.clone();
        Rc::new(move |window, cx| open(page.clone(), window, cx))
    }

    /// The sentence as one text, with a link over each name that has a page.
    fn linked_text(&self, window: &mut Window, cx: &mut App) -> LinkedText {
        let runs: Vec<_> =
            self.sentence.runs.iter().map(|run| (run.text.as_str(), run.page.is_some())).collect();
        let (text, names) = self.direction.sentence(&runs);
        let pages = self.sentence.runs.iter().enumerate();
        let pages = pages.filter_map(|(index, run)| Some((index, run.page.clone()?)));
        let links = pages.zip(names).map(|((index, page), range)| TextLink {
            range,
            id: self.link_id(index),
            color: self.tint,
            open: self.open_page(page),
        });
        let links = links.collect();
        let id = ElementId::from(self.id.clone());
        let hovered =
            window.use_keyed_state((id.clone(), "hovered-link"), cx, |_, _| None::<LinkBox>);
        let under_pointer = *hovered.read(cx);
        let hover: HoverLink = Rc::new(move |link, over, cx| {
            hovered.update(cx, |hovered, cx| {
                let now = link_under_pointer(*hovered, link, over);
                if now != *hovered {
                    *hovered = now;
                    cx.notify();
                }
            })
        });
        LinkedText {
            id,
            text: text.into(),
            links,
            hovered: under_pointer,
            hover,
            theme: self.theme,
        }
    }
}
