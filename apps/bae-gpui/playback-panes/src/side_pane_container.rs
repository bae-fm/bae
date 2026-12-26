//! The side pane over the stores: the Mac's `MacSidePaneContainer`.

use std::rc::Rc;

use bae_gpui_bae_kit::{diagnostics::AppBug, line_clock::LineNow, text_direction::TextDirection};
use bae_gpui_bae_kit_services::{
    DeviceTimeZone, HistoryList, HistoryStore, ImageCore, ImageStore, LibraryCalls,
    LibraryProjectionStore, LibrarySessionHandle, PlaybackStore,
};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, WindowAction};
use bae_gpui_library_kit::{ListedTrackActions, QueueActions};
use bae_gpui_playlists::{GpuiPlaylistsList, GpuiPlaylistsPaneLeadContainer, PlaylistParts};
use bae_gpui_services::{
    now_playing_navigation_action::NowPlayingNavigationAction,
    outputs::OutputCalls,
    track_save::TrackSave,
    ui_store::{SidePaneTab, UiStore},
};
use gpui::{AppContext, Context, Entity, FocusHandle, IntoElement, Render, Window};

use crate::{
    history_page::{LogFailure, ReportFailure},
    side_pane::GpuiSidePane,
    side_pane_header::{GpuiSidePaneHeader, SelectSidePaneTab},
    GpuiHistoryPage, GpuiPlaybackQueue,
};

/// What the pane's tabs read and write through: the open library's stores and actions, and the
/// window's clock and places for failures.
pub struct SidePaneParts<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore> {
    actions: ListedTrackActions<H, C, E>,
    images: ImageStore<I>,
    playback: Entity<PlaybackStore>,
    queue: Rc<QueueActions<H>>,
    projections: Entity<LibraryProjectionStore>,
    playlists: PlaylistParts<H, C, E, I>,
    history: Entity<HistoryStore>,
    history_list: Entity<HistoryList>,
    zone: Entity<DeviceTimeZone>,
    now: LineNow,
    /// Takes a bug in what playback reports.
    report_bug: Rc<dyn Fn(AppBug)>,
    /// Takes the failure of a read that the pane shows itself.
    log: LogFailure,
    /// Takes a later failure, to show the person.
    report: ReportFailure,
}

impl<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore>
    SidePaneParts<H, C, E, I>
{
    pub fn new(
        actions: ListedTrackActions<H, C, E>,
        images: ImageStore<I>,
        playback: Entity<PlaybackStore>,
        queue: Rc<QueueActions<H>>,
        projections: Entity<LibraryProjectionStore>,
        playlists: PlaylistParts<H, C, E, I>,
        history: Entity<HistoryStore>,
        history_list: Entity<HistoryList>,
        zone: Entity<DeviceTimeZone>,
        now: LineNow,
        report_bug: Rc<dyn Fn(AppBug)>,
        log: LogFailure,
        report: ReportFailure,
    ) -> Self {
        Self {
            actions,
            images,
            playback,
            queue,
            projections,
            playlists,
            history,
            history_list,
            zone,
            now,
            report_bug,
            log,
            report,
        }
    }
}

/// The views of the tab the pane shows. Leaving the tab releases them, which ends their reads and
/// clears the picks.
enum Shown<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore> {
    Queue(Entity<GpuiPlaybackQueue<H, C, E, I>>),
    Playlists {
        lead: Entity<GpuiPlaylistsPaneLeadContainer>,
        list: Entity<GpuiPlaylistsList<H, C, E, I>>,
    },
    History(Entity<GpuiHistoryPage<H, C, E, I>>),
}

/// The tabs, *Close* and the shown tab's content. The window makes one while the pane shows, and
/// each tab comes back as the person left it, since the store has its open playlist and its person.
pub struct GpuiSidePaneContainer<
    H: LibrarySessionHandle,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
> {
    parts: SidePaneParts<H, C, E, I>,
    tab: SidePaneTab,
    shown: Shown<H, C, E, I>,
    on_close: WindowAction,
    close_focus: FocusHandle,
}

impl<H, C, E, I> GpuiSidePaneContainer<H, C, E, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    pub fn new(
        parts: SidePaneParts<H, C, E, I>,
        on_close: WindowAction,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_in(parts.actions.ui(), window, |pane, ui, window, cx| {
            let tab = ui.read(cx).side_pane().1;
            if pane.tab != tab {
                pane.tab = tab;
                pane.shown = Self::show(&pane.parts, tab, window, cx);
                cx.notify();
            }
        })
        .detach();
        cx.observe(parts.actions.strings(), |_, _, cx| cx.notify()).detach();
        cx.observe(parts.actions.theme(), |_, _, cx| cx.notify()).detach();
        let tab = parts.actions.ui().read(cx).side_pane().1;
        let shown = Self::show(&parts, tab, window, cx);
        Self { parts, tab, shown, on_close, close_focus: cx.focus_handle() }
    }

    /// Make the views of `tab`.
    fn show(
        parts: &SidePaneParts<H, C, E, I>,
        tab: SidePaneTab,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Shown<H, C, E, I> {
        match tab {
            SidePaneTab::Queue => {
                let navigation = NowPlayingNavigationAction::new(
                    parts.playback.clone(),
                    parts.actions.ui().clone(),
                    parts.actions.strings().clone(),
                    parts.report_bug.clone(),
                );
                let go: WindowAction = Rc::new(move |window, cx| navigation.perform(window, cx));
                Shown::Queue(cx.new(|cx| {
                    GpuiPlaybackQueue::new(
                        &parts.playback,
                        parts.actions.clone(),
                        parts.queue.clone(),
                        parts.images.clone(),
                        parts.now.clone(),
                        parts.report_bug.clone(),
                        go,
                        cx,
                    )
                }))
            }
            SidePaneTab::Playlists => {
                let ui: Entity<UiStore> = parts.actions.ui().clone();
                let lead = cx.new(|cx| {
                    GpuiPlaylistsPaneLeadContainer::new(
                        ui,
                        parts.projections.clone(),
                        parts.actions.strings().clone(),
                        parts.actions.theme().clone(),
                        cx,
                    )
                });
                let list = cx.new(|cx| GpuiPlaylistsList::new(parts.playlists.clone(), window, cx));
                Shown::Playlists { lead, list }
            }
            SidePaneTab::History => {
                let (log, report) = (parts.log.clone(), parts.report.clone());
                Shown::History(cx.new(|cx| {
                    GpuiHistoryPage::new(
                        parts.history.clone(),
                        parts.history_list.clone(),
                        parts.actions.clone(),
                        parts.images.clone(),
                        parts.zone.clone(),
                        parts.now.clone(),
                        log,
                        report,
                        window,
                        cx,
                    )
                }))
            }
        }
    }
}

impl<H, C, E, I> Render for GpuiSidePaneContainer<H, C, E, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.parts.actions.theme().read(cx).theme();
        // Each tab's view is a plain child: inside a cached view, a change of one row renders
        // each row on screen.
        let (lead, content) = match &self.shown {
            Shown::Queue(queue) => (None, queue.clone().into_any_element()),
            Shown::Playlists { lead, list } => {
                (Some(lead.clone().into_any_element()), list.clone().into_any_element())
            }
            Shown::History(page) => (None, page.clone().into_any_element()),
        };
        let ui = self.parts.actions.ui().clone();
        let select: SelectSidePaneTab = Rc::new(move |tab, _, cx| {
            ui.update(cx, |ui, cx| ui.select_side_pane_tab(tab, cx));
        });
        let header = GpuiSidePaneHeader {
            tab: self.tab,
            lead,
            select,
            close: self.on_close.clone(),
            close_focus: &self.close_focus,
            theme,
        };
        let strings = self.parts.actions.strings().clone();
        let (header, direction) = strings.update(cx, |strings, cx| {
            (header.element(strings, window, cx), TextDirection::translated(strings))
        });
        GpuiSidePane { header, content, direction, theme }.element(window)
    }
}
