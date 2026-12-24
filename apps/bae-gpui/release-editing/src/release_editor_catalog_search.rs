//! Find online for a saved release, which stands in the editor's card. The draft has no search
//! state to keep: the pane's state and its reads last as long as the search does.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{bridge_reidentify_key, BridgeConfig, BridgePressingLink};
use bae_gpui_bae_kit_services::{
    send_command, CandidateIdentifyReads, CommandAnswer, ImageCore, ImportAnswer,
};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, WindowAction};
use bae_gpui_services::{
    candidate_pane_state::{CandidatePaneState, FindOnlineSection, PaneMove},
    importer::Importer,
    ui_store::show_error,
};
use gpui::{
    px, AppContext, Context, Entity, IntoElement, ParentElement, Render, Styled, Subscription,
    Window, WindowId,
};

use crate::{
    pressing_actions::OpenLink, CandidateRuntimeReader, FindOnlineHost, FindOnlineWindow,
    GpuiFindOnlineContainer, IdentifySubject, ReleaseEditServices, SearchCall, ShownFindOnline,
};

/// The pane fills the height it is given and the editor over it scrolls, so the search states
/// the height: its form and several pressings.
const PANE_HEIGHT: f32 = 560.;

/// What a saved release's catalog search reads and calls, beside what its editor does.
pub struct CatalogSearchParts<I: Importer, H: ImageCore> {
    importer: Arc<I>,
    reads: Rc<dyn CandidateIdentifyReads>,
    config: Entity<BridgeConfig>,
    window: FindOnlineWindow<H>,
    open_settings: WindowAction,
    open_link: OpenLink,
}

impl<I: Importer, H: ImageCore> CatalogSearchParts<I, H> {
    pub fn new(
        importer: Arc<I>,
        reads: Rc<dyn CandidateIdentifyReads>,
        config: Entity<BridgeConfig>,
        window: FindOnlineWindow<H>,
        open_settings: WindowAction,
        open_link: OpenLink,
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
    pane: Entity<GpuiFindOnlineContainer<H>>,
    /// The window whose alert states a call core refused.
    window: WindowId,
    _reads: Subscription,
}

/// Applies the pressing the link names to the form.
type PickPressing = Rc<dyn Fn(BridgePressingLink, &mut Window, &mut gpui::App)>;

/// What the search's controls do to the editor that opened it.
pub(crate) struct CatalogSearchHost {
    /// Leaves the search for the card.
    pub back: WindowAction,
    pub pick: PickPressing,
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
        let pane = {
            let search = cx.entity().downgrade();
            let call = move |call: SearchCall, _: &mut Window, cx: &mut gpui::App| {
                // A released search's controls are gone with it.
                drop(search.update(cx, |search, cx| search.send(call, cx)));
            };
            let find_online = FindOnlineHost {
                back: Some(host.back),
                cancel_identification: None,
                keep_own_draft: None,
                link_shared_album: None,
                open_settings: parts.open_settings.clone(),
                call: Rc::new(call),
                pick: {
                    let pick = host.pick;
                    Rc::new(move |link, window, cx| pick(link, window, cx))
                },
                open_link: parts.open_link.clone(),
            };
            let (parts_window, config) = (parts.window.clone(), parts.config.clone());
            cx.new(|cx| {
                GpuiFindOnlineContainer::new(
                    state,
                    find_online,
                    parts_window,
                    config,
                    Self::shown(None),
                    window,
                    cx,
                )
            })
        };
        cx.on_release(|search, cx| search.end(cx)).detach();
        let window_id = window.window_handle().window_id();
        let mut search =
            Self { parts, services, release, key, reader, pane, window: window_id, _reads: reads };
        search.refresh(window, cx);
        search
    }

    /// What the pane draws: there is no draft, no shared album and no queue to leave.
    fn shown(read: Option<crate::CandidateIdentifyRead>) -> ShownFindOnline {
        ShownFindOnline { read, enabled: true, ..ShownFindOnline::default() }
    }

    fn refresh(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let read = self.reader.drawn(cx).and_then(|drawn| drawn.shown).map(|shown| shown.read);
        self.pane.update(cx, |pane, cx| pane.show(Self::shown(read), window, cx));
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
        let (ui, strings) = (self.services.ui().clone(), self.services.strings().clone());
        let window = self.window;
        send_command(self.services.unanswered(), command, cx, move |answer, cx| match answer {
            CommandAnswer::Returned(()) => {}
            CommandAnswer::Failed(error) => show_error(&ui, &strings, window, &error, None, cx),
        });
    }
}

impl<I: Importer, H: ImageCore> Render for ReleaseEditorCatalogSearch<I, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        gpui::div().w_full().h(px(PANE_HEIGHT)).child(self.pane.clone())
    }
}
