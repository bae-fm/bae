//! The reads of the pane's two settings: which catalogs can be asked, and whether the person
//! put the Discogs bar away.

use bae_gpui_bae_kit::BridgeConfig;
use bae_gpui_bae_kit_services::ImageCore;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_services::{candidate_pane_state::CandidatePaneState, ui_store::UiStore};
use gpui::{
    div, px, AppContext, Context, Entity, IntoElement, ParentElement, Pixels, Render, Styled,
    Window,
};

use super::{FindOnlineHost, FindOnlineWindow, GpuiFindOnline, ShownFindOnline};
use crate::FindOnlineDiscogsBar;

/// The pane fills the height it is given, and a folder's pane and a saved release's editor
/// scroll around it, so the container states the height: the search's form and several pressings.
pub const FIND_ONLINE_HEIGHT: Pixels = px(560.);

/// The pane with its Discogs bar and its empty section following the config and the dismissal,
/// which change while the pane is open.
pub struct GpuiFindOnlineContainer<H: ImageCore> {
    config: Entity<BridgeConfig>,
    ui: Entity<UiStore>,
    pane: Entity<GpuiFindOnline<H>>,
    shown: ShownFindOnline,
}

impl<H: ImageCore> GpuiFindOnlineContainer<H> {
    pub fn new(
        pane_state: Entity<CandidatePaneState>,
        host: FindOnlineHost,
        parts: FindOnlineWindow<H>,
        config: Entity<BridgeConfig>,
        shown: ShownFindOnline,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let ui = parts.ui.clone();
        let shown = with_settings(shown, &config, &ui, cx);
        let pane =
            cx.new(|cx| GpuiFindOnline::new(pane_state, host, parts, shown.clone(), window, cx));
        cx.observe_in(&config, window, |container, _, window, cx| {
            container.follow_settings(window, cx)
        })
        .detach();
        cx.observe_in(&ui, window, |container, _, window, cx| {
            container.follow_settings(window, cx)
        })
        .detach();
        Self { config, ui, pane, shown }
    }

    /// Draw what the surface now knows of the candidate.
    pub fn show(&mut self, shown: ShownFindOnline, window: &mut Window, cx: &mut Context<Self>) {
        self.shown = with_settings(shown, &self.config, &self.ui, cx);
        self.forward(window, cx);
    }

    fn follow_settings(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shown = with_settings(self.shown.clone(), &self.config, &self.ui, cx);
        if (shown.has_source, shown.shows_discogs_bar)
            == (self.shown.has_source, self.shown.shows_discogs_bar)
        {
            return;
        }
        self.shown = shown;
        self.forward(window, cx);
    }

    fn forward(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self.shown.clone();
        self.pane.update(cx, |pane, cx| pane.show(shown, window, cx));
    }
}

impl<H: ImageCore> Render for GpuiFindOnlineContainer<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div().w_full().h(FIND_ONLINE_HEIGHT).child(self.pane.clone())
    }
}

fn with_settings<T>(
    shown: ShownFindOnline,
    config: &Entity<BridgeConfig>,
    ui: &Entity<UiStore>,
    cx: &Context<T>,
) -> ShownFindOnline {
    let config = config.read(cx);
    ShownFindOnline {
        has_source: config.has_source_to_search,
        shows_discogs_bar: FindOnlineDiscogsBar::shows(config, ui.read(cx)),
        ..shown
    }
}
