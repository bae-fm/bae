use std::{any::Any, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::{percent_points, transfer_throughput, BridgeText, UploadQueueWaitText},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeSpace},
    BridgePausedBy, BridgeQueueWait, BridgeReleaseQueueRun, BridgeUploadQueueRun,
    BridgeUploadQueueWait,
};
use bae_gpui_bae_kit_store::{DownloadStore, LatestSource, OutboxStore};
use bae_gpui_bae_kit_views::{
    control::symbol,
    shot_elements::{labelled_image, shot_painted_text, shot_text},
    view_work_counter::ViewWorkCounter,
    TickingLabel,
};
use bae_gpui_services::output_store::OutputStore;
use gpui::{
    div, px, size, App, AppContext, Context, Entity, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, Role, SharedString, Size, StatefulInteractiveElement, Styled,
    Subscription, TextAlign, TextRun, Window,
};

use crate::{QueuePauseButton, QueuePausePlacement, QueuePauses, StorageBarLook, StorageQueueKind};

/// The side of the box a queue's arrow is centred in.
const GLYPH: Pixels = px(11.);

/// A transfer queue holding work, as core reads it.
#[derive(Clone, PartialEq)]
pub enum TransferQueue {
    Uploads(BridgeUploadQueueRun),
    Downloads(BridgeReleaseQueueRun),
    Outputs(BridgeReleaseQueueRun),
}

/// The value a queue's rate shows while nothing holds the queue back.
#[derive(PartialEq)]
enum Followed<'a> {
    /// How fast every file being sent goes together.
    Uploads,
    /// How fast the running pin downloads.
    Pin(&'a str),
    /// How far the running export has been written.
    Export(&'a str),
}

impl TransferQueue {
    pub(crate) fn kind(&self) -> StorageQueueKind {
        match self {
            Self::Uploads(_) => StorageQueueKind::Uploads,
            Self::Downloads(_) => StorageQueueKind::Downloads,
            Self::Outputs(_) => StorageQueueKind::Outputs,
        }
    }

    /// Whether the person paused the queue, which is when it offers Resume. An upload queue that
    /// sync's stop holds reads Paused and offers Pause.
    fn paused_by_person(&self) -> bool {
        match self {
            Self::Uploads(run) => {
                run.wait == Some(BridgeUploadQueueWait::Paused { by: BridgePausedBy::Person })
            }
            Self::Downloads(run) | Self::Outputs(run) => run.wait == Some(BridgeQueueWait::Paused),
        }
    }

    /// What holds the queue back, in words.
    fn hold(&self, look: &StorageBarLook, cx: &App) -> Option<SharedString> {
        let strings = look.strings.read(cx);
        match self {
            Self::Uploads(run) => {
                run.wait.as_ref().map(|wait| wait.text(strings, &look.time_zone).into())
            }
            Self::Downloads(run) | Self::Outputs(run) => {
                run.wait.map(|wait| wait.text(strings).into())
            }
        }
    }

    /// None while the queue is held, or runs a move to this computer, which reports no rate.
    fn followed(&self) -> Option<Followed<'_>> {
        match self {
            Self::Uploads(run) => run.wait.is_none().then_some(Followed::Uploads),
            Self::Downloads(run) if run.wait.is_none() => run.active.as_deref().map(Followed::Pin),
            Self::Outputs(run) if run.wait.is_none() => run.active.as_deref().map(Followed::Export),
            Self::Downloads(_) | Self::Outputs(_) => None,
        }
    }
}

/// The stores whose streams say how far and how fast the queues go.
#[derive(Clone)]
pub struct QueueStores {
    pub outbox: Entity<OutboxStore>,
    pub downloads: Entity<DownloadStore>,
    pub outputs: Entity<OutputStore>,
}

/// A transfer queue's arrow, then its rate, or how far its export has got, or in their place what
/// holds it back, and the button that pauses it. The rate is a label that follows its stream.
pub struct GpuiTransferQueueRate {
    queue: TransferQueue,
    stores: QueueStores,
    look: StorageBarLook,
    rate: Entity<TickingLabel>,
    /// Detaches the label from its stream when dropped.
    following: Option<Box<dyn Any>>,
    button: Entity<QueuePauseButton>,
    _observe: [Subscription; 2],
}

impl GpuiTransferQueueRate {
    pub fn new(
        queue: TransferQueue,
        stores: QueueStores,
        pauses: QueuePauses,
        look: StorageBarLook,
        cx: &mut Context<Self>,
    ) -> Self {
        let observe = [
            cx.observe(&look.strings, |row, _, cx| row.make_rate(cx)),
            cx.observe(&look.theme, |row, _, cx| row.make_rate(cx)),
        ];
        let button = cx.new(|cx| {
            QueuePauseButton::new(
                queue.kind(),
                queue.paused_by_person(),
                QueuePausePlacement::Footer,
                pauses,
                look.clone(),
                cx,
            )
        });
        let rate = rate_label(queue.kind(), &look, cx);
        let mut row =
            Self { queue, stores, look, rate, following: None, button, _observe: observe };
        row.follow(cx);
        row
    }

    /// Show the queue as it is now.
    pub fn show(&mut self, queue: TransferQueue, cx: &mut Context<Self>) {
        if self.queue == queue {
            return;
        }
        let follows_another = self.queue.followed() != queue.followed();
        self.queue = queue;
        if follows_another {
            self.follow(cx);
        }
        let paused = self.queue.paused_by_person();
        self.button.update(cx, |button, cx| button.show(paused, cx));
        cx.notify();
    }

    /// The room the row takes, which its parent caches it in.
    pub fn size(&self, window: &mut Window, cx: &mut App) -> Size<Pixels> {
        let style = GpuiThemeTextStyle::BODY;
        let words = match self.queue.hold(&self.look, cx) {
            Some(hold) => {
                let run = TextRun { len: hold.len(), font: style.font(), ..TextRun::default() };
                window.text_system().shape_line(hold, style.size, &[run], None).width().ceil()
            }
            None => self.rate.update(cx, |rate, _| rate.width(window)) + ThemeSpace::LINE * 2.,
        };
        size(
            GLYPH + words + GpuiThemeIcon::CHIP.symbol_size() + ThemeSpace::COMPACT * 2.,
            style.line_height.expect("body line height"),
        )
    }

    fn make_rate(&mut self, cx: &mut Context<Self>) {
        self.rate = rate_label(self.queue.kind(), &self.look, cx);
        self.follow(cx);
        cx.notify();
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        self.following = None;
        self.rate.update(cx, |rate, cx| rate.show(SharedString::default(), cx));
        let Some(followed) = self.queue.followed() else { return };
        let following = match followed {
            Followed::Uploads => follow(
                self.stores.outbox.read(cx).total_progress(),
                |total, strings| {
                    transfer_throughput(total.map(|total| total.throughput_bps), strings)
                },
                &self.rate,
                &self.look,
                cx,
            ),
            Followed::Pin(release) => follow(
                self.stores.downloads.read(cx).download_progress(release),
                |progress, strings| {
                    transfer_throughput(
                        progress.and_then(|progress| progress.throughput_bps),
                        strings,
                    )
                },
                &self.rate,
                &self.look,
                cx,
            ),
            Followed::Export(release) => follow(
                self.stores.outputs.read(cx).export_progress(release),
                |percent, strings| {
                    Some(percent_points(percent.map(|&percent| u64::from(percent)), strings))
                },
                &self.rate,
                &self.look,
                cx,
            ),
        };
        self.following = Some(following);
    }
}

/// Show each of the stream's values in `label` in the words `words` gives it, until the returned
/// guard drops.
fn follow<V: Clone + PartialEq + 'static>(
    source: LatestSource<V>,
    words: impl Fn(Option<&V>, &Strings) -> Option<String> + 'static,
    label: &Entity<TickingLabel>,
    look: &StorageBarLook,
    cx: &mut App,
) -> Box<dyn Any> {
    let strings = look.strings.clone();
    let shown = label.downgrade();
    let show = Rc::new(move |value: Option<&V>, cx: &mut App| {
        let text = words(value, strings.read(cx)).unwrap_or_default();
        drop(shown.update(cx, |label, cx| label.show(text.into(), cx)));
    });
    let pushed = show.clone();
    let (value, following) = source.follow(move |value, cx| pushed(value, cx));
    show(value.as_ref(), cx);
    Box::new(following)
}

/// A label wide enough for the widest text the queue's rate can show.
fn rate_label(
    queue: StorageQueueKind,
    look: &StorageBarLook,
    cx: &mut App,
) -> Entity<TickingLabel> {
    let strings = look.strings.read(cx);
    let widest: Vec<SharedString> = match queue {
        StorageQueueKind::Outputs => vec![percent_points(Some(100), strings).into()],
        StorageQueueKind::Uploads | StorageQueueKind::Downloads => {
            [999, 999_900, 999_900_000, 999_900_000_000, 999_900_000_000_000]
                .into_iter()
                .filter_map(|rate| transfer_throughput(Some(rate), strings))
                .map(Into::into)
                .collect()
        }
    };
    let align = if TextDirection::translated(strings).is_rtl() {
        TextAlign::Right
    } else {
        TextAlign::Left
    };
    let style = GpuiThemeTextStyle::BODY;
    let color = look.theme.read(cx).theme().color(GpuiThemeColor::TEXT_SECONDARY);
    let report_bug = look.report_bug.clone();
    cx.new(|_| {
        TickingLabel::new(
            SharedString::default(),
            style.tabular_font(),
            style.size,
            style.line_height.expect("body line height"),
            color.into(),
            align,
            move |bug| report_bug(bug),
        )
        .sized_by(widest)
    })
}

impl Render for GpuiTransferQueueRate {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.look.theme.read(cx).theme();
        let strings = self.look.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let accent = theme.accent();
        let secondary = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let (glyph_id, words_id, name, icon, color) = match self.queue.kind() {
            StorageQueueKind::Uploads => (
                "uploads-glyph",
                "uploads-rate",
                text!(strings, Localizable, "Uploads"),
                "arrow_upward.svg",
                accent,
            ),
            StorageQueueKind::Downloads => (
                "downloads-glyph",
                "downloads-rate",
                text!(strings, Localizable, "Downloads"),
                "arrow_downward.svg",
                accent,
            ),
            StorageQueueKind::Outputs => (
                "exports-glyph",
                "exports-rate",
                text!(strings, Localizable, "Exports"),
                "ios_share.svg",
                secondary,
            ),
        };
        let glyph = labelled_image(
            glyph_id,
            name.into(),
            symbol(icon, GpuiThemeIcon::SMALL.symbol_size(), color),
            cx,
        );
        let words = match self.queue.hold(&self.look, cx) {
            Some(hold) => GpuiThemeTextStyle::BODY
                .styled_div(true)
                .id(words_id)
                .role(Role::Label)
                .aria_value(hold.clone())
                .whitespace_nowrap()
                .child(shot_text(hold, cx)),
            None => {
                let rate = self.rate.read(cx).text().clone();
                div()
                    .id(words_id)
                    .role(Role::Label)
                    .aria_value(rate.clone())
                    .px(ThemeSpace::LINE)
                    .child(if rate.is_empty() {
                        self.rate.clone().into_any_element()
                    } else {
                        shot_painted_text(self.rate.clone(), rate, cx)
                    })
            }
        };
        direction
            .row(div())
            .size_full()
            .items_center()
            .gap(ThemeSpace::COMPACT)
            .text_color(secondary)
            .child(
                div().size(GLYPH).flex().flex_none().items_center().justify_center().child(glyph),
            )
            .child(words)
            .child(self.button.clone())
    }
}
