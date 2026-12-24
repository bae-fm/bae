//! One transfer line of the Activity panel.

use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, UploadQueueWaitText},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeActivityLine, BridgePausedBy, BridgeUploadQueueWait,
};
use bae_gpui_bae_kit_services::SyncActivityStore;
use bae_gpui_bae_kit_store::{FastValueArrival, ValueFollowing};
use bae_gpui_bae_kit_views::{
    shot_elements::shot_text, view_work_counter::ViewWorkCounter, ButtonSize,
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
    Uploading,
    Pinning,
    MovingToThisDevice,
}

impl TransferLineKind {
    /// The lines in the order the panel lists them.
    pub(crate) const ALL: [Self; 4] =
        [Self::Syncing, Self::Uploading, Self::Pinning, Self::MovingToThisDevice];

    /// Whether the line has something to show: a sync pass running, or a batch with a release.
    pub(crate) fn shows(self, activity: &SyncActivityStore, cx: &App) -> bool {
        match self {
            Self::Syncing => *activity.syncing().read(cx),
            Self::Uploading => activity.uploads().read(cx).is_some(),
            Self::Pinning => activity.pins().read(cx).is_some(),
            Self::MovingToThisDevice => activity.moving_to_this_device().read(cx).is_some(),
        }
    }

    /// The line whose bar the stream fills. Syncing changes has no bytes to count.
    fn bar(self) -> Option<BridgeActivityLine> {
        match self {
            Self::Syncing => None,
            Self::Uploading => Some(BridgeActivityLine::Uploads),
            Self::Pinning => Some(BridgeActivityLine::Pins),
            Self::MovingToThisDevice => Some(BridgeActivityLine::MovingToThisDevice),
        }
    }

    /// The queue the line's button pauses. Pinning and moving to this computer share one.
    fn queue(self) -> Option<StorageQueueKind> {
        match self {
            Self::Syncing => None,
            Self::Uploading => Some(StorageQueueKind::Uploads),
            Self::Pinning | Self::MovingToThisDevice => Some(StorageQueueKind::Downloads),
        }
    }

    fn title(self, strings: &Strings) -> SharedString {
        match self.bar() {
            Some(line) => line.text(strings).into(),
            None => text!(strings, Core, "core.activity.syncing").into_owned().into(),
        }
    }
}

/// A line's words, at the end how many of its releases are done or what holds its queue back, then
/// the button that pauses the queue, and under them the bar of the batch's bytes.
///
/// The line is embedded uncached, and its button and bar cached side by side: GPUI renders every
/// view inside a cached view that it renders again, so a cached line would render its button with
/// each step of its bar.
pub struct GpuiTransferLine {
    kind: TransferLineKind,
    activity: SyncActivityStore,
    look: StorageBarLook,
    bar: Entity<GpuiProgressTrack>,
    following: Option<ValueFollowing<f64>>,
    button: Option<Entity<QueuePauseButton>>,
}

impl GpuiTransferLine {
    pub fn new(
        kind: TransferLineKind,
        activity: SyncActivityStore,
        pauses: QueuePauses,
        look: StorageBarLook,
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
        cx.observe(&look.time_zone, |_, _, cx| cx.notify()).detach();
        match kind {
            TransferLineKind::Syncing => {}
            TransferLineKind::Uploading => {
                cx.observe(activity.uploads(), |line, _, cx| line.show_value(cx)).detach();
            }
            TransferLineKind::Pinning => {
                cx.observe(activity.pins(), |line, _, cx| line.show_value(cx)).detach();
            }
            TransferLineKind::MovingToThisDevice => {
                cx.observe(activity.moving_to_this_device(), |line, _, cx| line.show_value(cx))
                    .detach();
            }
        }
        let bar =
            cx.new(|cx| GpuiProgressTrack::new("activity-bar", look.theme.read(cx).theme(), cx));
        let button = kind.queue().map(|queue| {
            cx.new(|cx| {
                QueuePauseButton::new(
                    queue,
                    false,
                    QueuePausePlacement::Activity,
                    pauses,
                    look.clone(),
                    cx,
                )
            })
        });
        let mut line = Self { kind, activity, look, bar, following: None, button };
        line.follow(cx);
        line.show_value(cx);
        line
    }

    /// Fill the bar with each share the stream pushes for this line, under the line's words.
    fn follow(&mut self, cx: &mut Context<Self>) {
        self.following = None;
        let label = self.kind.title(self.look.strings.read(cx));
        let Some(line) = self.kind.bar() else {
            self.bar.update(cx, |bar, cx| {
                bar.show(label, ProgressFill::Indeterminate, FastValueArrival::Current, cx)
            });
            return;
        };
        let bar = self.bar.downgrade();
        let pushed = label.clone();
        let (current, following) = self.activity.bar(line).follow(move |share, cx| {
            let fill = fill(share.copied());
            // A released line's bar is no longer on screen.
            drop(bar.update(cx, |bar, cx| {
                bar.show(pushed.clone(), fill, FastValueArrival::Pushed, cx)
            }));
        });
        self.following = Some(following);
        self.bar
            .update(cx, |bar, cx| bar.show(label, fill(current), FastValueArrival::Current, cx));
    }

    /// Show the line's value as core last said it.
    fn show_value(&mut self, cx: &mut Context<Self>) {
        let paused = match self.kind {
            TransferLineKind::Syncing => return,
            TransferLineKind::Uploading => {
                self.activity.uploads().read(cx).as_ref().is_some_and(|uploads| {
                    uploads.wait
                        == Some(BridgeUploadQueueWait::Paused { by: BridgePausedBy::Person })
                })
            }
            TransferLineKind::Pinning => {
                self.activity.pins().read(cx).as_ref().is_some_and(|pins| pins.paused)
            }
            TransferLineKind::MovingToThisDevice => self
                .activity
                .moving_to_this_device()
                .read(cx)
                .as_ref()
                .is_some_and(|moving| moving.paused),
        };
        if let Some(button) = &self.button {
            button.update(cx, |button, cx| button.show(paused, cx));
        }
        cx.notify();
    }

    /// What the queue waits on, or else how many of its releases are done.
    fn count(&self, cx: &App) -> Option<SharedString> {
        let strings = self.look.strings.read(cx);
        let count = match self.kind {
            TransferLineKind::Syncing => return None,
            TransferLineKind::Uploading => {
                let uploads = self.activity.uploads().read(cx).as_ref()?;
                match &uploads.wait {
                    Some(wait) => {
                        let zone = self.look.time_zone.read(cx).snapshot();
                        wait.text(strings, zone.as_ref())
                    }
                    None => uploads.batch.text(strings),
                }
            }
            TransferLineKind::Pinning => {
                let pins = self.activity.pins().read(cx).as_ref()?;
                pins.wait.map_or_else(|| pins.batch.text(strings), |wait| wait.text(strings))
            }
            TransferLineKind::MovingToThisDevice => {
                let moving = self.activity.moving_to_this_device().read(cx).as_ref()?;
                moving.wait.map_or_else(|| moving.batch.text(strings), |wait| wait.text(strings))
            }
        };
        Some(count.into())
    }
}

fn fill(share: Option<f64>) -> ProgressFill {
    share.map_or(ProgressFill::Empty, |share| ProgressFill::Counted(share as f32))
}

impl Render for GpuiTransferLine {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let strings = self.look.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let title = self.kind.title(strings);
        let figures = GpuiThemeTextStyle::BODY.tabular_font_for(strings.locales().translation());
        let secondary = self.look.theme.read(cx).theme().color(GpuiThemeColor::TEXT_SECONDARY);
        let count = self
            .count(cx)
            .map(|count| div().font(figures).text_color(secondary).child(shot_text(count, cx)));
        let button = self.button.clone().map(|button| {
            let style = StyleRefinement::default().flex_none().size(ButtonSize::Small.height());
            AnyView::from(button).cached(style)
        });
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
                direction
                    .row(div())
                    .items_center()
                    .gap(ThemeSpace::RELATED)
                    .child(div().flex_1().min_w_0().child(shot_text(title, cx)))
                    .child(
                        direction
                            .row(div())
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
