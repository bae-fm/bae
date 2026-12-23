use std::any::Any;

use bae_gpui_bae_kit::{
    bridge_catalog_apply_step_line,
    strings::Strings,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme},
    BridgeCatalogApplyStep, BridgeClosingProgress, BridgeMessage,
};
use bae_gpui_bae_kit_store::{FastValueArrival, LatestSource};
use bae_gpui_bae_kit_views::shot_elements::shot_text;
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, AppContext, Context, Entity, IntoElement,
    ParentElement, Render, SharedString, StyleRefinement, Styled, Window,
};

use crate::{GpuiProgress, GpuiProgressTrack, ProgressFill};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProgressLook {
    Line,
    Stage,
    Note,
}

pub struct ProgressStep {
    pub message: BridgeMessage,
    pub fill: ProgressFill,
}

impl ProgressStep {
    pub fn catalog(step: BridgeCatalogApplyStep) -> Self {
        Self { message: bridge_catalog_apply_step_line(step), fill: ProgressFill::Indeterminate }
    }

    pub fn closing(progress: &BridgeClosingProgress) -> Self {
        Self {
            message: BridgeMessage { key: progress.key.clone(), args: Vec::new() },
            fill: ProgressFill::Indeterminate,
        }
    }
}

type IdleContent = dyn Fn(&Strings, &App) -> AnyElement;

/// Show an operation's current step in place of its idle content.
pub struct GpuiProgressContainer {
    step: Option<ProgressStep>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    look: ProgressLook,
    track: Entity<GpuiProgressTrack>,
    idle: Box<IdleContent>,
    following: Option<Box<dyn Any>>,
}

impl GpuiProgressContainer {
    pub fn new(
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        look: ProgressLook,
        idle: impl Fn(&Strings, &App) -> AnyElement + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&theme, |view, _, cx| {
            let theme = view.theme.read(cx).theme();
            view.track.update(cx, |track, cx| track.set_theme(theme, cx));
            cx.notify();
        })
        .detach();
        cx.observe(&strings, |view, _, cx| {
            if let Some(step) = &view.step {
                let label = view.label(step, cx);
                view.track.update(cx, |track, cx| {
                    track.show(label, step.fill, FastValueArrival::Pushed, cx)
                });
            }
            cx.notify();
        })
        .detach();
        let track_theme = theme.read(cx).theme();
        let track = cx.new(|cx| GpuiProgressTrack::new("step-progress-track", track_theme, cx));
        Self { step: None, strings, theme, look, track, idle: Box::new(idle), following: None }
    }

    /// Read the source's current step before layout and subscribe to its changes.
    pub fn follow<V: Clone + PartialEq + 'static>(
        view: &Entity<Self>,
        steps: &LatestSource<V>,
        step: impl Fn(&V) -> ProgressStep + Copy + 'static,
        cx: &mut App,
    ) {
        let weak = view.downgrade();
        let (current, following) = steps.follow(move |value, cx| {
            if let Some(view) = weak.upgrade() {
                view.update(cx, |view, cx| {
                    view.show(value.map(step), FastValueArrival::Pushed, cx)
                });
            }
        });
        view.update(cx, |view, cx| {
            view.following = Some(Box::new(following));
            view.show(current.as_ref().map(step), FastValueArrival::Current, cx);
        });
    }

    pub fn show(
        &mut self,
        step: Option<ProgressStep>,
        arrival: FastValueArrival,
        cx: &mut Context<Self>,
    ) {
        let words_changed =
            self.step.as_ref().map(|step| &step.message) != step.as_ref().map(|step| &step.message);
        if self.look != ProgressLook::Note {
            let (label, fill) = match &step {
                Some(step) => (self.label(step, cx), step.fill),
                None => ("".into(), ProgressFill::Empty),
            };
            let arrival = if words_changed { FastValueArrival::Current } else { arrival };
            self.track.update(cx, |track, cx| track.show(label, fill, arrival, cx));
        }
        self.step = step;
        if words_changed {
            cx.notify();
        }
    }

    fn label(&self, step: &ProgressStep, cx: &App) -> SharedString {
        self.strings.read(cx).message(&step.message).into()
    }
}

impl Render for GpuiProgressContainer {
    fn render(
        &mut self,
        #[cfg_attr(not(debug_assertions), allow(unused_variables))] window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        #[cfg(debug_assertions)]
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let content = match (&self.step, self.look) {
            (None, _) => (self.idle)(self.strings.read(cx), cx),
            (Some(step), ProgressLook::Note) => GpuiThemeTextStyle::BODY
                .styled_div(true)
                .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
                .child(shot_text(self.label(step, cx), cx))
                .into_any_element(),
            (Some(step), _) => GpuiProgress::labelled(
                self.label(step, cx),
                self.track.clone().cached(StyleRefinement::default().w_full().h(px(4.))),
                theme,
                cx,
            )
            .w_full()
            .into_any_element(),
        };
        div()
            .w_full()
            .when(self.look == ProgressLook::Stage, |stage| {
                stage.max_w(px(360.)).flex().flex_col().items_center()
            })
            .child(content)
    }
}
