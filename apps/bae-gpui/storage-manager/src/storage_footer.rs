use bae_gpui_bae_kit::{
    bridge_words::{BridgeText, FactList, LocalizedFailure, ShownFileSize},
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, ThemeSpace},
    BridgeError,
};
use bae_gpui_bae_kit_services::{DeviceTimeZone, StorageQueues};
use bae_gpui_bae_kit_views::{
    shot_elements::shot_text, view_work_counter::ViewWorkCounter, GpuiErrorLine,
};
use gpui::{
    div, AnyElement, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement,
    Render, Role, SharedString, StatefulInteractiveElement, Styled, Subscription, Window,
};

use crate::{GpuiTransferQueueRate, QueuePauses, QueueStores, StorageBarLook, TransferQueue};

/// How many releases the Storage Manager lists and how big their files are together.
#[derive(Clone, Copy, PartialEq)]
pub struct StorageSummary {
    pub releases: usize,
    pub total_size: u64,
}

/// The footer under the Storage Manager's list: the count of the releases and their size, then a
/// row for each transfer queue holding work.
pub struct GpuiStorageFooter {
    /// None until the list's count answers.
    summary: Option<Result<StorageSummary, BridgeError>>,
    queues: Entity<StorageQueues>,
    rows: [Option<Entity<GpuiTransferQueueRate>>; 3],
    stores: QueueStores,
    pauses: QueuePauses,
    look: StorageBarLook,
    /// The device's zone, which the queues' rows word a retry's time in.
    time_zone: Entity<DeviceTimeZone>,
    _observe: [Subscription; 4],
}

impl GpuiStorageFooter {
    pub fn new(
        summary: Option<Result<StorageSummary, BridgeError>>,
        queues: Entity<StorageQueues>,
        stores: QueueStores,
        pauses: QueuePauses,
        look: StorageBarLook,
        time_zone: Entity<DeviceTimeZone>,
        cx: &mut Context<Self>,
    ) -> Self {
        let observe = [
            cx.observe(&queues, |footer, _, cx| footer.follow_queues(cx)),
            cx.observe(&look.strings, |_, _, cx| cx.notify()),
            cx.observe(&look.theme, |_, _, cx| cx.notify()),
            // A queue's words, whose width the footer gives their room, can follow the zone.
            cx.observe(&time_zone, |_, _, cx| cx.notify()),
        ];
        let mut footer = Self {
            summary,
            queues,
            rows: Default::default(),
            stores,
            pauses,
            look,
            time_zone,
            _observe: observe,
        };
        footer.follow_queues(cx);
        footer
    }

    /// Show the list's count and total size, or why its read failed.
    pub fn show_summary(
        &mut self,
        summary: Option<Result<StorageSummary, BridgeError>>,
        cx: &mut Context<Self>,
    ) {
        if self.summary != summary {
            self.summary = summary;
            cx.notify();
        }
    }

    /// Give each queue holding work its row. A changed queue redraws its own row alone.
    fn follow_queues(&mut self, cx: &mut Context<Self>) {
        let queues = self.queues.read(cx);
        let shown = [
            queues.uploads.clone().map(TransferQueue::Uploads),
            queues.downloads.clone().map(TransferQueue::Downloads),
            queues.outputs.clone().map(TransferQueue::Outputs),
        ];
        for (row, queue) in self.rows.iter_mut().zip(shown) {
            match (row.as_ref(), queue) {
                (Some(row), Some(queue)) => row.update(cx, |row, cx| row.show(queue, cx)),
                (None, Some(queue)) => {
                    let (stores, pauses, look) =
                        (self.stores.clone(), self.pauses.clone(), self.look.clone());
                    let zone = self.time_zone.clone();
                    *row = Some(cx.new(|cx| {
                        GpuiTransferQueueRate::new(queue, stores, pauses, look, zone, cx)
                    }));
                    cx.notify();
                }
                (Some(_), None) => {
                    *row = None;
                    cx.notify();
                }
                (None, None) => {}
            }
        }
    }

    fn summary_line(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let strings = self.look.strings.read(cx);
        let theme = self.look.theme.read(cx).theme();
        match self.summary.as_ref()? {
            Ok(summary) => {
                let count = i64::try_from(summary.releases).expect("a list's rows fit in i64");
                let releases = text!(strings, Localizable, "%lld releases", count);
                let total = (summary.total_size > 0).then(|| {
                    let size = ShownFileSize::new(summary.total_size).text(strings);
                    text!(strings, Localizable, "Total: %@", size)
                });
                let line: SharedString =
                    FactList::joined([Some(releases.as_ref()), total.as_deref()], strings).into();
                Some(
                    div()
                        .id("storage-summary")
                        .role(Role::Label)
                        .aria_value(line.clone())
                        .truncate()
                        .child(shot_text(line, cx))
                        .into_any_element(),
                )
            }
            Err(error) => {
                let line = error.localized_line(strings)?;
                Some(
                    GpuiErrorLine::element("storage-summary-error", line, theme, cx)
                        .into_any_element(),
                )
            }
        }
    }
}

impl Render for GpuiStorageFooter {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let summary = self.summary_line(cx);
        let theme = self.look.theme.read(cx).theme();
        let direction = TextDirection::translated(self.look.strings.read(cx));
        let rows: Vec<_> = self
            .rows
            .iter()
            .flatten()
            .map(|row| GpuiTransferQueueRate::row(row, window, cx))
            .collect();
        direction
            .row(GpuiThemeTextStyle::BODY.styled_div(true))
            .w_full()
            .flex_none()
            .items_center()
            .gap(ThemeSpace::GROUP)
            .px(ThemeSpace::EDGE)
            .py(ThemeSpace::RELATED)
            .border_t_1()
            .border_color(theme.color(GpuiThemeColor::HAIRLINE))
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(div().flex_1().min_w_0().children(summary))
            .children(rows)
    }
}
