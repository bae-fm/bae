//! Find online: the automatic section and the typed search, one open at a time.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure,
    strings::Strings,
    theme::{GpuiTheme, GpuiThemeColor, GpuiWindowTheme, ThemeSpace},
    BridgeCatalogApplyStep, BridgeError, BridgeNeedsYouReason, BridgePaneFailure,
    BridgeSearchQuery,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, GpuiDivider, Presentations, WindowAction,
};
use bae_gpui_components::{GpuiProgressContainer, OpenWebPage};
use bae_gpui_services::{
    candidate_pane_state::{CandidatePaneState, FindOnlineSection, PaneMove},
    settings_navigation::{SettingsNavigation, SettingsPage},
    signals::Signals,
    ui_store::UiStore,
};
use gpui::{
    div, AnyElement, AnyView, App, AppContext, Context, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Render, StyleRefinement, Styled, Window,
};

mod gpui_find_online_container;

pub use gpui_find_online_container::{GpuiFindOnlineContainer, FIND_ONLINE_HEIGHT};

use crate::{
    find_online_automatic_section::{AutomaticActions, FindOnlineAutomaticSection},
    find_online_failure_notice::FindOnlineFailureNotice,
    find_online_search_results::{FindOnlineSearchResults, ShownPick, ShownSearch},
    pressing_actions::Pick,
    CandidateIdentifyRead, FindOnlineBack, FindOnlineDiscogsBar, FindOnlineHeader,
    FindOnlineSectionGlyph, FindOnlineSectionHeader, GpuiPickStep, IdentifierBandActions,
    IdentifierBandWindow, ImportSearchFormView, PressingActions, SearchCall,
};

/// Makes a call of the search or of the lookup choices.
pub(crate) type SendSearchCall = Rc<dyn Fn(SearchCall, &mut Window, &mut App)>;

/// What the pane asks about an import folder, which has a place in the identification queue
/// and a draft.
#[derive(Clone)]
pub struct CandidateActions {
    /// Take the folder off the identification queue and leave the pane.
    pub cancel_identification: WindowAction,
    /// Keep the folder's own draft over what the lookup offered.
    pub keep_own_draft: WindowAction,
    /// Link the folder to the album the offered pressings are of, its pressing unknown.
    pub link_shared_album: WindowAction,
    /// Fetch again the cover of the pick, whose fetch failed.
    pub retry_cover: WindowAction,
}

/// What the pane's controls ask of the surface that opened it.
#[derive(Clone)]
pub struct FindOnlineHost {
    /// Leave the pane, back to the draft; none where the surface has its own way out.
    pub back: Option<WindowAction>,
    /// What the pane asks about an import folder; none for a saved release.
    pub candidate: Option<CandidateActions>,
    pub open_settings: WindowAction,
    /// Make a call of the search or of the lookup choices.
    pub call: SendSearchCall,
    /// Apply the pressing the link names.
    pub pick: Pick,
    /// Open an album's page on its catalog.
    pub open_link: OpenWebPage,
}

/// What of its window the pane draws with.
pub struct FindOnlineWindow<H: ImageCore> {
    images: ImageStore<H>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    stack: Entity<Presentations>,
    navigation: Entity<SettingsNavigation>,
    ui: Entity<UiStore>,
}

impl<H: ImageCore> FindOnlineWindow<H> {
    pub fn new(
        images: ImageStore<H>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        stack: Entity<Presentations>,
        navigation: Entity<SettingsNavigation>,
        ui: Entity<UiStore>,
    ) -> Self {
        Self { images, strings, theme, stack, navigation, ui }
    }

    /// The line under a picked row that names the step `step` reads from `source`.
    pub(crate) fn pick_step<S: 'static>(
        &self,
        source: &Entity<S>,
        step: impl Fn(&S) -> Option<BridgeCatalogApplyStep> + 'static,
        cx: &mut App,
    ) -> AnyView {
        let (theme, strings) = (self.theme.clone(), self.strings.clone());
        cx.new(|cx| GpuiPickStep::new(source, step, theme, strings, cx)).into()
    }
}

impl<H: ImageCore> Clone for FindOnlineWindow<H> {
    fn clone(&self) -> Self {
        Self {
            images: self.images.clone(),
            strings: self.strings.clone(),
            theme: self.theme.clone(),
            stack: self.stack.clone(),
            navigation: self.navigation.clone(),
            ui: self.ui.clone(),
        }
    }
}

/// What the pane draws of its candidate, from the reads and what the surface knows of it.
#[derive(Debug, Clone, Default)]
pub struct ShownFindOnline {
    /// None until the candidate's reads have answered.
    pub read: Option<CandidateIdentifyRead>,
    /// The failure the pane states for its last command.
    pub pane_failure: Option<BridgePaneFailure>,
    pub needs_you: Option<BridgeNeedsYouReason>,
    pub pick: ShownPick,
    pub importing: bool,
    /// Off for the pane of a candidate the person has left, whose controls send nothing.
    pub enabled: bool,
    /// Whether any catalog can be asked.
    pub has_source: bool,
    /// Whether the Discogs bar shows.
    pub shows_discogs_bar: bool,
}

#[derive(Clone)]
struct Focus {
    back: FocusHandle,
    open_discogs: FocusHandle,
    dismiss_discogs: FocusHandle,
    failure_details: FocusHandle,
    search_details: FocusHandle,
    automatic: FocusHandle,
    search: FocusHandle,
}

/// The pane. It reads nothing: its surface shows it each answer.
pub struct GpuiFindOnline<H: ImageCore> {
    pane: Entity<CandidatePaneState>,
    host: FindOnlineHost,
    window: FindOnlineWindow<H>,
    shown: ShownFindOnline,
    form: Entity<ImportSearchFormView>,
    automatic: Entity<FindOnlineAutomaticSection<H>>,
    results: Option<Entity<FindOnlineSearchResults<H>>>,
    /// The line that says MusicBrainz is busy, which shows while it keeps a lookup waiting.
    busy: Entity<GpuiProgressContainer>,
    focus: Focus,
}

impl<H: ImageCore> GpuiFindOnline<H> {
    pub fn new(
        pane: Entity<CandidatePaneState>,
        host: FindOnlineHost,
        parts: FindOnlineWindow<H>,
        shown: ShownFindOnline,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&pane, |_, _, cx| cx.notify()).detach();
        cx.observe(&parts.strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&parts.theme, |_, _, cx| cx.notify()).detach();
        let call = host.call.clone();
        let form = cx.new(|cx| {
            ImportSearchFormView::new(
                pane.clone(),
                parts.strings.clone(),
                parts.theme.clone(),
                move |query: BridgeSearchQuery, window, cx| {
                    call(SearchCall::Search(query), window, cx)
                },
                window,
                cx,
            )
        });
        let automatic = {
            let actions = automatic_actions(&host, &parts, &pane, form.clone());
            let band_window = IdentifierBandWindow {
                theme: parts.theme.clone(),
                strings: parts.strings.clone(),
                stack: parts.stack.clone(),
            };
            let images = parts.images.clone();
            let section = shown.clone();
            let pane = pane.clone();
            cx.new(|cx| {
                FindOnlineAutomaticSection::new(
                    section,
                    actions,
                    band_window,
                    images,
                    pane,
                    window,
                    cx,
                )
            })
        };
        let focus = Focus {
            back: cx.focus_handle(),
            open_discogs: cx.focus_handle(),
            dismiss_discogs: cx.focus_handle(),
            failure_details: cx.focus_handle(),
            search_details: cx.focus_handle(),
            automatic: cx.focus_handle(),
            search: cx.focus_handle(),
        };
        let busy =
            GpuiProgressContainer::musicbrainz_busy(parts.strings.clone(), parts.theme.clone(), cx);
        let mut view = Self {
            pane,
            host,
            window: parts,
            shown: ShownFindOnline::default(),
            form,
            automatic,
            results: None,
            busy,
            focus,
        };
        view.show(shown, window, cx);
        view
    }

    /// Draw what the surface now knows of the candidate.
    pub fn show(&mut self, shown: ShownFindOnline, window: &mut Window, cx: &mut Context<Self>) {
        self.shown = shown;
        let section = self.shown.clone();
        self.automatic.update(cx, |automatic, cx| automatic.show(section, window, cx));
        let head = self.shown.read.as_ref().and_then(|read| read.search.head.as_ref().ok());
        let signals = head.and_then(|head| head.signals.clone()).map(Signals::from);
        let artwork_image = head.and_then(|head| head.artwork_image);
        self.form.update(cx, |form, cx| {
            form.set_signals(signals, cx);
            form.set_artwork_image(artwork_image, cx);
        });
        self.follow_search(cx);
        cx.notify();
    }

    fn follow_search(&mut self, cx: &mut Context<Self>) {
        let Some(search) = shown_search(&self.shown) else {
            self.results = None;
            return;
        };
        let pick = self.shown.pick.clone();
        let importing = self.shown.importing || !self.shown.enabled;
        let results = match &self.results {
            Some(results) => {
                results.update(cx, |results, cx| results.show(search, cx));
                results.clone()
            }
            None => {
                let actions = pressing_actions(&self.host, &self.window, None);
                let images = self.window.images.clone();
                let strings = self.window.strings.clone();
                let theme = self.window.theme.clone();
                let call = self.host.call.clone();
                let retry: WindowAction =
                    Rc::new(move |window, cx| call(SearchCall::RetryCatalogs, window, cx));
                let results = cx.new(|cx| {
                    FindOnlineSearchResults::new(search, images, strings, theme, actions, retry, cx)
                });
                self.results = Some(results.clone());
                results
            }
        };
        results.update(cx, |results, cx| results.show_pick(pick, importing, cx));
    }

    /// The failed read of the typed search, if one of its three reads failed.
    fn search_error(&self) -> Option<&BridgeError> {
        let search = &self.shown.read.as_ref()?.search;
        search
            .head
            .as_ref()
            .err()
            .or_else(|| search.sources.as_ref().err())
            .or_else(|| search.cards.as_ref().err())
    }

    fn section_header(
        &self,
        section: FindOnlineSection,
        glyph: FindOnlineSectionGlyph,
        open: FindOnlineSection,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let pane = self.pane.clone();
        let focus = match section {
            FindOnlineSection::Automatic => &self.focus.automatic,
            FindOnlineSection::Search => &self.focus.search,
        };
        FindOnlineSectionHeader { section, open: open == section, glyph, focus }.element(
            theme,
            strings,
            Rc::new(move |section, _, cx| {
                pane.update(cx, |pane, cx| pane.move_pane(PaneMove::Open(section), cx));
            }),
            cx,
        )
    }
}

impl<H: ImageCore> Render for GpuiFindOnline<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.window.theme.read(cx).theme();
        let strings = self.window.strings.read(cx);
        let open = self.pane.read(cx).section();
        let divider = || GpuiDivider::horizontal().element(theme, window);
        let back =
            self.host.back.clone().map(|press| FindOnlineBack { focus: &self.focus.back, press });
        let header = FindOnlineHeader::element(back, theme, strings, cx);
        let bar = self.shown.shows_discogs_bar.then(|| {
            FindOnlineDiscogsBar {
                open_focus: &self.focus.open_discogs,
                dismiss_focus: &self.focus.dismiss_discogs,
            }
            .element(
                self.window.navigation.clone(),
                self.window.ui.clone(),
                theme,
                strings,
                self.host.open_settings.clone(),
                cx,
            )
        });
        let failure = self
            .shown
            .pane_failure
            .as_ref()
            .and_then(|failure| failure.display_error(strings))
            .map(|error| {
                FindOnlineFailureNotice {
                    id: "find-online-failure",
                    error: &error,
                    details_focus: &self.focus.failure_details,
                    stack: &self.window.stack,
                }
                .element(strings, &self.window.strings, theme, cx)
            });
        // Once, above both sections, while the candidate's identification, typed search or *Not
        // sure* waits on MusicBrainz.
        let busy = self.shown.musicbrainz_busy().then(|| self.busy.clone());
        // The Discogs notice, the failed command and a wait on MusicBrainz are one block above
        // both sections.
        let notices = (bar.is_some() || failure.is_some() || busy.is_some()).then(|| {
            div()
                .flex_none()
                .flex()
                .flex_col()
                .gap(ThemeSpace::GROUP)
                .p(ThemeSpace::GROUP)
                .children(bar)
                .children(failure)
                .children(busy)
        });
        let glyph = FindOnlineSectionGlyph::of(self.shown.state(), self.shown.has_groups());
        let mut pane = div()
            .debug_selector(|| "find-online".into())
            .size_full()
            .min_h_0()
            .flex()
            .flex_col()
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(header)
            .child(divider())
            .children(notices)
            .child(self.section_header(
                FindOnlineSection::Automatic,
                glyph,
                open,
                theme,
                strings,
                cx,
            ));
        if open == FindOnlineSection::Automatic {
            pane = pane.child(div().flex_1().min_h_0().child(self.automatic.clone()));
        }
        pane = pane.child(divider()).child(self.section_header(
            FindOnlineSection::Search,
            // The typed search's state shows in its section, not in its header.
            FindOnlineSectionGlyph::None,
            open,
            theme,
            strings,
            cx,
        ));
        if open == FindOnlineSection::Search {
            let error = self.search_error().and_then(|error| error.display_error(strings));
            let mut content = div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(div().flex_none().child(self.form.clone()));
            if let Some(error) = error {
                let notice = FindOnlineFailureNotice {
                    id: "find-online-search-error",
                    error: &error,
                    details_focus: &self.focus.search_details,
                    stack: &self.window.stack,
                };
                content = content.child(
                    div().px(ThemeSpace::GROUP).pt(ThemeSpace::GROUP).child(notice.element(
                        strings,
                        &self.window.strings,
                        theme,
                        cx,
                    )),
                );
            }
            content = match &self.results {
                Some(results) => {
                    let fill = StyleRefinement::default().size_full();
                    let results = AnyView::from(results.clone()).cached(fill);
                    content.child(div().flex_1().min_h_0().child(results))
                }
                None => content.pb(ThemeSpace::GROUP),
            };
            pane = pane.child(content);
        }
        pane
    }
}

/// The typed search the candidate holds, once its three reads have answered without failing.
fn shown_search(shown: &ShownFindOnline) -> Option<ShownSearch> {
    let search = &shown.read.as_ref()?.search;
    let head = search.head.as_ref().ok()?.typed.clone()?;
    Some(ShownSearch {
        head,
        sources: search.sources.as_ref().ok()?.sources.clone(),
        groups: search.cards.as_ref().ok()?.groups.clone(),
    })
}

fn pressing_actions<H: ImageCore>(
    host: &FindOnlineHost,
    parts: &FindOnlineWindow<H>,
    retry_unread: Option<WindowAction>,
) -> PressingActions {
    PressingActions {
        pick: host.pick.clone(),
        retry_unread,
        open_link: host.open_link.clone(),
        stack: parts.stack.clone(),
        strings: parts.strings.clone(),
    }
}

fn automatic_actions<H: ImageCore>(
    host: &FindOnlineHost,
    parts: &FindOnlineWindow<H>,
    pane: &Entity<CandidatePaneState>,
    form: Entity<ImportSearchFormView>,
) -> AutomaticActions {
    let call = host.call.clone();
    let retry_failed: WindowAction =
        Rc::new(move |window, cx| call(SearchCall::IdentifyAgain, window, cx));
    let call = host.call.clone();
    let pane = pane.clone();
    let navigation = parts.navigation.clone();
    let open_settings = host.open_settings.clone();
    AutomaticActions {
        band: IdentifierBandActions {
            edit: Rc::new(move |edit, window, cx| {
                call(SearchCall::EditLookupChoices(edit), window, cx)
            }),
            retry_failed: retry_failed.clone(),
        },
        search_manually: Rc::new(move |window, cx| {
            pane.update(cx, |pane, cx| {
                pane.move_pane(PaneMove::Open(FindOnlineSection::Search), cx)
            });
            form.update(cx, |form, cx| form.search_manually(window, cx));
        }),
        candidate: host.candidate.clone(),
        open_settings: Rc::new(move |window, cx| {
            navigation.update(cx, |navigation, cx| {
                navigation.select(SettingsPage::Import);
                cx.notify();
            });
            open_settings(window, cx);
        }),
        pressings: pressing_actions(host, parts, Some(retry_failed)),
    }
}
