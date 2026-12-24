use std::{rc::Rc, time::Duration};

use bae_gpui_album_tracks::{GpuiTrackRow, TrackLeadActions};
use bae_gpui_bae_kit::{theme::ThemeOpacity, BridgeTrackList, BridgeTrackRating};
use bae_gpui_bae_kit_services::{LibraryCalls, LibrarySessionHandle};
use bae_gpui_bae_kit_store::Track;
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, AnchorBounds};
use bae_gpui_library_kit::{ListedTrackActions, ListedTrackRow};
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave, ui_store::TrackFlash};
use gpui::{
    div, ClickEvent, Context, ElementId, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, Role, SharedString, StatefulInteractiveElement, Styled,
    Subscription, Task, Window,
};

/// How long the pointer rests on a row before the row fills.
const HOVER_DELAY: Duration = Duration::from_millis(50);

/// How long a flash takes to fade out.
const FLASH: Duration = Duration::from_secs(3);

/// A flash that fills the row, until it has faded.
struct Flash {
    /// The opacity of the accent that fills the row now.
    opacity: f32,
    /// Steps the opacity down until the flash is gone.
    _fading: Task<()>,
}

/// Whether the pointer has rested on a row. GPUI keeps the row's hover only
/// while frames draw the row, so a row that a scroll takes out of the drawn rows
/// hears no leave: this is kept as element state, for as long as GPUI's.
#[derive(Default)]
struct PointerRest {
    fills: bool,
    /// Fills the row once the pointer has rested on it.
    waiting: Option<Task<()>>,
}

impl PointerRest {
    fn follow(&mut self, over: bool, cx: &mut Context<Self>) {
        if over {
            self.waiting = Some(cx.spawn(async move |rest, cx| {
                cx.background_executor().timer(HOVER_DELAY).await;
                // A row that no frame draws any longer fills nothing.
                rest.update(cx, |rest, cx| {
                    rest.fills = true;
                    cx.notify();
                })
                .ok();
            }));
        } else {
            self.waiting = None;
            if self.fills {
                self.fills = false;
                cx.notify();
            }
        }
    }
}

/// One row of the album page's track list: a [`GpuiTrackRow`] that fills under
/// the pointer, flashes when a jump arrives at its track, plays on a double
/// click and offers its context menu.
pub(crate) struct TrackRowView<H: LibrarySessionHandle, C: OutputCalls, E: TrackSave> {
    actions: ListedTrackActions<H, C, E>,
    release_id: String,
    track: Track,
    /// The width of the release's number column.
    position_width: Pixels,
    /// The tracks an action on this row runs on, as the row last drew them, and
    /// whether the row is picked.
    targets: Vec<String>,
    picked: bool,
    /// The rating the row drew last.
    rating: BridgeTrackRating,
    flash: Option<Flash>,
    focus: FocusHandle,
    play_focus: FocusHandle,
    anchor: AnchorBounds,
    _subscriptions: [Subscription; 5],
}

impl<H, C, E> TrackRowView<H, C, E>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
{
    pub(crate) fn new(
        actions: ListedTrackActions<H, C, E>,
        release_id: String,
        track: Track,
        position_width: Pixels,
        cx: &mut Context<Self>,
    ) -> Self {
        let ui = actions.ui().clone();
        let subscriptions = [
            cx.observe(&ui, |row, _, cx| row.follow_picks(cx)),
            cx.subscribe(&ui, |row, _, flash: &TrackFlash, cx| {
                if flash.0 == row.track.id {
                    row.start_flash(cx);
                }
            }),
            actions.observe_hearts(cx, |row: &mut Self, cx| row.follow_rating(cx)),
            cx.observe(actions.theme(), |_, _, cx| cx.notify()),
            cx.observe(actions.strings(), |_, _, cx| cx.notify()),
        ];
        let picked = ui.read(cx).picked_tracks(cx).contains(&track.id);
        let targets = ui.read(cx).track_targets(&track.id, cx);
        let rating = actions.shown_rating(&track.id, track.rating, cx);
        Self {
            actions,
            release_id,
            track,
            position_width,
            targets,
            picked,
            rating,
            flash: None,
            focus: cx.focus_handle(),
            play_focus: cx.focus_handle(),
            anchor: AnchorBounds::default(),
            _subscriptions: subscriptions,
        }
    }

    /// Show what the list's next answer says of the row's track.
    pub(crate) fn show(&mut self, track: &Track, position_width: Pixels, cx: &mut Context<Self>) {
        if self.track != *track || self.position_width != position_width {
            self.track = track.clone();
            self.position_width = position_width;
            self.rating = self.actions.shown_rating(&track.id, track.rating, cx);
            cx.notify();
        }
    }

    fn follow_picks(&mut self, cx: &mut Context<Self>) {
        let ui = self.actions.ui().read(cx);
        let picked = ui.picked_tracks(cx).contains(&self.track.id);
        let targets = ui.track_targets(&self.track.id, cx);
        if picked != self.picked || targets != self.targets {
            self.picked = picked;
            self.targets = targets;
            cx.notify();
        }
    }

    fn follow_rating(&mut self, cx: &mut Context<Self>) {
        let rating = self.actions.shown_rating(&self.track.id, self.track.rating, cx);
        if rating != self.rating {
            self.rating = rating;
            cx.notify();
        }
    }

    /// Fill the row with the accent, which eases out over [`FLASH`]. With motion
    /// off the row draws the flash's end state, which is no fill.
    fn start_flash(&mut self, cx: &mut Context<Self>) {
        if cx.reduce_motion() {
            return;
        }
        let strong = ThemeOpacity::TINT_STRONG;
        // The fill steps down a 255th of the accent at a time, the least a pixel
        // shows, so the row draws once for each step and no oftener. The row
        // draws the fill itself: GPUI renders each view above a changed one, so a
        // view of the fill's own inside the row would render the row too.
        let steps = (strong * 255.).round() as u16;
        let began = cx.background_executor().now();
        let fading = cx.spawn(async move |row, cx| {
            for step in (0..steps).rev() {
                // The fill's opacity is `strong * left²`, so it reaches this
                // step when the part of the flash left is the step's root.
                let share = f32::from(step) / f32::from(steps);
                let at = began + FLASH.mul_f32(1. - share.sqrt());
                let wait = at.saturating_duration_since(cx.background_executor().now());
                cx.background_executor().timer(wait).await;
                // A row whose list has gone fades nothing.
                row.update(cx, |row, cx| {
                    match &mut row.flash {
                        Some(flash) if step > 0 => flash.opacity = strong * share,
                        _ => row.flash = None,
                    }
                    cx.notify();
                })
                .ok();
            }
        });
        self.flash = Some(Flash { opacity: strong, _fading: fading });
        cx.notify();
    }

    fn lead_actions(&self) -> TrackLeadActions {
        let (actions, release, track) =
            (self.actions.clone(), self.release_id.clone(), self.track.id.clone());
        let (pauses, resumes) = (self.actions.clone(), self.actions.clone());
        TrackLeadActions {
            focus: self.play_focus.clone(),
            on_play: Rc::new(move |window, cx| {
                actions.play_release(release.clone(), track.clone(), window, cx);
            }),
            on_pause: Rc::new(move |_, _| pauses.pause()),
            on_resume: Rc::new(move |_, _| resumes.resume()),
        }
    }

    fn click(&mut self, event: &ClickEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.click_count() == 2 {
            let (release, track) = (self.release_id.clone(), self.track.id.clone());
            self.actions.play_release(release, track, window, cx);
        }
    }
}

impl<H, C, E> Render for TrackRowView<H, C, E>
where
    H: LibrarySessionHandle + LibraryCalls,
    C: OutputCalls,
    E: TrackSave,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.actions.theme().read(cx).theme();
        let id = SharedString::from(format!("album-track-{}", self.track.id));
        let lead = self.lead_actions();
        let rest = window.use_keyed_state("pointer-rest", cx, |_, _| PointerRest::default());
        let hover = rest.read(cx).fills;
        let row = self.actions.strings().clone().update(cx, |strings, cx| {
            let element_id = ElementId::Name(format!("{id}-row").into());
            let mut row =
                GpuiTrackRow::album(element_id, &self.track, self.position_width, lead, strings);
            row.hover = hover;
            row.picked = self.picked;
            row.rating = self.rating;
            row.flash = self.flash.as_ref().map(|flash| flash.opacity);
            row.album_element(theme, strings, window, cx)
        });
        let debug = id.clone();
        // A screen reader's focus and the row's picked state are the item's.
        let view = div()
            .id(id)
            .debug_selector(move || debug.into())
            .role(Role::ListItem)
            .aria_label(self.track.title.clone())
            .size_full()
            .on_hover(move |over, _, cx| rest.update(cx, |rest, cx| rest.follow(*over, cx)))
            .on_click(cx.listener(Self::click));
        let track_id = self.track.id.clone();
        let view = self.actions.attach_picks(
            view,
            track_id.clone(),
            BridgeTrackList::Release,
            true,
            window,
            cx,
        );
        let menu = ListedTrackRow::Release {
            release_id: self.release_id.clone(),
            track_id,
            rating: self.track.rating,
        };
        self.actions.attach_menu(view, menu, self.focus.clone(), self.anchor.clone()).child(row)
    }
}
