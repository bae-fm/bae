//! A paragraph whose links are words inside it.

use std::{ops::Range, rc::Rc};

use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_components::{HoverLink, LinkBox, LinkedText, TextLink};
use gpui::{div, AnyElement, App, ElementId, IntoElement, ParentElement, SharedString, Window};
use url::Url;

/// Opens the page a link names.
pub(crate) type OpenLink = Rc<dyn Fn(Url, &mut Window, &mut App)>;

/// A paragraph read from a catalog string whose links are written `[words](address)`. Each link
/// draws in the accent color and underlines under the pointer, a reader hears it as a link and Tab
/// reaches it.
pub(crate) struct LinkedParagraph {
    text: SharedString,
    links: Vec<(Range<usize>, Url)>,
}

impl LinkedParagraph {
    pub(crate) fn new(markdown: &str) -> Self {
        let mut text = String::new();
        let mut links = Vec::new();
        let mut rest = markdown;
        while let Some((before, words, address, after)) = next_link(rest) {
            text.push_str(before);
            let start = text.len();
            text.push_str(words);
            let url = Url::parse(address).expect("the catalog's links are web addresses");
            links.push((start..text.len(), url));
            rest = after;
        }
        text.push_str(rest);
        Self { text: text.into(), links }
    }

    /// The paragraph named `id`, whose links `open` opens. The link with the box `hovered`
    /// underlines, and `hover` hears of the pointer.
    pub(crate) fn element(
        self,
        id: &'static str,
        theme: GpuiTheme,
        hovered: Option<LinkBox>,
        hover: HoverLink,
        open: OpenLink,
    ) -> AnyElement {
        let links = self.links.into_iter().enumerate().map(|(place, (range, url))| {
            let open = open.clone();
            TextLink {
                range,
                id: ElementId::from((ElementId::from(id), format!("link-{place}-0"))),
                color: Some(theme.accent()),
                open: Rc::new(move |window, cx| open(url.clone(), window, cx)),
            }
        });
        let links = links.collect();
        let linked =
            LinkedText { id: ElementId::from(id), text: self.text, links, hovered, hover, theme };
        div().child(linked).into_any_element()
    }
}

/// The first link in `markdown`: what comes before it, its words, its address and what follows.
fn next_link(markdown: &str) -> Option<(&str, &str, &str, &str)> {
    let open = markdown.find('[')?;
    let (before, from_open) = markdown.split_at(open);
    let (words, from_words) = from_open[1..].split_once("](")?;
    let (address, after) = from_words.split_once(')')?;
    Some((before, words, address, after))
}
