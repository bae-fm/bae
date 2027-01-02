use std::{any::Any, borrow::Cow};

use bae_gpui_bae_kit::{
    bridge_catalog_apply_step_line,
    bridge_words::bridge_musicbrainz_busy_line,
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeCandidateAction, BridgeCatalogApplyStep, BridgeMessage,
};
use bae_gpui_bae_kit_services::ProgressStep as SetupStep;
use bae_gpui_bae_kit_store::{FastValueArrival, LatestSource};
use bae_gpui_bae_kit_views::{shot_elements::shown_text, GpuiSpinner};
use bae_gpui_services::candidate_action_label::CandidateActionLabel;
use gpui::{
    div, prelude::FluentBuilder, px, AnyElement, App, AppContext, Context, Entity, IntoElement,
    ParentElement, Pixels, Render, SharedString, StyleRefinement, Styled, Window,
};

use crate::{
    GpuiProgress, GpuiProgressLine, GpuiProgressRing, GpuiProgressTrack, ProgressFill,
    ProgressLineForm,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ProgressLook {
    Line,
    /// One line as wide as its container, the step beside its bar, as a list row shows it.
    Inline,
    Stage,
    Note,
    /// A ring alone, which fills with the step's share and turns for a step that counts
    /// nothing.
    Ring,
}

/// The words over a step's bar.
#[derive(Clone, PartialEq)]
pub enum StepLabel {
    Message(BridgeMessage),
    /// A bulk action over folders, with how many it runs on once they are counted.
    SelectionAction {
        action: BridgeCandidateAction,
        total: Option<u64>,
    },
    /// A storage setup checking that the folder the person chose holds nothing else.
    CheckingFolder(String),
    /// A setup that makes this computer the one that keeps the library.
    CreatingSharedCopy,
}

impl StepLabel {
    pub fn text(&self, strings: &Strings) -> String {
        match self {
            Self::Message(message) => strings.message(message).into_owned(),
            Self::SelectionAction { action, total: Some(total) } => {
                action.label_with_count(*total, strings)
            }
            Self::SelectionAction { action, total: None } => action.label(strings),
            Self::CheckingFolder(folder) => {
                text!(strings, Localizable, "Checking the folder %@…", folder).into_owned()
            }
            Self::CreatingSharedCopy => {
                text!(strings, Core, "ui.gpui.sync_setup.creating_shared_copy").into_owned()
            }
        }
    }
}

pub struct ProgressStep {
    pub label: StepLabel,
    pub fill: ProgressFill,
}

impl ProgressStep {
    pub fn catalog(step: BridgeCatalogApplyStep) -> Self {
        Self {
            label: StepLabel::Message(bridge_catalog_apply_step_line(step)),
            fill: ProgressFill::Indeterminate,
        }
    }

    /// The wait while MusicBrainz turns everyone away, which counts nothing.
    pub fn musicbrainz_busy() -> Self {
        Self {
            label: StepLabel::Message(bridge_musicbrainz_busy_line()),
            fill: ProgressFill::Indeterminate,
        }
    }

    /// A step of an operation that core names and counts.
    pub fn setup(step: &impl SetupStep) -> Self {
        Self {
            label: StepLabel::Message(BridgeMessage {
                key: step.key().to_owned(),
                args: Vec::new(),
            }),
            fill: step.fraction().map_or(ProgressFill::Indeterminate, |fraction| {
                ProgressFill::Counted(fraction as f32)
            }),
        }
    }
}

/// The height of a step's bar.
const BAR_HEIGHT: Pixels = px(4.);

type IdleContent = dyn Fn(&Strings, &App) -> AnyElement;

/// What a container draws a step with.
enum Drawn {
    /// The [`ProgressLook::Ring`].
    Ring(Entity<GpuiProgressRing>),
    /// The words and the bar of the other looks.
    Track { look: TrackLook, track: Entity<GpuiProgressTrack> },
}

/// The [`ProgressLook`]s that show a step's words.
#[derive(Clone, Copy, PartialEq, Eq)]
enum TrackLook {
    Line,
    Inline,
    Stage,
    Note,
}

/// Show an operation's current step in place of its idle content.
pub struct GpuiProgressContainer {
    step: Option<ProgressStep>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    drawn: Drawn,
    idle: Box<IdleContent>,
    following: Option<Box<dyn Any>>,
}

impl GpuiProgressContainer {
    /// The height of a [`ProgressLook::Line`] that shows a step: its label's one line over its bar.
    pub fn line_height() -> Pixels {
        let label = GpuiThemeTextStyle::BODY.line_height.expect("the body has a line height");
        label + ThemeSpace::RELATED + BAR_HEIGHT
    }

    pub fn new(
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        look: ProgressLook,
        idle: impl Fn(&Strings, &App) -> AnyElement + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&theme, |view, _, cx| {
            let theme = view.theme.read(cx).theme();
            if let Drawn::Track { track, .. } = &view.drawn {
                track.update(cx, |track, cx| track.set_theme(theme, cx));
            }
            cx.notify();
        })
        .detach();
        cx.observe(&strings, |view, _, cx| {
            if let (Drawn::Track { track, .. }, Some(step)) = (&view.drawn, &view.step) {
                let label = view.label(step, cx);
                track.update(cx, |track, cx| {
                    track.show(label, step.fill, FastValueArrival::Pushed, cx)
                });
            }
            cx.notify();
        })
        .detach();
        let drawn = match look {
            ProgressLook::Ring => {
                Drawn::Ring(cx.new(|cx| GpuiProgressRing::new(theme.clone(), cx)))
            }
            ProgressLook::Line => Self::tracked(TrackLook::Line, &theme, cx),
            ProgressLook::Inline => Self::tracked(TrackLook::Inline, &theme, cx),
            ProgressLook::Stage => Self::tracked(TrackLook::Stage, &theme, cx),
            ProgressLook::Note => Self::tracked(TrackLook::Note, &theme, cx),
        };
        let idle = Box::new(idle);
        Self { step: None, strings, theme, drawn, idle, following: None }
    }

    fn tracked(look: TrackLook, theme: &Entity<GpuiWindowTheme>, cx: &mut Context<Self>) -> Drawn {
        let theme = theme.read(cx).theme();
        let track = cx.new(|_| GpuiProgressTrack::new("step-progress-track", theme));
        Drawn::Track { look, track }
    }

    /// The line that says MusicBrainz is busy, for a place where a person waits for it.
    pub fn musicbrainz_busy(
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut App,
    ) -> Entity<Self> {
        let view = cx.new(|cx| {
            let idle = |_: &Strings, _: &App| div().into_any_element();
            Self::new(strings, theme, ProgressLook::Line, idle, cx)
        });
        view.update(cx, |view, cx| {
            view.show(Some(ProgressStep::musicbrainz_busy()), FastValueArrival::Current, cx)
        });
        view
    }

    /// The view of a call that tells no steps, which shows `title`.
    pub fn of_title(
        title: fn(&Strings) -> Cow<'static, str>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut App,
    ) -> Entity<Self> {
        let idle_theme = theme.clone();
        let idle = move |strings: &Strings, cx: &App| {
            GpuiSpinner::new(title(strings), idle_theme.read(cx).theme()).into_any_element()
        };
        cx.new(|cx| Self::new(strings, theme, ProgressLook::Stage, idle, cx))
    }

    /// The view of a call's `steps`, which shows `title` while no step runs.
    pub fn of_steps<S: SetupStep>(
        title: fn(&Strings) -> Cow<'static, str>,
        steps: &LatestSource<S>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut App,
    ) -> Entity<Self> {
        let view = Self::of_title(title, strings, theme, cx);
        Self::follow_steps(&view, steps, cx);
        view
    }

    /// The view of a call's `steps`, which shows `idle` while no step runs.
    pub fn following_steps<S: SetupStep>(
        idle: impl Fn(&Strings, &App) -> AnyElement + 'static,
        steps: &LatestSource<S>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut App,
    ) -> Entity<Self> {
        let view = cx.new(|cx| Self::new(strings, theme, ProgressLook::Stage, idle, cx));
        Self::follow_steps(&view, steps, cx);
        view
    }

    /// Show in `view` the step a call's `steps` say it is on.
    pub fn follow_steps<S: SetupStep>(view: &Entity<Self>, steps: &LatestSource<S>, cx: &mut App) {
        Self::follow(view, steps, |step: &S| ProgressStep::setup(step), cx);
    }

    /// Read the source's current step before layout and subscribe to its changes.
    pub fn follow<V: Clone + PartialEq + 'static>(
        view: &Entity<Self>,
        steps: &LatestSource<V>,
        step: impl Fn(&V) -> ProgressStep + Copy + 'static,
        cx: &mut App,
    ) {
        Self::follow_values(view, steps, move |value| value.map(step), cx);
    }

    /// Show `message` over a bar at the share `percents` has reached, which moves as a wait of
    /// no known length while it has none, and follow that share.
    pub fn follow_percent(
        view: &Entity<Self>,
        percents: &LatestSource<u32>,
        message: BridgeMessage,
        cx: &mut App,
    ) {
        let step = move |percent: Option<&u32>| {
            let fill = percent.map_or(ProgressFill::Indeterminate, |&percent| {
                ProgressFill::Counted(percent as f32 / 100.)
            });
            Some(ProgressStep { label: StepLabel::Message(message.clone()), fill })
        };
        Self::follow_values(view, percents, step, cx);
    }

    /// Show `message` over a bar at the share `share` reads from the source's value, which is
    /// empty until it has one, and follow that value.
    pub fn follow_share<V: Clone + PartialEq + 'static>(
        view: &Entity<Self>,
        values: &LatestSource<V>,
        message: BridgeMessage,
        share: fn(&V) -> f32,
        cx: &mut App,
    ) {
        let step = move |value: Option<&V>| {
            let fill =
                value.map_or(ProgressFill::Empty, |value| ProgressFill::Counted(share(value)));
            Some(ProgressStep { label: StepLabel::Message(message.clone()), fill })
        };
        Self::follow_values(view, values, step, cx);
    }

    /// Read the step of the source's current value before layout and subscribe to its changes,
    /// which also hears that there is none.
    pub fn follow_values<V: Clone + PartialEq + 'static>(
        view: &Entity<Self>,
        values: &LatestSource<V>,
        step: impl Fn(Option<&V>) -> Option<ProgressStep> + Clone + 'static,
        cx: &mut App,
    ) {
        let weak = view.downgrade();
        let pushed = step.clone();
        let (current, following) = values.follow(move |value, cx| {
            if let Some(view) = weak.upgrade() {
                view.update(cx, |view, cx| view.show(pushed(value), FastValueArrival::Pushed, cx));
            }
        });
        view.update(cx, |view, cx| {
            view.following = Some(Box::new(following));
            view.show(step(current.as_ref()), FastValueArrival::Current, cx);
        });
    }

    pub fn show(
        &mut self,
        step: Option<ProgressStep>,
        arrival: FastValueArrival,
        cx: &mut Context<Self>,
    ) {
        let words_changed =
            self.step.as_ref().map(|step| &step.label) != step.as_ref().map(|step| &step.label);
        let arrival = if words_changed { FastValueArrival::Current } else { arrival };
        match &self.drawn {
            Drawn::Ring(ring) => {
                let share = step.as_ref().and_then(|step| step.fill.fraction()).map(f64::from);
                ring.update(cx, |ring, cx| ring.show_step(share, arrival, cx));
            }
            // A note is the step's words alone.
            Drawn::Track { look: TrackLook::Note, .. } => {}
            Drawn::Track { track, .. } => {
                let (label, fill) = match &step {
                    Some(step) => (self.label(step, cx), step.fill),
                    None => ("".into(), ProgressFill::Empty),
                };
                track.update(cx, |track, cx| track.show(label, fill, arrival, cx));
            }
        }
        self.step = step;
        if words_changed {
            cx.notify();
        }
    }

    fn label(&self, step: &ProgressStep, cx: &App) -> SharedString {
        step.label.text(self.strings.read(cx)).into()
    }
}

impl Render for GpuiProgressContainer {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let content = match (&self.step, &self.drawn) {
            (None, _) => (self.idle)(self.strings.read(cx), cx),
            (Some(_), Drawn::Ring(ring)) => ring.clone().into_any_element(),
            (Some(step), Drawn::Track { look: TrackLook::Note, .. }) => GpuiThemeTextStyle::DETAIL
                .styled_div(true)
                .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                .child(shown_text(self.label(step, cx), cx))
                .into_any_element(),
            (Some(step), Drawn::Track { look: TrackLook::Inline, track }) => {
                let form = ProgressLineForm::Row;
                GpuiProgressLine { phase: self.label(step, cx), form }
                    .element(
                        track.clone().cached(StyleRefinement::default().w_full().h(BAR_HEIGHT)),
                        theme,
                        window,
                        cx,
                    )
                    .into_any_element()
            }
            (Some(step), Drawn::Track { track, .. }) => GpuiProgress::labelled(
                self.label(step, cx),
                track.clone().cached(StyleRefinement::default().w_full().h(BAR_HEIGHT)),
                theme,
                cx,
            )
            .w_full()
            .into_any_element(),
        };
        div()
            // A ring is as wide as itself; the other looks span their container.
            .when(!matches!(self.drawn, Drawn::Ring(_)), |line| line.w_full())
            .when(matches!(self.drawn, Drawn::Track { look: TrackLook::Stage, .. }), |stage| {
                stage.max_w(px(360.)).flex().flex_col().items_center()
            })
            .child(content)
    }
}
