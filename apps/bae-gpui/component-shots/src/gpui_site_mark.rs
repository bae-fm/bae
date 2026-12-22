use crate::scenes::{component, preview, ComponentDraw};
use bae_gpui_bae_kit::SiteMarkKind;
use bae_gpui_components::SiteMark;
use bae_gpui_shots_harness::{BaeShotLook, Scene};

pub(super) const SCENES: [Scene<ComponentDraw>; 17] = [
    component("gpui.component.site-mark.wikipedia", |_, _| {
        preview(SiteMark::element(SiteMarkKind::Wikipedia, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.wikidata", |_, _| {
        preview(SiteMark::element(SiteMarkKind::Wikidata, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.discogs", |_, _| {
        preview(SiteMark::element(SiteMarkKind::Discogs, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.allmusic", |_, _| {
        preview(SiteMark::element(SiteMarkKind::AllMusic, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.apple-music", |_, _| {
        preview(SiteMark::element(SiteMarkKind::AppleMusic, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.bandcamp", |_, _| {
        preview(SiteMark::element(SiteMarkKind::Bandcamp, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.deezer", |_, _| {
        preview(SiteMark::element(SiteMarkKind::Deezer, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.facebook", |_, _| {
        preview(SiteMark::element(SiteMarkKind::Facebook, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.genius", |_, _| {
        preview(SiteMark::element(SiteMarkKind::Genius, BaeShotLook::COMPONENT.theme()))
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
    component("gpui.component.site-mark.soundcloud", |_, _| {
        preview(SiteMark::element(SiteMarkKind::SoundCloud, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.spotify", |_, _| {
        preview(SiteMark::element(SiteMarkKind::Spotify, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.youtube", |_, _| {
        preview(SiteMark::element(SiteMarkKind::YouTube, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.website", |_, _| {
        preview(SiteMark::element(SiteMarkKind::Website, BaeShotLook::COMPONENT.theme()))
    }),
    component("gpui.component.site-mark.other-site", |_, _| {
        preview(SiteMark::element(SiteMarkKind::Website, BaeShotLook::COMPONENT.theme()))
    }),
];
