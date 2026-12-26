use crate::scenes::{component, preview, ComponentDraw};
use bae_gpui_bae_kit::SiteMarkKind;
use bae_gpui_components::SiteMark;
use bae_gpui_shots_harness::{BaeShotLook, Scene};

pub(super) const SCENES: [Scene<ComponentDraw>; 7] = [
    component("gpui.component.site-mark.bandcamp", |_, _| {
        preview(SiteMark::element(SiteMarkKind::Bandcamp, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.deezer", |_, _| {
        preview(SiteMark::element(SiteMarkKind::Deezer, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.instagram", |_, _| {
        preview(SiteMark::element(SiteMarkKind::Instagram, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.musik-sammler", |_, _| {
        preview(SiteMark::element(SiteMarkKind::MusikSammler, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.rate-your-music", |_, _| {
        preview(SiteMark::element(SiteMarkKind::RateYourMusic, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.website", |_, _| {
        preview(SiteMark::element(SiteMarkKind::Website, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.other-site", |_, _| {
        preview(SiteMark::element(SiteMarkKind::Website, BaeShotLook::COMPONENT.theme()))
    }),
];
