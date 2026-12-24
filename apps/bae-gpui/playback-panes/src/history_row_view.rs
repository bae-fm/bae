use bae_gpui_album_tracks::{GpuiTrackRow, TrackRowLead, TrackRowLift, TrackRowListed};
use bae_gpui_bae_kit::{
    strings::{HistoryWords, Strings},
    text,
    text_direction::TextDirection,
    theme::ThemeSpace,
    BridgeHistoryPlay, BridgeTrackList, BridgeTrackRating, ImageTurn,
};
use bae_gpui_bae_kit_services::{
    DeviceTimeZone, ImageCore, ImageStore, LibraryCalls, LibrarySessionHandle,
};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, AnchorBounds};
use bae_gpui_library_kit::{ListedTrackActions, ListedTrackRow, TrackListing};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, px, ClickEvent, Context, ElementId, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, Role, StatefulInteractiveElement, Styled, Subscription, Window,
};

/// The width of the column the plays' times hang in, left of the covers.
const TIME_WIDTH: Pixels = px(56.);
/// How tall a play's row is, with the gap under it.
pub(crate) const PITCH: Pixels = px(53.);

/// The inset of a play's row and of a day's heading: the margin the times hang
/// in.
pub(crate) fn inset<V: Styled>(view: V, strings: &Strings) -> V {
    TextDirection::translated(strings).pad(
        view,
        ThemeSpace::RELATED + GpuiTrackRow::hang(TIME_WIDTH),
        ThemeSpace::RELATED,
    )
}

/// What a play's row keeps while its play changes under it.
#[derive(Clone)]
pub(crate) struct HistoryRowHandles {
    menu: FocusHandle,
    anchor: AnchorBounds,
}

impl HistoryRowHandles {
    pub(crate) fn new<V>(cx: &mut Context<V>) -> Self {
        Self { menu: cx.focus_handle().tab_stop(true), anchor: AnchorBounds::default() }
    }
}

/// One play of History: when it started, the track, who played it, and the
/// track's length and rating. The person picks plays together and drags their
/// tracks out; a double click opens the track's album at the track.
pub(crate) struct HistoryRowView<
    H: LibrarySessionHandle,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
> {
    actions: ListedTrackActions<H, C, E>,
    images: ImageStore<I>,
    zone: Entity<DeviceTimeZone>,
    play: BridgeHistoryPlay,
    /// The list the play's track is picked in.
    list: BridgeTrackList,
    handles: HistoryRowHandles,
    hover: bool,
    /// The tracks an action on this row runs on, as the row last drew them, and
    /// whether the row is picked.
    targets: Vec<String>,
    picked: bool,
    /// The rating the row drew last.
    rating: BridgeTrackRating,
    _subscriptions: [Subscription; 5],
}

impl<H, C, E, I> HistoryRowView<H, C, E, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    pub(crate) fn new(
        actions: ListedTrackActions<H, C, E>,
        images: ImageStore<I>,
        zone: Entity<DeviceTimeZone>,
        play: BridgeHistoryPlay,
        list: BridgeTrackList,
        handles: HistoryRowHandles,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = [
            cx.observe(actions.ui(), |row, _, cx| row.follow_picks(cx)),
            actions.observe_hearts(cx, |row: &mut Self, cx| row.follow_rating(cx)),
            cx.observe(actions.theme(), |_, _, cx| cx.notify()),
            cx.observe(actions.strings(), |_, _, cx| cx.notify()),
            cx.observe(&zone, |_, _, cx| cx.notify()),
        ];
        let ui = actions.ui().read(cx);
        let picked = ui.picked_tracks(cx).contains(&play.track.track_id);
        let targets = ui.track_targets(&play.track.track_id, cx);
        let rating = actions.shown_rating(&play.track.track_id, play.track.rating, cx);
        Self {
            actions,
            images,
            zone,
            play,
            list,
            handles,
            hover: false,
            targets,
            picked,
            rating,
            _subscriptions: subscriptions,
        }
    }

    /// Whether this row shows `play`, picked in `list`.
    pub(crate) fn shows(&self, play: &BridgeHistoryPlay, list: &BridgeTrackList) -> bool {
        self.play == *play && self.list == *list
    }

    pub(crate) fn handles(&self) -> HistoryRowHandles {
        self.handles.clone()
    }

    fn follow_picks(&mut self, cx: &mut Context<Self>) {
        let ui = self.actions.ui().read(cx);
        let picked = ui.picked_tracks(cx).contains(&self.play.track.track_id);
        let targets = ui.track_targets(&self.play.track.track_id, cx);
        if picked != self.picked || targets != self.targets {
            self.picked = picked;
            self.targets = targets;
            cx.notify();
        }
    }

    fn follow_rating(&mut self, cx: &mut Context<Self>) {
        let track = &self.play.track;
        let rating = self.actions.shown_rating(&track.track_id, track.rating, cx);
        if rating != self.rating {
            self.rating = rating;
            cx.notify();
        }
    }

    fn hover(&mut self, over: bool, cx: &mut Context<Self>) {
        if self.hover != over {
            self.hover = over;
            cx.notify();
        }
    }
}

impl<H, C, E, I> Render for HistoryRowView<H, C, E, I>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
    I: ImageCore,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.actions.theme().read(cx).theme();
        let zone = self.zone.read(cx).snapshot();
        let track = self.play.track.clone();
        let listed = TrackRowListed {
            who: Some(self.play.member.clone()),
            lift: TrackRowLift::Resting,
            bleed: false,
            remove: None,
        };
        let row = self.actions.strings().clone().update(cx, |strings, cx| {
            let id = ElementId::Name(format!("history-play-{}-row", self.play.id).into());
            // History is a record of past plays: it marks no playing track.
            let mut row = GpuiTrackRow::listed(id, &track, None, listed, strings);
            // Without the device's time zone a play shows no time. A start that
            // names no time of day says so, and the strings report it.
            let width = TIME_WIDTH;
            row.lead = match zone.as_ref() {
                None => TrackRowLead::Hanging { text: None, width },
                Some(zone) => match HistoryWords::time(self.play.started_at, zone, strings) {
                    Some(time) => TrackRowLead::Hanging { text: Some(time.into()), width },
                    None => TrackRowLead::HangingFailure {
                        words: text!(strings, Core, "core.error.category.internal").into(),
                        width,
                    },
                },
            };
            row.hover = self.hover;
            row.picked = self.picked;
            row.rating = self.rating;
            row.load(ImageTurn::Visible, &self.images, theme, strings, window, cx)
        });
        let (album, release, track_id) = (
            track.display.album_id.clone(),
            track.display.release_id.clone(),
            track.track_id.clone(),
        );
        let opening = self.actions.clone();
        let debug = format!("history-play-{}", self.play.id);
        let view = inset(div(), self.actions.strings().read(cx))
            .id(ElementId::Name(debug.clone().into()))
            .debug_selector(move || debug)
            .role(Role::ListItem)
            .aria_label(track.display.title.clone())
            .size_full()
            .pb(ThemeSpace::HAIRLINE)
            .on_hover(cx.listener(|row, over: &bool, _, cx| row.hover(*over, cx)))
            .on_click(move |event: &ClickEvent, _, cx| {
                if event.click_count() == 2 {
                    opening.go_to_album(album.clone(), release.clone(), track_id.clone(), cx);
                }
            });
        let view = self.actions.attach_picks(
            view,
            track.track_id.clone(),
            self.list.clone(),
            true,
            window,
            cx,
        );
        let menu = ListedTrackRow::Listed {
            track,
            listing: TrackListing { list: self.list.clone(), play: None, removal: None },
        };
        self.actions
            .attach_menu(view, menu, self.handles.menu.clone(), self.handles.anchor.clone())
            .child(row)
    }
}
