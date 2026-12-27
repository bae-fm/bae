//! Find online for a saved release, which stands in the editor's card. The draft has no search
//! state to keep: the pane's state and its reads last as long as the search does.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{bridge_reidentify_key, BridgeConfig};
use bae_gpui_bae_kit_services::{CandidateIdentifyReads, ImageCore, ImportAnswer};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, WindowAction};
use bae_gpui_components::OpenWebPage;
use bae_gpui_services::{
    candidate_pane_state::{CandidatePaneState, FindOnlineSection, PaneMove},
    importer::Importer,
    ui_store::{run_command, show_error},
};
use gpui::{
    AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription, Window,
    WindowId,
};

use crate::{
    pressing_actions::Pick, CandidateRuntimeReader, FindOnlineHost, FindOnlineWindow,
    GpuiFindOnlineContainer, IdentifySubject, ReleaseEditServices, SearchCall, ShownFindOnline,
};

/// What a saved release's catalog search reads and calls, beside what its editor does.
pub struct CatalogSearchParts<I: Importer, H: ImageCore> {
    importer: Arc<I>,
    reads: Rc<dyn CandidateIdentifyReads>,
    config: Entity<BridgeConfig>,
    window: FindOnlineWindow<H>,
    open_settings: WindowAction,
    open_link: OpenWebPage,
}

impl<I: Importer, H: ImageCore> CatalogSearchParts<I, H> {
    pub fn new(
        importer: Arc<I>,
        reads: Rc<dyn CandidateIdentifyReads>,
        config: Entity<BridgeConfig>,
        window: FindOnlineWindow<H>,
        open_settings: WindowAction,
        open_link: OpenWebPage,
    ) -> Self {
        Self { importer, reads, config, window, open_settings, open_link }
    }

    /// Starts identifying `release` from its files.
    pub(crate) fn identify(&self, release: String) -> ImportAnswer<()> {
        Box::pin(self.importer.clone().auto_identify_release(release))
    }

    /// Looks the catalogs up for the pictures of `release`.
    pub(crate) fn refresh_covers(&self, release: String) -> ImportAnswer<()> {
        Box::pin(self.importer.clone().refresh_release_covers(release))
    }
}

impl<I: Importer, H: ImageCore> Clone for CatalogSearchParts<I, H> {
    fn clone(&self) -> Self {
        Self {
            importer: self.importer.clone(),
            reads: self.reads.clone(),
            config: self.config.clone(),
            window: self.window.clone(),
            open_settings: self.open_settings.clone(),
            open_link: self.open_link.clone(),
        }
    }
}

/// The search of one release, which ends the release's identification when it is released.
pub(crate) struct ReleaseEditorCatalogSearch<I: Importer, H: ImageCore> {
    parts: CatalogSearchParts<I, H>,
    services: ReleaseEditServices,
    release: String,
    key: Vec<u8>,
    reader: CandidateRuntimeReader<Entity<CandidatePaneState>>,
    state: Entity<CandidatePaneState>,
    pane: Entity<GpuiFindOnlineContainer<H>>,
    /// Whether the pane's controls act on the release, which the editor's host sets.
    enabled: bool,
    /// The window whose alert states a call core refused.
    window: WindowId,
    _reads: Subscription,
}

/// What the editor that opens the search gives it.
pub(crate) struct CatalogSearchHost {
    /// Whether the editor takes changes now, which the search's controls start with.
    pub enabled: bool,
    /// Leaves the search for the card.
    pub back: WindowAction,
    /// Applies the pressing the link names to the form.
    pub pick: Pick,
}

impl<I: Importer, H: ImageCore> ReleaseEditorCatalogSearch<I, H> {
    pub(crate) fn new(
        parts: CatalogSearchParts<I, H>,
        services: ReleaseEditServices,
        release: String,
        section: FindOnlineSection,
        host: CatalogSearchHost,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let key = bridge_reidentify_key(release.clone());
        let state = cx.new(|cx| {
            let mut state = CandidatePaneState::default();
            state.move_pane(PaneMove::Open(section), cx);
            state
        });
        let cancel_failed = services.cancel_failed();
        let mut reader = CandidateRuntimeReader::new(
            parts.reads.clone(),
            services.unanswered().clone(),
            move |error| cancel_failed(error),
            cx,
        );
        let reads = reader.observe_in(window, cx, |search, window, cx| search.refresh(window, cx));
        reader.show(Some((key.clone(), state.clone())), cx);
        let pane_state = state.clone();
        let pane = {
            let search = cx.entity().downgrade();
            let call = move |call: SearchCall, _: &mut Window, cx: &mut gpui::App| {
                // A released search's controls are gone with it.
                search.update_unless_released(cx, |search, cx| search.send(call, cx));
            };
            let find_online = FindOnlineHost {
                back: Some(host.back),
                candidate: None,
                open_settings: parts.open_settings.clone(),
                call: Rc::new(call),
                pick: host.pick,
                open_link: parts.open_link.clone(),
            };
            let (parts_window, config) = (parts.window.clone(), parts.config.clone());
            cx.new(|cx| {
                GpuiFindOnlineContainer::new(
                    state,
                    find_online,
                    parts_window,
                    config,
                    Self::shown(None, host.enabled),
                    window,
                    cx,
                )
            })
        };
        cx.on_release(|search, cx| search.end(cx)).detach();
        let window_id = window.window_handle().window_id();
        let mut search = Self {
            parts,
            services,
            release,
            key,
            reader,
            state: pane_state,
            pane,
            enabled: host.enabled,
            window: window_id,
            _reads: reads,
        };
        search.refresh(window, cx);
        search
    }

    /// Shows the pane's `section`, keeping what the search has read.
    pub(crate) fn open_section(&mut self, section: FindOnlineSection, cx: &mut Context<Self>) {
        self.state.update(cx, |state, cx| state.move_pane(PaneMove::Open(section), cx));
    }

    /// Turns the pane's controls on or off.
    pub(crate) fn set_enabled(
        &mut self,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.enabled != enabled {
            self.enabled = enabled;
            self.refresh(window, cx);
        }
    }

    /// What the pane draws: there is no draft, no shared album and no queue to leave.
    fn shown(read: Option<crate::CandidateIdentifyRead>, enabled: bool) -> ShownFindOnline {
        ShownFindOnline { read, enabled, ..ShownFindOnline::default() }
    }

    fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let read = self.reader.drawn(cx).and_then(|drawn| drawn.shown).map(|shown| shown.read);
        let shown = Self::shown(read, self.enabled);
        self.pane.update(cx, |pane, cx| pane.show(shown, window, cx));
    }

    fn send(&mut self, call: SearchCall, cx: &mut Context<Self>) {
        let (ui, strings) = (self.services.ui().clone(), self.services.strings().clone());
        let window = self.window;
        self.reader.send(
            &self.key,
            IdentifySubject::SavedRelease(self.release.clone()),
            call,
            self.parts.importer.clone(),
            move |error, cx| show_error(&ui, &strings, window, &error, None, cx),
            cx,
        );
    }

    /// Ends the release's identification in core, so a search opened again starts fresh.
    fn end(&mut self, cx: &mut gpui::App) {
        let command = self.parts.importer.clone().end_release_identification(self.release.clone());
        let services = &self.services;
        let (unanswered, ui) = (services.unanswered(), services.ui());
        run_command(unanswered, ui, services.strings(), self.window, command, cx, |(), _| {})
            .detach();
    }
}

impl<I: Importer, H: ImageCore> Render for ReleaseEditorCatalogSearch<I, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        gpui::div().w_full().child(self.pane.clone())
    }
}
