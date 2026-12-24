use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use bae_gpui_bae_kit::theme::GpuiTheme;
use bae_gpui_bae_kit_store::{FastValueArrival, FastValueGlide};
use bae_gpui_bae_kit_views::MotionSettings;
use gpui::{
    AnyWindowHandle, App, Context, ElementId, Entity, IntoElement, Pixels, Render, SharedString,
    WeakEntity, Window,
};

use crate::{progress::TrackFill, GpuiProgress, ProgressFill};

const SWEEP: Duration = Duration::from_millis(1400);

#[derive(Clone, Copy)]
struct Paint {
    window: AnyWindowHandle,
    width: Pixels,
    scale: f32,
    height: Pixels,
    fill: TrackFill,
    fixed: bool,
}

/// The changing leaf for a step or transfer. Its surroundings supply the words and layout.
pub struct GpuiProgressTrack {
    id: ElementId,
    label: SharedString,
    theme: GpuiTheme,
    fill: ProgressFill,
    motion: FastValueGlide,
    began: Instant,
    paint: Rc<Cell<Option<Paint>>>,
    pending: Rc<Cell<bool>>,
}

impl GpuiProgressTrack {
    /// The bar of one step, which lives as long as the window draws it under `key`.
    pub fn kept(
        key: ElementId,
        id: &'static str,
        label: &SharedString,
        fill: ProgressFill,
        theme: GpuiTheme,
        window: &mut Window,
        cx: &mut App,
    ) -> Entity<Self> {
        let shown = label.clone();
        let track = window.use_keyed_state(key, cx, |_, cx| {
            let mut track = Self::new(id, theme, cx);
            track.show(shown, fill, FastValueArrival::Current, cx);
            track
        });
        track.update(cx, |track, cx| track.set_theme(theme, cx));
        track
    }

    pub fn new(id: impl Into<ElementId>, theme: GpuiTheme, cx: &App) -> Self {
        Self {
            id: id.into(),
            label: "".into(),
            theme,
            fill: ProgressFill::Empty,
            motion: FastValueGlide::default(),
            began: cx.background_executor().now(),
            paint: Rc::default(),
            pending: Rc::default(),
        }
    }

    pub fn show(
        &mut self,
        label: SharedString,
        fill: ProgressFill,
        arrival: FastValueArrival,
        cx: &mut Context<Self>,
    ) {
        let now = cx.background_executor().now();
        let fixed = self.paint.get().is_some_and(|paint| paint.fixed);
        let current = arrival == FastValueArrival::Current;
        if fill == ProgressFill::Indeterminate && (self.fill != fill || current) {
            self.began = now;
        }
        let shown_as =
            if fixed || cx.reduce_motion() { FastValueArrival::Current } else { arrival };
        self.motion.set(fill.fraction(), shown_as, now);
        let changed_kind = std::mem::discriminant(&self.fill) != std::mem::discriminant(&fill);
        let completed = self.fill != fill && fill == ProgressFill::Counted(1.);
        let words_changed = self.label != label;
        self.fill = fill;
        self.label = label;
        if changed_kind || words_changed || current || completed {
            cx.notify();
        } else if let Some(paint) = self.paint.get() {
            let (value, moving) = self.sample(now, paint.fixed, cx.reduce_motion());
            if paint.fill.edges(paint.width, paint.height, paint.scale)
                != value.edges(paint.width, paint.height, paint.scale)
            {
                cx.notify();
            } else if moving {
                let view = cx.weak_entity();
                let pending = self.pending.clone();
                cx.defer(move |cx| {
                    let _closed = paint.window.update(cx, |_, window, _| {
                        if window.is_visible() {
                            Self::next(view, pending, window);
                        }
                    });
                });
            }
        }
    }

    pub fn set_theme(&mut self, theme: GpuiTheme, cx: &mut Context<Self>) {
        if self.theme != theme {
            self.theme = theme;
            cx.notify();
        }
    }

    fn sample(&self, now: Instant, fixed: bool, reduced: bool) -> (TrackFill, bool) {
        match self.fill {
            ProgressFill::Empty => (TrackFill::Empty, false),
            ProgressFill::Counted(_) => (
                TrackFill::Counted(
                    self.motion
                        .sample(now, reduced || fixed)
                        .expect("a counted track has a target"),
                ),
                self.motion.is_moving(now, reduced || fixed),
            ),
            ProgressFill::Indeterminate if fixed || reduced => (TrackFill::Still, false),
            ProgressFill::Indeterminate => {
                let elapsed = now.saturating_duration_since(self.began);
                let phase = (elapsed.as_secs_f64() / SWEEP.as_secs_f64()).fract() as f32;
                (TrackFill::Marching(gpui::ease_in_out(phase)), true)
            }
        }
    }

    fn next(view: WeakEntity<Self>, pending: Rc<Cell<bool>>, window: &Window) {
        if pending.replace(true) {
            return;
        }
        window.on_next_frame(move |window, cx| {
            pending.set(false);
            let Some(entity) = view.upgrade() else { return };
            let state = entity.read(cx);
            let Some(paint) = state.paint.get() else { return };
            let fixed = MotionSettings::for_window(window, cx).is_fixed();
            let (fill, moving) =
                state.sample(cx.background_executor().now(), fixed, cx.reduce_motion());
            if !window.is_visible() {
                return;
            }
            if paint.fill.edges(paint.width, paint.height, paint.scale)
                != fill.edges(paint.width, paint.height, paint.scale)
            {
                cx.notify(entity.entity_id());
            } else if moving {
                Self::next(view, pending, window);
            }
        });
    }
}

impl Render for GpuiProgressTrack {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let fixed = MotionSettings::for_window(window, cx).is_fixed();
        let (fill, moving) = self.sample(cx.background_executor().now(), fixed, cx.reduce_motion());
        let paint = self.paint.clone();
        let pending = self.pending.clone();
        let view = cx.weak_entity();
        GpuiProgress::sampled_bar(
            self.id.clone(),
            self.label.clone(),
            fill,
            self.theme,
            move |bounds, window, cx| {
                bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::element(
                    window,
                    cx,
                    "Progress track",
                    bae_gpui_bae_kit_views::view_work_counter::ElementWork::Paint,
                );
                paint.set(Some(Paint {
                    window: window.window_handle(),
                    width: bounds.size.width,
                    height: bounds.size.height,
                    scale: window.scale_factor(),
                    fill,
                    fixed,
                }));
                if moving && window.is_visible() {
                    Self::next(view, pending, window);
                }
            },
            cx,
        )
    }
}
