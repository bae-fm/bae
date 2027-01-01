//! One transfer line of the Activity panel.

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, MetadataActivityText, UploadQueueWaitText},
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeActivityLine,
};
use bae_gpui_bae_kit_services::{DeviceTimeZone, SyncActivityStore};
use bae_gpui_bae_kit_store::{FastValueArrival, ValueFollowing};
use bae_gpui_bae_kit_views::{
    shot_elements::shown_text, view_work_counter::ViewWorkCounter, ButtonSize,
};
use bae_gpui_components::{GpuiProgressTrack, ProgressFill};
use bae_gpui_storage_manager::{
    QueuePauseButton, QueuePausePlacement, QueuePauses, StorageBarLook, StorageQueueKind,
};
use gpui::{
    div, AnyView, App, AppContext, Context, Entity, IntoElement, ParentElement, Render,
    SharedString, StyleRefinement, Styled, Window,
};

/// Which of the panel's lines a [`GpuiTransferLine`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferLineKind {
    /// Syncing changes, with a bar of what sync has moved, which moves while nothing counts it.
    Syncing,
    /// A queue's line, with a bar of its batch's bytes and the button that pauses the queue.
    Queue(TransferQueueLine),
    /// Downloading metadata, with a bar of its batch's people.
    Metadata,
}

/// A line of the panel that has a queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransferQueueLine {
    Uploads,
    Pins,
    MovingToThisDevice,
}

impl TransferQueueLine {
    /// The line as the stream of the Activity bars keys it.
    pub fn line(self) -> BridgeActivityLine {
        match self {
            Self::Uploads => BridgeActivityLine::Uploads,
            Self::Pins => BridgeActivityLine::Pins,
            Self::MovingToThisDevice => BridgeActivityLine::MovingToThisDevice,
        }
    }
}

impl TransferLineKind {
    /// The lines in the order the panel lists them.
    pub(crate) const ALL: [Self; 5] = [
        Self::Syncing,
        Self::Queue(TransferQueueLine::Uploads),
        Self::Queue(TransferQueueLine::Pins),
        Self::Queue(TransferQueueLine::MovingToThisDevice),
        Self::Metadata,
    ];

    /// Whether the line has something to show: sync moving, a batch with a release, or
    /// people left to download.
    pub(crate) fn shows(self, activity: &SyncActivityStore, cx: &App) -> bool {
        match self {
            Self::Syncing => *activity.syncing().read(cx),
            Self::Queue(TransferQueueLine::Uploads) => activity.uploads().read(cx).is_some(),
            Self::Queue(TransferQueueLine::Pins) => activity.pins().read(cx).is_some(),
            Self::Queue(TransferQueueLine::MovingToThisDevice) => {
                activity.moving_to_this_device().read(cx).is_some()
            }
            Self::Metadata => activity.metadata().read(cx).is_some(),
        }
    }

    fn title(self, strings: &Strings) -> SharedString {
        match self {
            Self::Syncing => text!(strings, Core, "core.activity.syncing").into_owned().into(),
            Self::Queue(queue) => queue.line().text(strings).into(),
            Self::Metadata => {
                text!(strings, Core, "core.activity.downloading_metadata").into_owned().into()
            }
        }
    }
}

/// What each kind of line has of its own.
enum LineParts {
    /// Syncing changes counts nothing done and has no queue to pause.
    Syncing {
        /// Fills the bar with each share the stream pushes for the line.
        following: ValueFollowing<f64>,
    },
    /// Downloading metadata counts people and has no queue to pause.
    Metadata,
    Queue {
        queue: TransferQueueLine,
        button: Entity<QueuePauseButton>,
        /// Fills the bar with each share the stream pushes for the line.
        following: ValueFollowing<f64>,
    },
}

/// A line's words, at the end how many of its releases or people are done or what holds it back,
/// then the button that pauses its queue, and under them the bar of the batch's share done.
///
/// The line is embedded uncached, and its button and bar cached side by side: GPUI renders every
/// view inside a cached view that it renders again, so a cached line would render its button with
/// each step of its bar.
pub struct GpuiTransferLine {
    activity: SyncActivityStore,
    look: StorageBarLook,
    time_zone: Entity<DeviceTimeZone>,
    bar: Entity<GpuiProgressTrack>,
    parts: LineParts,
}

impl GpuiTransferLine {
    pub fn new(
        kind: TransferLineKind,
        activity: SyncActivityStore,
        pauses: QueuePauses,
        look: StorageBarLook,
        time_zone: Entity<DeviceTimeZone>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&look.strings, |line, _, cx| {
            line.follow(cx);
            cx.notify();
        })
        .detach();
        cx.observe(&look.theme, |line, theme, cx| {
            let theme = theme.read(cx).theme();
            line.bar.update(cx, |bar, cx| bar.set_theme(theme, cx));
            cx.notify();
        })
        .detach();
        // A retry's time is worded in the device's zone.
        cx.observe(&time_zone, |_, _, cx| cx.notify()).detach();
        let bar = cx.new(|cx| GpuiProgressTrack::new("activity-bar", look.theme.read(cx).theme()));
        let title = kind.title(look.strings.read(cx));
        let parts = match kind {
            TransferLineKind::Syncing => {
                // A failed read of the line's bar empties it.
                cx.observe(activity.failures(), |line, _, cx| line.follow(cx)).detach();
                LineParts::Syncing { following: follow_syncing(&activity, &bar, title, cx) }
            }
            TransferLineKind::Metadata => {
                cx.observe(activity.metadata(), |line, _, cx| line.show_value(cx)).detach();
                LineParts::Metadata
            }
            TransferLineKind::Queue(queue) => {
                let paused_queue = match queue {
                    TransferQueueLine::Uploads => {
                        cx.observe(activity.uploads(), |line, _, cx| line.show_value(cx)).detach();
                        StorageQueueKind::Uploads
                    }
                    TransferQueueLine::Pins => {
                        cx.observe(activity.pins(), |line, _, cx| line.show_value(cx)).detach();
                        StorageQueueKind::Downloads
                    }
                    // Pinning and moving to this computer are one queue.
                    TransferQueueLine::MovingToThisDevice => {
                        cx.observe(activity.moving_to_this_device(), |line, _, cx| {
                            line.show_value(cx)
                        })
                        .detach();
                        StorageQueueKind::Downloads
                    }
                };
                let button = cx.new(|cx| {
                    QueuePauseButton::new(
                        paused_queue,
                        false,
                        QueuePausePlacement::Activity,
                        pauses,
                        look.clone(),
                        cx,
                    )
                });
                let following = follow_bar(&activity, queue.line(), &bar, title, cx);
                LineParts::Queue { queue, button, following }
            }
        };
        let mut line = Self { activity, look, time_zone, bar, parts };
        line.show_value(cx);
        line
    }

    fn kind(&self) -> TransferLineKind {
        match self.parts {
            LineParts::Syncing { .. } => TransferLineKind::Syncing,
            LineParts::Metadata => TransferLineKind::Metadata,
            LineParts::Queue { queue, .. } => TransferLineKind::Queue(queue),
        }
    }

    /// Name the bar as the line's words now do.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let title = self.kind().title(self.look.strings.read(cx));
        match &mut self.parts {
            LineParts::Syncing { following } => {
                *following = follow_syncing(&self.activity, &self.bar, title, cx);
            }
            LineParts::Metadata => self.show_value(cx),
            LineParts::Queue { queue, following, .. } => {
                *following = follow_bar(&self.activity, queue.line(), &self.bar, title, cx);
            }
        }
    }

    /// Show the line's value as core last said it.
    fn show_value(&mut self, cx: &mut Context<Self>) {
        let (queue, button) = match &self.parts {
            LineParts::Syncing { .. } => return,
            LineParts::Metadata => {
                self.show_share(cx);
                return;
            }
            LineParts::Queue { queue, button, .. } => (queue, button),
        };
        let paused = match queue {
            TransferQueueLine::Uploads => {
                self.activity.uploads().read(cx).as_ref().is_some_and(|uploads| uploads.paused)
            }
            TransferQueueLine::Pins => {
                self.activity.pins().read(cx).as_ref().is_some_and(|pins| pins.paused)
            }
            TransferQueueLine::MovingToThisDevice => self
                .activity
                .moving_to_this_device()
                .read(cx)
                .as_ref()
                .is_some_and(|moving| moving.paused),
        };
        button.update(cx, |button, cx| button.show(paused, cx));
        cx.notify();
    }

    /// Fill the bar with the share of the batch's people done.
    fn show_share(&mut self, cx: &mut Context<Self>) {
        if let Some(share) =
            self.activity.metadata().read(cx).as_ref().map(|line| line.share as f32)
        {
            let title = TransferLineKind::Metadata.title(self.look.strings.read(cx));
            self.bar.update(cx, |bar, cx| {
                bar.show(title, ProgressFill::Counted(share), FastValueArrival::Current, cx)
            });
        }
        cx.notify();
    }

    /// What the line waits on, or else how many of its releases or people are done.
    fn count(&self, cx: &App) -> Option<SharedString> {
        let strings = self.look.strings.read(cx);
        let queue = match self.parts {
            LineParts::Syncing { .. } => return None,
            LineParts::Metadata => {
                let metadata = self.activity.metadata().read(cx).as_ref()?;
                let zone = self.time_zone.read(cx).snapshot();
                return Some(metadata.count_text(strings, zone.as_ref()).into());
            }
            LineParts::Queue { queue, .. } => queue,
        };
        let count = match queue {
            TransferQueueLine::Uploads => {
                let uploads = self.activity.uploads().read(cx).as_ref()?;
                match &uploads.wait {
                    Some(wait) => {
                        let zone = self.time_zone.read(cx).snapshot();
                        wait.text(strings, zone.as_ref())
                    }
                    None => uploads.batch.text(strings),
                }
            }
            TransferQueueLine::Pins => {
                let pins = self.activity.pins().read(cx).as_ref()?;
                pins.wait
                    .as_ref()
                    .map_or_else(|| pins.batch.text(strings), |wait| wait.text(strings))
            }
            TransferQueueLine::MovingToThisDevice => {
                let moving = self.activity.moving_to_this_device().read(cx).as_ref()?;
                moving
                    .wait
                    .as_ref()
                    .map_or_else(|| moving.batch.text(strings), |wait| wait.text(strings))
            }
        };
        Some(count.into())
    }
}

/// Fill `bar`, named `title`, with what the stream holds for Syncing changes and then each share
/// it pushes. With no share the bar moves, as nothing counts what sync moves, unless its read
/// failed: then it is empty, as a queue's bar is.
fn follow_syncing(
    activity: &SyncActivityStore,
    bar: &Entity<GpuiProgressTrack>,
    title: SharedString,
    cx: &mut App,
) -> ValueFollowing<f64> {
    let store = activity.clone();
    let syncing_fill = move |share: Option<f64>, cx: &App| match share {
        None if !store.syncing_bar_failed(cx) => ProgressFill::Indeterminate,
        share => fill(share),
    };
    follow_filled(activity, BridgeActivityLine::SyncingChanges, bar, title, syncing_fill, cx)
}

/// Fill `bar`, named `title`, with what the stream holds for a queue's `line` and then each share
/// it pushes.
fn follow_bar(
    activity: &SyncActivityStore,
    line: BridgeActivityLine,
    bar: &Entity<GpuiProgressTrack>,
    title: SharedString,
    cx: &mut App,
) -> ValueFollowing<f64> {
    follow_filled(activity, line, bar, title, |share, _| fill(share), cx)
}

/// Fill `bar`, named `title`, as `fill` shows what the stream holds for `line` and then each value
/// it pushes.
fn follow_filled(
    activity: &SyncActivityStore,
    line: BridgeActivityLine,
    bar: &Entity<GpuiProgressTrack>,
    title: SharedString,
    fill: impl Fn(Option<f64>, &App) -> ProgressFill + Clone + 'static,
    cx: &mut App,
) -> ValueFollowing<f64> {
    let weak = bar.downgrade();
    let pushed = title.clone();
    let pushed_fill = fill.clone();
    let (current, following) = activity.bar(line).follow(move |share, cx| {
        let fill = pushed_fill(share.copied(), cx);
        // A released line's bar is no longer on screen.
        weak.update_unless_released(cx, |bar, cx| {
            bar.show(pushed.clone(), fill, FastValueArrival::Pushed, cx)
        });
    });
    let current = fill(current, cx);
    bar.update(cx, |bar, cx| bar.show(title, current, FastValueArrival::Current, cx));
    following
}

fn fill(share: Option<f64>) -> ProgressFill {
    share.map_or(ProgressFill::Empty, |share| ProgressFill::Counted(share as f32))
}

impl Render for GpuiTransferLine {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let strings = self.look.strings.read(cx);
        let title = self.kind().title(strings);
        let figures = GpuiThemeTextStyle::BODY.tabular_font_for(strings.locales().translation());
        let secondary = self.look.theme.read(cx).theme().color(GpuiThemeColor::TEXT_SECONDARY);
        let count = self
            .count(cx)
            .map(|count| div().font(figures).text_color(secondary).child(shown_text(count, cx)));
        let button = match &self.parts {
            LineParts::Syncing { .. } | LineParts::Metadata => None,
            LineParts::Queue { button, .. } => {
                let style = StyleRefinement::default().flex_none().size(ButtonSize::Small.height());
                Some(AnyView::from(button.clone()).cached(style))
            }
        };
        let bar = StyleRefinement::default().flex_none().w_full().h(ThemeSpace::INLINE);
        let primary = self.look.theme.read(cx).theme().color(GpuiThemeColor::TEXT_PRIMARY);
        GpuiThemeTextStyle::BODY
            .styled_div(true)
            .w_full()
            .text_color(primary)
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED)
            .pt(ThemeSpace::GROUP)
            .pb(ThemeSpace::GROUP + ThemeSpace::INLINE)
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(ThemeSpace::RELATED)
                    .child(div().flex_1().min_w_0().child(shown_text(title, cx)))
                    .child(
                        div()
                            .flex()
                            .flex_none()
                            .items_center()
                            .gap(ThemeSpace::COMPACT)
                            .children(count)
                            .children(button),
                    ),
            )
            .child(AnyView::from(self.bar.clone()).cached(bar))
    }
}
