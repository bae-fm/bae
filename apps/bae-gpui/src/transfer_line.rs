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
    Syncing,
    /// A queue's line, with a bar of its batch's bytes and the button that pauses the queue.
    Queue(BridgeActivityLine),
    /// Downloading metadata, with a bar of its batch's people.
    Metadata,
}

impl TransferLineKind {
    /// The lines in the order the panel lists them.
    pub(crate) const ALL: [Self; 5] = [
        Self::Syncing,
        Self::Queue(BridgeActivityLine::Uploads),
        Self::Queue(BridgeActivityLine::Pins),
        Self::Queue(BridgeActivityLine::MovingToThisDevice),
        Self::Metadata,
    ];

    /// Whether the line has something to show: a sync pass running, a batch with a release, or
    /// people left to download.
    pub(crate) fn shows(self, activity: &SyncActivityStore, cx: &App) -> bool {
        match self {
            Self::Syncing => *activity.syncing().read(cx),
            Self::Queue(BridgeActivityLine::Uploads) => activity.uploads().read(cx).is_some(),
            Self::Queue(BridgeActivityLine::Pins) => activity.pins().read(cx).is_some(),
            Self::Queue(BridgeActivityLine::MovingToThisDevice) => {
                activity.moving_to_this_device().read(cx).is_some()
            }
            Self::Metadata => activity.metadata().read(cx).is_some(),
        }
    }

    fn title(self, strings: &Strings) -> SharedString {
        match self {
            Self::Syncing => text!(strings, Core, "core.activity.syncing").into_owned().into(),
            Self::Queue(line) => line.text(strings).into(),
            Self::Metadata => {
                text!(strings, Core, "core.activity.downloading_metadata").into_owned().into()
            }
        }
    }
}

/// What each kind of line has of its own.
enum LineParts {
    /// A sync pass has no bytes to count and no queue to pause.
    Syncing,
    /// Downloading metadata counts people and has no queue to pause.
    Metadata,
    Queue {
        line: BridgeActivityLine,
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
                show_syncing(&bar, title, cx);
                LineParts::Syncing
            }
            TransferLineKind::Metadata => {
                cx.observe(activity.metadata(), |line, _, cx| line.show_value(cx)).detach();
                LineParts::Metadata
            }
            TransferLineKind::Queue(line) => {
                let queue = match line {
                    BridgeActivityLine::Uploads => {
                        cx.observe(activity.uploads(), |line, _, cx| line.show_value(cx)).detach();
                        StorageQueueKind::Uploads
                    }
                    BridgeActivityLine::Pins => {
                        cx.observe(activity.pins(), |line, _, cx| line.show_value(cx)).detach();
                        StorageQueueKind::Downloads
                    }
                    // Pinning and moving to this computer are one queue.
                    BridgeActivityLine::MovingToThisDevice => {
                        cx.observe(activity.moving_to_this_device(), |line, _, cx| {
                            line.show_value(cx)
                        })
                        .detach();
                        StorageQueueKind::Downloads
                    }
                };
                let button = cx.new(|cx| {
                    QueuePauseButton::new(
                        queue,
                        false,
                        QueuePausePlacement::Activity,
                        pauses,
                        look.clone(),
                        cx,
                    )
                });
                let following = follow_bar(&activity, line, &bar, title, cx);
                LineParts::Queue { line, button, following }
            }
        };
        let mut line = Self { activity, look, time_zone, bar, parts };
        line.show_value(cx);
        line
    }

    fn kind(&self) -> TransferLineKind {
        match self.parts {
            LineParts::Syncing => TransferLineKind::Syncing,
            LineParts::Metadata => TransferLineKind::Metadata,
            LineParts::Queue { line, .. } => TransferLineKind::Queue(line),
        }
    }

    /// Name the bar as the line's words now do.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let title = self.kind().title(self.look.strings.read(cx));
        match &mut self.parts {
            LineParts::Syncing => show_syncing(&self.bar, title, cx),
            LineParts::Metadata => self.show_value(cx),
            LineParts::Queue { line, following, .. } => {
                *following = follow_bar(&self.activity, *line, &self.bar, title, cx);
            }
        }
    }

    /// Show the line's value as core last said it.
    fn show_value(&mut self, cx: &mut Context<Self>) {
        let (line, button) = match &self.parts {
            LineParts::Syncing => return,
            LineParts::Metadata => {
                self.show_share(cx);
                return;
            }
            LineParts::Queue { line, button, .. } => (line, button),
        };
        let paused = match line {
            BridgeActivityLine::Uploads => {
                self.activity.uploads().read(cx).as_ref().is_some_and(|uploads| uploads.paused)
            }
            BridgeActivityLine::Pins => {
                self.activity.pins().read(cx).as_ref().is_some_and(|pins| pins.paused)
            }
            BridgeActivityLine::MovingToThisDevice => self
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
        let line = match self.parts {
            LineParts::Syncing => return None,
            LineParts::Metadata => {
                let metadata = self.activity.metadata().read(cx).as_ref()?;
                let zone = self.time_zone.read(cx).snapshot();
                return Some(metadata.count_text(strings, zone.as_ref()).into());
            }
            LineParts::Queue { line, .. } => line,
        };
        let count = match line {
            BridgeActivityLine::Uploads => {
                let uploads = self.activity.uploads().read(cx).as_ref()?;
                match &uploads.wait {
                    Some(wait) => {
                        let zone = self.time_zone.read(cx).snapshot();
                        wait.text(strings, zone.as_ref())
                    }
                    None => uploads.batch.text(strings),
                }
            }
            BridgeActivityLine::Pins => {
                let pins = self.activity.pins().read(cx).as_ref()?;
                pins.wait.map_or_else(|| pins.batch.text(strings), |wait| wait.text(strings))
            }
            BridgeActivityLine::MovingToThisDevice => {
                let moving = self.activity.moving_to_this_device().read(cx).as_ref()?;
                moving.wait.map_or_else(|| moving.batch.text(strings), |wait| wait.text(strings))
            }
        };
        Some(count.into())
    }
}

/// Name `bar` with the line's words, and have it run without end.
fn show_syncing(bar: &Entity<GpuiProgressTrack>, title: SharedString, cx: &mut App) {
    bar.update(cx, |bar, cx| {
        bar.show(title, ProgressFill::Indeterminate, FastValueArrival::Current, cx)
    });
}

/// Fill `bar`, named `title`, with what the stream holds for `line` and then each share it pushes.
fn follow_bar(
    activity: &SyncActivityStore,
    line: BridgeActivityLine,
    bar: &Entity<GpuiProgressTrack>,
    title: SharedString,
    cx: &mut App,
) -> ValueFollowing<f64> {
    let weak = bar.downgrade();
    let pushed = title.clone();
    let (current, following) = activity.bar(line).follow(move |share, cx| {
        let fill = fill(share.copied());
        // A released line's bar is no longer on screen.
        weak.update_unless_released(cx, |bar, cx| {
            bar.show(pushed.clone(), fill, FastValueArrival::Pushed, cx)
        });
    });
    bar.update(cx, |bar, cx| bar.show(title, fill(current), FastValueArrival::Current, cx));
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
            LineParts::Syncing | LineParts::Metadata => None,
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
