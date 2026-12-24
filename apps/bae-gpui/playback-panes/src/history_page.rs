//! The side pane's History tab: the Mac's `MacHistoryPage`. The plays this
//! device holds, newest first, under the day they were played, everyone's or one
//! person's.

use std::{
    collections::HashMap,
    ops::Range,
    rc::Rc,
    time::{Duration, SystemTime},
};

use bae_gpui_bae_kit::{
    bridge_words::LocalizedFailure,
    line_clock::LineNow,
    strings::HistoryWords,
    text,
    theme::{GpuiTheme, ThemeSpace},
    BridgeError, BridgeHistoryPlay, BridgeTrackList,
};
use bae_gpui_bae_kit_services::{
    DeviceTimeZone, HistoryCountExtra, HistoryList, HistoryStore, ImageCore, ImageStore,
    LibraryCalls, LibrarySessionHandle, ListAnchor,
};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, FailureNotice, GpuiMenuItem, MenuEntry,
    NoticeLook, VisiblePositions, WindowAction,
};
use bae_gpui_components::{GpuiContentUnavailable, GpuiInlineMenu};
use bae_gpui_library_kit::{clear_picks_while_shown, ListedTrackActions};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, list, prelude::FluentBuilder, AnyElement, AnyView, App, AppContext, Context, Entity,
    FocusHandle, InteractiveElement, IntoElement, ListAlignment, ListOffset, ListState,
    ParentElement, Render, Role, SharedString, StatefulInteractiveElement, StyleRefinement, Styled,
    Task, Window,
};

use crate::{
    history_row_view::{inset, HistoryRowHandles, HistoryRowView},
    queue_table::PITCH,
    GpuiQueuePlaceholderRow, GpuiQueueSection, QueueSectionKind,
};

/// Takes the failure of a first read, which the page shows itself.
type LogFailure = Rc<dyn Fn(&'static str, &BridgeError)>;
/// Takes a later failure, to show the person.
type ReportFailure = Rc<dyn Fn(&'static str, &BridgeError, &mut App)>;

/// The plays, under their days' headings. Each item of the list is one play with
/// the heading of the next play's day under it where that play starts one, after
/// a first item of the newest play's day. So an item's row is at its top, and a
/// new play on the newest day changes no item that is on screen below it.
pub struct GpuiHistoryPage<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave, I: ImageCore> {
    /// The request for one person's plays, or everyone's.
    history: Entity<HistoryStore>,
    /// The plays `history` asks for.
    list: Entity<HistoryList>,
    actions: ListedTrackActions<H, C, E>,
    images: ImageStore<I>,
    zone: Entity<DeviceTimeZone>,
    /// The clock the day headings are worded against.
    now: LineNow,
    log: LogFailure,
    report: ReportFailure,
    scroll: ListState,
    /// The views of the plays' rows that the last frame drew, by their plays'
    /// ids, and those of the frame before that this one has not drawn yet.
    rows: HashMap<String, Entity<HistoryRowView<H, C, E, I>>>,
    earlier_rows: HashMap<String, Entity<HistoryRowView<H, C, E, I>>>,
    choice_focus: FocusHandle,
    /// The focus of a failed read's *Retry* and *Details*, which the page keeps so
    /// that a focused button leaves with its notice and takes no frame of its own.
    retry_focus: FocusHandle,
    details_focus: FocusHandle,
    /// The failure of the list's reads that was last logged or reported.
    failure: Option<BridgeError>,
    /// The next local midnight, when the headings are worded again.
    midnight: Option<(i64, Task<()>)>,
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore>
    GpuiHistoryPage<H, C, E, I>
{
    pub fn new(
        history: Entity<HistoryStore>,
        list: Entity<HistoryList>,
        actions: ListedTrackActions<H, C, E>,
        images: ImageStore<I>,
        zone: Entity<DeviceTimeZone>,
        now: LineNow,
        log: LogFailure,
        report: ReportFailure,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&list, |page, _, cx| {
            page.follow_list(cx);
            cx.notify();
        })
        .detach();
        cx.observe(actions.ui(), |page, _, cx| page.show(cx)).detach();
        cx.observe(actions.theme(), |_, _, cx| cx.notify()).detach();
        cx.observe(actions.strings(), |_, _, cx| cx.notify()).detach();
        cx.observe(&zone, |_, _, cx| cx.notify()).detach();
        // A device that slept over midnight runs the midnight timer late.
        cx.observe_window_activation(window, |_, window, cx| {
            if window.is_window_active() {
                cx.notify();
            }
        })
        .detach();
        clear_picks_while_shown(actions.ui(), cx);
        cx.on_release(|page, cx| {
            let list = page.list.clone();
            page.history.update(cx, |history, cx| history.deactivate(&list, cx));
        })
        .detach();
        let choice_focus = cx.focus_handle().tab_stop(true);
        let mut page = Self {
            history,
            list,
            actions,
            images,
            zone,
            now,
            log,
            report,
            scroll: ListState::new(0, ListAlignment::Top, PITCH),
            rows: HashMap::new(),
            earlier_rows: HashMap::new(),
            choice_focus,
            retry_focus: cx.focus_handle(),
            details_focus: cx.focus_handle(),
            failure: None,
            midnight: None,
        };
        page.show(cx);
        page.follow_list(cx);
        page
    }

    /// Ask for the plays of the person the window's choice names.
    fn show(&mut self, cx: &mut Context<Self>) {
        let person = self.actions.ui().read(cx).history_person().map(str::to_owned);
        let list = self.list.clone();
        self.history.update(cx, |history, cx| history.show(person, &list, cx));
    }

    /// Give the list's items the count of its plays, move the scroll with the
    /// plays that came or went above the top one, and take a new failure.
    fn follow_list(&mut self, cx: &mut Context<Self>) {
        let list = self.list.read(cx);
        let plays = list.position_count();
        let items = if plays == 0 { 0 } else { plays + 1 };
        let anchor = list.anchor_position();
        let replacing = list.replacement_error().is_some();
        let failure = list.replacement_error().or_else(|| list.read_error()).cloned();
        let old = self.scroll.item_count();
        if items > old {
            self.scroll.splice(old..old, items - old);
        } else if items < old {
            self.scroll.splice(items..old, 0);
        }
        if let Some((position, offset)) = anchor {
            self.scroll.scroll_to(ListOffset { item_ix: position + 1, offset_in_item: -offset });
        }
        if failure != self.failure {
            match &failure {
                Some(error) if replacing => (self.log)("Read History", error),
                Some(error) => (self.report)("Read History", error, cx),
                None => {}
            }
            self.failure = failure;
        }
    }

    /// Tell the list which plays are on screen, and which of them stays in place
    /// as plays come above it. At the top of the list none does, so a new play
    /// shows there.
    fn report_visible(&mut self, plays: Range<usize>, cx: &mut Context<Self>) {
        let top = self.scroll.logical_scroll_top();
        self.list.update(cx, |list, _| {
            let anchor = top.item_ix.checked_sub(1).and_then(|position| {
                list.row(position).map(|play| ListAnchor {
                    id: play.id.clone(),
                    position,
                    offset: -top.offset_in_item,
                })
            });
            list.set_visible(plays, anchor);
        });
    }

    /// Wake at the next local midnight after `now`, which changes which day is
    /// Today.
    fn wake_at_midnight(&mut self, now: i64, cx: &mut Context<Self>) {
        let next =
            self.zone.read(cx).snapshot().and_then(|zone| HistoryWords::next_day_start(now, &zone));
        let Some(next) = next else {
            self.midnight = None;
            return;
        };
        if self.midnight.as_ref().is_some_and(|(at, _)| *at == next) {
            return;
        }
        let wait = Duration::from_millis(next.saturating_sub(now).max(0).unsigned_abs());
        let timer = cx.background_executor().timer(wait);
        let wake = cx.spawn(async move |page, cx| {
            timer.await;
            // A released page drops the task with itself, so this reaches a page.
            drop(page.update(cx, |page, cx| {
                page.midnight = None;
                cx.notify();
            }));
        });
        self.midnight = Some((next, wake));
    }

    /// The choice of everyone's plays or one person's, in body text where it
    /// is the empty message's `action`.
    fn choice(
        &self,
        count: &HistoryCountExtra,
        action: bool,
        theme: GpuiTheme,
        cx: &App,
    ) -> GpuiInlineMenu {
        let strings = self.actions.strings().read(cx);
        let control = Control::new(
            "history-choice",
            HistoryWords::shown_name(&count.shown, strings),
            &self.choice_focus,
        );
        let everyone = count.member.is_none();
        let members = count.members.clone();
        let ui = self.actions.ui().clone();
        let strings = self.actions.strings().clone();
        let entries = Rc::new(move |cx: &mut App| {
            let choose = |person: Option<String>| {
                let ui = ui.clone();
                move |_: &mut Window, cx: &mut App| {
                    ui.update(cx, |ui, cx| ui.show_history(person.clone(), cx));
                }
            };
            let title = HistoryWords::everyone(strings.read(cx));
            let mut entries =
                vec![MenuEntry::Item(GpuiMenuItem::new(title, choose(None)).checked(everyone))];
            entries.extend(members.iter().map(|member| {
                let item =
                    GpuiMenuItem::new(member.name.clone(), choose(Some(member.member.clone())));
                MenuEntry::Item(item.checked(member.chosen))
            }));
            entries
        });
        GpuiInlineMenu { control, action, entries, stack: self.actions.stack().clone(), theme }
    }

    /// The heading of the day of `play`, worded against `now` and ending in
    /// `menu`.
    fn heading(
        &self,
        play: &BridgeHistoryPlay,
        now: SystemTime,
        menu: Option<GpuiInlineMenu>,
        theme: GpuiTheme,
        cx: &App,
    ) -> gpui::Div {
        let strings = self.actions.strings().read(cx);
        let zone = self.zone.read(cx).snapshot();
        let title: SharedString =
            match HistoryWords::day(&play.played_on, now, zone.as_ref(), strings) {
                Some(title) => title.into(),
                // The strings report a day that names no date.
                None => text!(strings, Core, "core.error.category.internal").into(),
            };
        let section = GpuiQueueSection { title, kind: QueueSectionKind::Day { menu }, theme }
            .element(strings, cx);
        inset(div(), strings).child(section)
    }

    fn item(
        &mut self,
        index: usize,
        now: SystemTime,
        positions: &VisiblePositions,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.actions.theme().read(cx).theme();
        let Some(position) = index.checked_sub(1) else {
            return self.first_heading(now, theme, cx);
        };
        let row = match self.list.read(cx).row(position).cloned() {
            Some(play) => {
                let style = StyleRefinement::default().w_full().h(PITCH);
                AnyView::from(self.row(play, cx)).cached(style).into_any_element()
            }
            None => {
                let strings = self.actions.strings().read(cx);
                let placeholder = GpuiQueuePlaceholderRow { theme }.element(strings);
                inset(div(), strings)
                    .h(PITCH)
                    .pb(ThemeSpace::HAIRLINE)
                    .child(placeholder)
                    .into_any_element()
            }
        };
        let list = self.list.read(cx);
        let next = list.row(position + 1).filter(|play| play.opens_day).cloned();
        let last = position + 1 == list.position_count();
        let heading = next.map(|play| self.heading(&play, now, None, theme, cx));
        div()
            .relative()
            .w_full()
            .child(row)
            .children(heading)
            .when(last, |item| item.pb(ThemeSpace::SECTION))
            .child(positions.marker(position..position + 1))
            .into_any_element()
    }

    /// The newest play's day, which ends in the choice of whose plays.
    fn first_heading(
        &mut self,
        now: SystemTime,
        theme: GpuiTheme,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let list = self.list.read(cx);
        let (Some(play), Some(count)) = (list.row(0).cloned(), list.count()) else {
            return div().into_any_element();
        };
        let menu = self.choice(&count.extra, false, theme, cx);
        self.heading(&play, now, Some(menu), theme, cx).into_any_element()
    }

    /// The view of `play`'s row: the one the last frame drew, unless the play
    /// or its list has changed since, when a new one keeps its focus.
    fn row(
        &mut self,
        play: BridgeHistoryPlay,
        cx: &mut Context<Self>,
    ) -> Entity<HistoryRowView<H, C, E, I>> {
        // The list the play's track is picked in: History under the choice that
        // its rows were read under.
        let count = self.list.read(cx).count().expect("a play's row is drawn under its count");
        let tracks = BridgeTrackList::History { member: count.extra.member.clone() };
        let id = play.id.clone();
        let earlier = self.rows.remove(&id).or_else(|| self.earlier_rows.remove(&id));
        let row = match earlier {
            Some(row) if row.read(cx).shows(&play, &tracks) => row,
            earlier => {
                let handles = match earlier {
                    Some(row) => row.read(cx).handles(),
                    None => HistoryRowHandles::new(cx),
                };
                let (actions, images, zone) =
                    (self.actions.clone(), self.images.clone(), self.zone.clone());
                cx.new(|cx| HistoryRowView::new(actions, images, zone, play, tracks, handles, cx))
            }
        };
        self.rows.insert(id, row.clone());
        row
    }

    /// The line that says nobody's plays are here, over the choice of whose.
    fn empty(&self, theme: GpuiTheme, cx: &App) -> AnyElement {
        let count = self.list.read(cx).count().expect("an empty list has a count");
        let strings = self.actions.strings().read(cx);
        let title = SharedString::from(HistoryWords::empty_title(&count.extra.shown, strings));
        let menu = self.choice(&count.extra, true, theme, cx);
        GpuiContentUnavailable { title, description: None, actions: vec![menu.into_any_element()] }
            .element(theme, cx)
            .into_any_element()
    }

    /// The notice of a read that failed before it showed its plays.
    fn failed(&self, error: &BridgeError, theme: GpuiTheme, cx: &App) -> AnyElement {
        let strings = self.actions.strings().read(cx);
        let title = text!(strings, Localizable, "Could not read your library").into_owned();
        let list = self.list.clone();
        let retry: WindowAction = Rc::new(move |_, cx| list.update(cx, |list, cx| list.retry(cx)));
        let notice = error.display_error(strings).map(|error| {
            FailureNotice {
                id: "history-failure",
                title: Some(title.into()),
                error: &error,
                look: NoticeLook::Centered(Default::default()),
                retry: Some((retry, &self.retry_focus)),
                details_focus: self.details_focus.clone(),
            }
            .element(
                self.actions.stack().downgrade(),
                self.actions.strings(),
                theme,
                cx,
            )
        });
        div().size_full().flex().flex_col().justify_center().children(notice).into_any_element()
    }

    /// The plays, with every day heading of one frame worded against `now`.
    fn plays(&mut self, plays: usize, now: SystemTime, cx: &mut Context<Self>) -> AnyElement {
        let page = cx.entity();
        let reporting = page.clone();
        let positions = VisiblePositions::new(plays, move |visible, cx| {
            reporting.update(cx, |page, cx| page.report_visible(visible.positions, cx));
        });
        let items = list(self.scroll.clone(), move |index, _, cx| {
            page.update(cx, |page, cx| page.item(index, now, &positions, cx))
        });
        div()
            .id("history-plays")
            .size_full()
            .role(Role::List)
            .child(items.size_full())
            .into_any_element()
    }
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore> Render
    for GpuiHistoryPage<H, C, E, I>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let now = (self.now)();
        self.wake_at_midnight(now, cx);
        self.earlier_rows = std::mem::take(&mut self.rows);
        let theme = self.actions.theme().read(cx).theme();
        let list = self.list.read(cx);
        if let Some(error) = list.replacement_error().cloned() {
            return self.failed(&error, theme, cx);
        }
        let (counted, plays) = (list.count().is_some(), list.position_count());
        if !counted {
            div().into_any_element()
        } else if plays == 0 {
            self.empty(theme, cx)
        } else {
            let now = SystemTime::UNIX_EPOCH + Duration::from_millis(now.max(0).unsigned_abs());
            self.plays(plays, now, cx)
        }
    }
}
