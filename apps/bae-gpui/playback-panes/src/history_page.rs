//! The side pane's History tab: the Mac's `MacHistoryPage`. The plays this
//! device holds, newest first, under the day they were played, everyone's or one
//! person's.

use std::{
    collections::{BTreeSet, HashMap},
    ops::Range,
    rc::Rc,
    time::{Duration, SystemTime},
};

use bae_gpui_album_tracks::{GpuiTrackRow, TrackRowLead, TrackRowLift, TrackRowListed};
use bae_gpui_bae_kit::{
    bridge_words::{LocalizedFailure, StatusTone},
    line_clock::LineNow,
    strings::{HistoryWords, Strings},
    text,
    text_direction::TextDirection,
    theme::{GpuiTheme, ThemeSpace},
    BridgeError, BridgeHistoryMember, BridgeHistoryPlay, BridgeHistoryShown, BridgeListCountExtra,
    BridgeTrackList, ImageTurn,
};
use bae_gpui_bae_kit_services::{
    DeviceTimeZone, HistoryList, HistoryStore, ImageCore, ImageStore, LibraryCalls,
    LibrarySessionHandle, ListAnchor,
};
use bae_gpui_bae_kit_views::{
    control::Control, error_details_alert, view_work_counter::ViewWorkCounter, AnchorBounds,
    GpuiErrorDetailsText, GpuiMenuItem, GpuiNotice, MenuEntry, NoticeAction, NoticeDetails,
    NoticeHeading, NoticeLook, NoticeOpening, VisiblePositions,
};
use bae_gpui_components::{GpuiContentUnavailable, GpuiInlineMenu};
use bae_gpui_library_kit::{
    clear_picks_while_shown, ListedTrackActions, ListedTrackRow, TrackListing,
};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, list, prelude::FluentBuilder, px, AnyElement, App, ClickEvent, Context, ElementId, Entity,
    FocusHandle, InteractiveElement, IntoElement, ListAlignment, ListOffset, ListState,
    ParentElement, Pixels, Render, Role, SharedString, StatefulInteractiveElement, Styled, Task,
    Window,
};

use crate::{GpuiQueuePlaceholderRow, GpuiQueueSection, QueueSectionKind};

/// The width of the column the plays' times hang in, left of the covers.
const TIME_WIDTH: Pixels = px(56.);
/// How tall a play's row is, with the gap under it.
const PITCH: Pixels = px(53.);

/// Takes the failure of a first read, which the page shows itself.
type LogFailure = Rc<dyn Fn(&'static str, &BridgeError)>;
/// Takes a later failure, to show the person.
type ReportFailure = Rc<dyn Fn(&'static str, &BridgeError, &mut App)>;

/// What a play's row keeps from one frame to the next.
#[derive(Clone)]
struct RowHandles {
    menu: FocusHandle,
    anchor: AnchorBounds,
}

/// The focus of the page's own controls.
struct PageFocus {
    choice: FocusHandle,
    retry: FocusHandle,
    details: FocusHandle,
}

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
    zone: DeviceTimeZone,
    /// The clock the day headings are worded against.
    now: LineNow,
    log: LogFailure,
    report: ReportFailure,
    scroll: ListState,
    handles: HashMap<String, RowHandles>,
    /// The position of the play under the pointer.
    hovered: Option<usize>,
    picked: BTreeSet<String>,
    focus: PageFocus,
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
        zone: DeviceTimeZone,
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
        cx.observe(actions.ui(), |page, ui, cx| {
            page.show(cx);
            let picked = ui.read(cx).picked_tracks(cx);
            if page.picked != *picked {
                page.picked = picked.clone();
                cx.notify();
            }
        })
        .detach();
        cx.observe(actions.theme(), |_, _, cx| cx.notify()).detach();
        cx.observe(actions.strings(), |_, _, cx| cx.notify()).detach();
        actions.observe_hearts(cx, |_: &mut Self, cx| cx.notify()).detach();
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
        let picked = actions.ui().read(cx).picked_tracks(cx).clone();
        let focus = PageFocus {
            choice: cx.focus_handle().tab_stop(true),
            retry: cx.focus_handle(),
            details: cx.focus_handle(),
        };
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
            handles: HashMap::new(),
            hovered: None,
            picked,
            focus,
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

    fn hover(&mut self, position: usize, over: bool, cx: &mut Context<Self>) {
        let hovered =
            if over { Some(position) } else { self.hovered.filter(|hovered| *hovered != position) };
        if self.hovered != hovered {
            self.hovered = hovered;
            cx.notify();
        }
    }

    /// Wake at the next local midnight after `now`, which changes which day is
    /// Today.
    fn wake_at_midnight(&mut self, now: i64, cx: &mut Context<Self>) {
        let next = self.zone.snapshot().and_then(|zone| HistoryWords::next_day_start(now, &zone));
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

    /// The choice of everyone's plays or one person's.
    fn choice(
        &self,
        members: &[BridgeHistoryMember],
        shown: &BridgeHistoryShown,
        theme: GpuiTheme,
        cx: &App,
    ) -> GpuiInlineMenu {
        let strings = self.actions.strings().read(cx);
        let control = Control::new(
            "history-choice",
            HistoryWords::shown_name(shown, strings),
            &self.focus.choice,
        );
        let everyone = *shown == BridgeHistoryShown::Everyone;
        let members = members.to_vec();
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
        GpuiInlineMenu { control, entries, stack: self.actions.stack().clone(), theme }
    }

    /// The heading of the day of `play`, ending in `menu`.
    fn heading(
        &self,
        play: &BridgeHistoryPlay,
        menu: Option<GpuiInlineMenu>,
        theme: GpuiTheme,
        cx: &App,
    ) -> gpui::Div {
        let strings = self.actions.strings().read(cx);
        let now =
            SystemTime::UNIX_EPOCH + Duration::from_millis((self.now)().max(0).unsigned_abs());
        let zone = self.zone.snapshot();
        // A day that names no date is reported as a bug and draws no words.
        let title =
            HistoryWords::day(&play.played_on, now, zone.as_ref(), strings).unwrap_or_default();
        GpuiQueueSection { title: title.into(), kind: QueueSectionKind::Day { menu }, theme }
            .element(strings, cx)
    }

    /// The inset of a row and of a heading: the margin the times hang in.
    fn inset<V: Styled>(&self, view: V, cx: &App) -> V {
        let direction = TextDirection::translated(self.actions.strings().read(cx));
        direction.pad(
            view,
            ThemeSpace::RELATED + GpuiTrackRow::hang(TIME_WIDTH),
            ThemeSpace::RELATED,
        )
    }

    fn item(
        &mut self,
        index: usize,
        positions: &VisiblePositions,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.actions.theme().read(cx).theme();
        let Some(position) = index.checked_sub(1) else {
            return self.first_heading(theme, cx);
        };
        let row = match self.list.read(cx).row(position).cloned() {
            Some(play) => self.play_row(position, play, theme, window, cx),
            None => {
                let strings = self.actions.strings().read(cx);
                let placeholder = GpuiQueuePlaceholderRow { theme }.element(strings);
                self.inset(div(), cx)
                    .h(PITCH)
                    .pb(ThemeSpace::HAIRLINE)
                    .child(placeholder)
                    .into_any_element()
            }
        };
        let list = self.list.read(cx);
        let next = list.row(position + 1).filter(|play| play.opens_day).cloned();
        let last = position + 1 == list.position_count();
        let heading = next.map(|play| self.inset(self.heading(&play, None, theme, cx), cx));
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
    fn first_heading(&mut self, theme: GpuiTheme, cx: &mut Context<Self>) -> AnyElement {
        let list = self.list.read(cx);
        let (Some(play), Some(count)) = (list.row(0).cloned(), list.count()) else {
            return div().into_any_element();
        };
        let (members, shown) = menu_of(&count.extra);
        let menu = self.choice(&members, &shown, theme, cx);
        self.inset(self.heading(&play, Some(menu), theme, cx), cx).into_any_element()
    }

    fn play_row(
        &mut self,
        position: usize,
        play: BridgeHistoryPlay,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let handles = self
            .handles
            .entry(play.id.clone())
            .or_insert_with(|| RowHandles {
                menu: cx.focus_handle().tab_stop(true),
                anchor: AnchorBounds::default(),
            })
            .clone();
        let actions = self.actions.clone();
        let zone = self.zone.snapshot();
        let track = play.track;
        let hover = self.hovered == Some(position);
        let picked = self.picked.contains(&track.track_id);
        let rating = actions.shown_rating(&track.track_id, track.rating, cx);
        let listed = TrackRowListed {
            who: Some(play.member),
            lift: TrackRowLift::Resting,
            bleed: false,
            remove: None,
        };
        let row = actions.strings().clone().update(cx, |strings, cx| {
            let id = ElementId::Name(format!("history-play-{}", play.id).into());
            // History is a record of past plays: it marks no playing track.
            let mut row = GpuiTrackRow::listed(id, &track, None, listed, strings);
            row.lead = TrackRowLead::Hanging {
                text: time(play.started_at, zone.as_ref(), strings),
                width: TIME_WIDTH,
            };
            row.hover = hover;
            row.picked = picked;
            row.rating = rating;
            row.load(ImageTurn::Visible, &self.images, theme, strings, window, cx)
        });
        let (album, release, track_id) = (
            track.display.album_id.clone(),
            track.display.release_id.clone(),
            track.track_id.clone(),
        );
        let opening = actions.clone();
        let view = self
            .inset(div(), cx)
            .id(("history-row", position))
            .debug_selector(move || format!("history-row-{position}"))
            .role(Role::ListItem)
            .aria_label(track.display.title.clone())
            .h(PITCH)
            .pb(ThemeSpace::HAIRLINE)
            .on_hover(cx.listener(move |page, over: &bool, _, cx| page.hover(position, *over, cx)))
            .on_click(move |event: &ClickEvent, _, cx| {
                if event.click_count() == 2 {
                    opening.go_to_album(album.clone(), release.clone(), track_id.clone(), cx);
                }
            });
        let list = self.track_list(cx);
        let view =
            actions.attach_picks(view, track.track_id.clone(), list.clone(), true, window, cx);
        let menu = ListedTrackRow::Listed {
            track,
            listing: TrackListing { list, play: None, removal: None },
        };
        actions.attach_menu(view, menu, handles.menu, handles.anchor).child(row).into_any_element()
    }

    /// The list the plays' tracks are picked in: History under the choice that
    /// its rows were read under.
    fn track_list(&self, cx: &App) -> BridgeTrackList {
        let member = self.list.read(cx).count().and_then(|count| {
            let (members, _) = menu_of(&count.extra);
            members.into_iter().find(|member| member.chosen).map(|member| member.member)
        });
        BridgeTrackList::History { member }
    }

    /// The line that says nobody's plays are here, over the choice of whose.
    fn empty(&self, theme: GpuiTheme, cx: &App) -> AnyElement {
        let count = self.list.read(cx).count().expect("an empty list has a count");
        let (members, shown) = menu_of(&count.extra);
        let strings = self.actions.strings().read(cx);
        let title = SharedString::from(HistoryWords::empty_title(&shown, strings));
        let menu = self.choice(&members, &shown, theme, cx);
        GpuiContentUnavailable { title, description: None, actions: vec![menu.into_any_element()] }
            .element(theme, cx)
            .into_any_element()
    }

    /// The notice of a read that failed before it showed its plays.
    fn failed(&self, error: &BridgeError, theme: GpuiTheme, cx: &mut Context<Self>) -> AnyElement {
        let strings = self.actions.strings().read(cx);
        let title = SharedString::from(
            text!(strings, Localizable, "Could not read your library").into_owned(),
        );
        let heading =
            NoticeHeading::Titled { title: title.clone(), advice: None, listed: Vec::new() };
        let mut notice = GpuiNotice::new(
            "history-failure",
            heading,
            StatusTone::Danger,
            NoticeLook::Centered(Default::default()),
        );
        if let Some(shown) = error.display_error(strings) {
            let list = self.list.clone();
            notice.action = NoticeAction::retry(
                &shown,
                "history-retry",
                &self.focus.retry,
                strings,
                move |_, cx| list.update(cx, |list, cx| list.retry(cx)),
            );
            if let Some(causes) = GpuiErrorDetailsText::from_failure(&shown, &title) {
                let stack = self.actions.stack().clone();
                let strings = self.actions.strings().clone();
                notice.details = Some(NoticeDetails {
                    opening: NoticeOpening::Button,
                    focus: self.focus.details.clone(),
                    tab_stop: true,
                    open: Rc::new(move |window, cx| {
                        let alert = error_details_alert(
                            causes.clone(),
                            title.clone(),
                            None,
                            strings.read(cx),
                        );
                        stack.update(cx, |stack, cx| stack.open_alert(alert, window, cx));
                    }),
                });
            }
        }
        div().size_full().child(notice.element(theme, strings, cx)).into_any_element()
    }

    fn plays(&mut self, plays: usize, cx: &mut Context<Self>) -> AnyElement {
        let page = cx.entity();
        let reporting = page.clone();
        let positions = VisiblePositions::new(plays, move |visible, cx| {
            reporting.update(cx, |page, cx| page.report_visible(visible.positions, cx));
        });
        let items = list(self.scroll.clone(), move |index, window, cx| {
            page.update(cx, |page, cx| page.item(index, &positions, window, cx))
        });
        div()
            .id("history-plays")
            .size_full()
            .role(Role::List)
            .child(items.size_full())
            .into_any_element()
    }
}

/// The people History's menu offers and whose plays its count describes.
fn menu_of(extra: &BridgeListCountExtra) -> (Vec<BridgeHistoryMember>, BridgeHistoryShown) {
    match extra {
        BridgeListCountExtra::History { members, shown } => (members.clone(), shown.clone()),
        _ => unreachable!("History's count query refuses another list's extra"),
    }
}

/// The time a play began, or none without the device's time zone.
fn time(
    started_at: i64,
    zone: Option<&bae_gpui_bae_kit::strings::DesktopTimeZone>,
    strings: &Strings,
) -> Option<SharedString> {
    HistoryWords::time(started_at, zone?, strings).map(Into::into)
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore> Render
    for GpuiHistoryPage<H, C, E, I>
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        self.wake_at_midnight((self.now)(), cx);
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
            self.plays(plays, cx)
        }
    }
}
