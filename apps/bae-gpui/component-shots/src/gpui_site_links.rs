use std::rc::Rc;

use bae_gpui_bae_kit::{text_direction::TextDirection, SiteMarkKind};
use bae_gpui_components::{GpuiSiteLink, GpuiSiteLinks};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, px, AnyElement, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

const SITES: [(&str, SiteMarkKind); 11] = [
    ("MusicBrainz", SiteMarkKind::Website),
    ("Discogs", SiteMarkKind::Discogs),
    ("AllMusic", SiteMarkKind::AllMusic),
    ("Apple Music", SiteMarkKind::AppleMusic),
    ("Bandcamp", SiteMarkKind::Bandcamp),
    ("Deezer", SiteMarkKind::Deezer),
    ("Genius", SiteMarkKind::Genius),
    ("Musik-Sammler", SiteMarkKind::MusikSammler),
    ("Rate Your Music", SiteMarkKind::RateYourMusic),
    ("Spotify", SiteMarkKind::Spotify),
    ("Wikidata", SiteMarkKind::Wikidata),
];

pub(super) const SCENES: [Scene<ComponentDraw>; 3] = [
    component("gpui.component.site-links.a-few-sites", |_, _| draw(3)),
    component("gpui.component.site-links.every-catalog", |_, _| draw(SITES.len())),
    component("gpui.component.site-links.one-site", |_, _| draw(1)),
];

fn draw(count: usize) -> AnyElement {
    let links = SITES[..count]
        .iter()
        .map(|&(name, mark)| GpuiSiteLink {
            mark,
            name: name.into(),
            id: name.into(),
            open: Rc::new(|_, _| ()),
        })
        .collect();
    preview(div().w(px(220.)).child(
        GpuiSiteLinks(links).element(BaeShotLook::COMPONENT.theme(), TextDirection::LeftToRight),
    ))
}
