//! A work's page: the card the Library shows in place, with the work's detail, or why
//! the work could not be read.

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, StatusTone},
    text,
    text_direction::TextDirection,
};
use bae_gpui_bae_kit_services::{
    ImageCore, LibraryCalls, LibraryProjectionStore, LibrarySessionHandle, WorkPageReads,
    WorkReadFailed,
};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, GpuiNotice, NoticeAction, NoticeDetails, NoticeHeading,
    NoticeLook,
};
use bae_gpui_library_kit::{clear_picks_while_shown, ListedTrackActions};
use bae_gpui_page_heading::PageScroll;
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, px, AnyElement, AnyView, AppContext, Context, Entity, FocusHandle, IntoElement, Render,
    StyleRefinement, Styled, Window, WindowId,
};

use crate::{
    page_parts::follow_scroll, work_detail::GpuiWorkDetail, GpuiLibraryPage, LibraryPagePlace,
    LibraryPageServices,
};

type Detail<S, I, H, C, E> = Entity<GpuiWorkDetail<S, I, H, C, E>>;

/// The page of the work the person picked. The library keeps one read of a picked work, so
/// the Library keeps one of these pages and [`GpuiWorkPage::show`]s each work in it.
pub struct GpuiWorkPage<S, I, H, C, E>
where
    S: WorkPageReads,
    I: ImageCore,
    H: LibrarySessionHandle,
    C: OutputCalls,
    E: TrackSave,
{
    services: LibraryPageServices<S, I>,
    projections: Entity<LibraryProjectionStore>,
    actions: ListedTrackActions<H, C, E>,
    window: WindowId,
    scroll: PageScroll,
    work_id: String,
    /// The work's detail, once all of it has arrived.
    detail: Option<Detail<S, I, H, C, E>>,
    /// Why the work's read last failed.
    error: Option<DisplayError>,
    retry_focus: FocusHandle,
    details_focus: FocusHandle,
}

impl<S, I, H, C, E> GpuiWorkPage<S, I, H, C, E>
where
    S: WorkPageReads,
    I: ImageCore,
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
{
    pub fn new(
        work_id: String,
        services: LibraryPageServices<S, I>,
        projections: Entity<LibraryProjectionStore>,
        actions: ListedTrackActions<H, C, E>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        clear_picks_while_shown(services.pictures.ui(), cx);
        cx.observe(&projections, |page, _, cx| page.follow_work(cx)).detach();
        cx.subscribe(&projections, |page, _, failure: &WorkReadFailed, cx| {
            page.read_failed(&failure.0, cx)
        })
        .detach();
        cx.observe(services.pictures.strings(), |_, _, cx| cx.notify()).detach();
        cx.observe(services.pictures.theme(), |_, _, cx| cx.notify()).detach();
        cx.on_release(|page, cx| {
            // Dropping the ends leaves each cancellation running.
            page.projections.update(cx, |projections, cx| drop(projections.deactivate_work(cx)));
        })
        .detach();
        let scroll = PageScroll::appeared(&services.scrolls, px(0.), true, cx);
        let mut page = Self {
            window: window.window_handle().window_id(),
            services,
            projections,
            actions,
            scroll,
            work_id,
            detail: None,
            error: None,
            retry_focus: cx.focus_handle(),
            details_focus: cx.focus_handle(),
        };
        page.read_work(cx);
        page
    }

    /// Show the page of `work_id` in place of the work shown before.
    pub fn show(&mut self, work_id: String, cx: &mut Context<Self>) {
        if work_id == self.work_id {
            return;
        }
        self.work_id = work_id;
        self.detail = None;
        self.error = None;
        self.services.pictures.ui().update(cx, |ui, cx| ui.clear_track_picks(cx));
        self.scroll.moved(px(0.), cx);
        self.read_work(cx);
        cx.notify();
    }

    fn read_work(&mut self, cx: &mut Context<Self>) {
        let people = self.services.pictures.people().clone();
        let work_id = self.work_id.clone();
        self.projections
            .update(cx, |projections, cx| projections.show_work(people.as_ref(), work_id, cx));
        self.follow_work(cx);
    }

    fn retry(&mut self, cx: &mut Context<Self>) {
        let people = self.services.pictures.people().clone();
        self.projections.update(cx, |projections, cx| projections.retry_work(people.as_ref(), cx));
    }

    /// Show what the store holds of the work. The store says of other things too that it
    /// changed, so the page draws again only when what it shows does.
    fn follow_work(&mut self, cx: &mut Context<Self>) {
        let state = self.projections.read(cx).work(cx);
        let work = state.answer().flatten().cloned();
        let error = state.error().cloned();
        match (work, &self.detail) {
            (Some(work), Some(detail)) => detail.update(cx, |detail, cx| detail.show(work, cx)),
            (Some(work), None) => {
                let (services, actions) = (self.services.clone(), self.actions.clone());
                let detail = cx.new(|cx| GpuiWorkDetail::new(services, actions, work, cx));
                let list = detail.read(cx).list().clone();
                follow_scroll(&list, cx, Self::scrolled);
                self.detail = Some(detail);
                cx.notify();
            }
            (None, Some(_)) => {
                self.detail = None;
                cx.notify();
            }
            (None, None) => {}
        }
        if error != self.error {
            self.error = error;
            cx.notify();
        }
    }

    /// A read failed. A page with a work to show keeps it and says why in an alert.
    fn read_failed(&mut self, error: &DisplayError, cx: &mut Context<Self>) {
        if self.detail.is_some() {
            let (window, error) = (self.window, error.clone());
            let ui = self.services.pictures.ui();
            ui.update(cx, |ui, cx| ui.show_error(window, error, None, cx));
        }
    }

    fn scrolled(&mut self, cx: &mut Context<Self>) {
        if let Some(detail) = &self.detail {
            let offset = -detail.read(cx).list().scroll_px_offset_for_scrollbar().y;
            self.scroll.moved(offset, cx);
        }
    }

    /// Why the read failed, over the whole card, while there is no work to show.
    fn failure(&self, error: &DisplayError, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.services.pictures.theme().read(cx).theme();
        let strings = self.services.pictures.strings().read(cx);
        let title = text!(strings, Localizable, "Could not load this work").into_owned().into();
        let heading = NoticeHeading::Titled { title, advice: None, listed: Vec::new() };
        let look = NoticeLook::Centered(Default::default());
        let mut notice = GpuiNotice::new("work-failure", heading, StatusTone::Danger, look);
        let page = cx.weak_entity();
        notice.action =
            NoticeAction::retry(error, "work-retry", &self.retry_focus, strings, move |_, cx| {
                // A released page has no work to read again.
                page.update_unless_released(cx, |page, cx| page.retry(cx));
            });
        notice.details = NoticeDetails::alert(
            self.services.stack.downgrade(),
            self.services.pictures.strings().clone(),
            self.details_focus.clone(),
            error,
        );
        notice.element(theme, strings, cx)
    }
}

impl<S, I, H, C, E> Render for GpuiWorkPage<S, I, H, C, E>
where
    S: WorkPageReads,
    I: ImageCore,
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.services.pictures.theme().read(cx).theme();
        let direction = TextDirection::translated(self.services.pictures.strings().read(cx));
        let content = match (&self.detail, &self.error) {
            (Some(detail), _) => AnyView::from(detail.clone())
                .cached(StyleRefinement::default().size_full())
                .into_any_element(),
            (None, Some(error)) => self.failure(&error.clone(), cx),
            (None, None) => div().size_full().into_any_element(),
        };
        let page = GpuiLibraryPage { place: LibraryPagePlace::InPlace, theme, direction };
        page.element(content)
    }
}
