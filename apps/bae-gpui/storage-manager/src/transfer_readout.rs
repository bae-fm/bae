use std::{any::Any, rc::Rc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{
        transfer_throughput, BridgeText, MoveFileBytes, ShownBytesProgress, ShownFileSize,
        StorageActionWords, TransferBytes,
    },
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeDownloadKind, BridgeDownloadTransferProgress, BridgeMoveToThisDeviceProgress,
    BridgeReleaseStorageAction, BridgeReleaseUploadTransfer,
};
use bae_gpui_bae_kit_store::{FastValueArrival, LatestSource};
use bae_gpui_bae_kit_views::{
    shot_elements::shown_painted_text, view_work_counter::ViewWorkCounter, TickingLabel,
};
use bae_gpui_components::{GpuiProgressTrack, ProgressFill};
use gpui::{
    div, px, App, AppContext, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    StyleRefinement, Styled, TextAlign, Window,
};

/// The ways a release's files move, which the Storage Manager names wherever it shows one under
/// way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StorageTransferKind {
    /// Files going up to the cloud.
    Upload,
    /// Files coming down to stay on this computer.
    Pin,
    /// Files coming down into the person's folder, to make the release local.
    MoveToThisDevice,
}

impl From<BridgeDownloadKind> for StorageTransferKind {
    fn from(kind: BridgeDownloadKind) -> Self {
        match kind {
            BridgeDownloadKind::Pin => Self::Pin,
            BridgeDownloadKind::MoveToThisDevice => Self::MoveToThisDevice,
        }
    }
}

impl StorageTransferKind {
    /// What the transfer is doing, in words: the name of its bar.
    pub fn progress_name(self, strings: &Strings) -> SharedString {
        match self {
            Self::Upload => text!(strings, Localizable, "Uploading"),
            Self::Pin => text!(strings, Localizable, "Pinning"),
            Self::MoveToThisDevice => {
                BridgeReleaseStorageAction::MoveToThisDevice.transfer_label(strings)
            }
        }
        .into_owned()
        .into()
    }
}

/// The stream of a release's transfer, by the way its files move.
pub enum ReleaseTransferSource {
    Upload(LatestSource<BridgeReleaseUploadTransfer>),
    Pin(LatestSource<BridgeDownloadTransferProgress>),
    MoveToThisDevice(LatestSource<BridgeMoveToThisDeviceProgress>),
}

/// What a readout shows once its stream has named the release.
#[derive(Clone, Copy)]
pub struct TransferReading {
    pub bytes: ShownBytesProgress,
    pub detail: Option<TransferDetail>,
    pub fraction: f64,
}

/// What stands at the end of a readout's line.
#[derive(Clone, Copy)]
pub enum TransferDetail {
    /// How fast the transfer goes, in bytes per second.
    Rate(Option<u64>),
    /// The bytes of the file being downloaded into the person's folder.
    CurrentFile(ShownBytesProgress),
}

impl From<&BridgeReleaseUploadTransfer> for TransferReading {
    fn from(transfer: &BridgeReleaseUploadTransfer) -> Self {
        Self {
            bytes: transfer.bar.shown_bytes(),
            detail: Some(TransferDetail::Rate(Some(transfer.throughput_bps))),
            fraction: transfer.bar.fraction,
        }
    }
}

impl From<&BridgeDownloadTransferProgress> for TransferReading {
    fn from(progress: &BridgeDownloadTransferProgress) -> Self {
        Self {
            bytes: progress.shown_bytes(),
            detail: Some(TransferDetail::Rate(progress.throughput_bps)),
            fraction: progress.fraction,
        }
    }
}

impl From<&BridgeMoveToThisDeviceProgress> for TransferReading {
    fn from(progress: &BridgeMoveToThisDeviceProgress) -> Self {
        Self {
            bytes: progress.shown_bytes(),
            detail: progress.shown_file_bytes().map(TransferDetail::CurrentFile),
            fraction: progress.fraction,
        }
    }
}

/// The two labels over a readout's bar.
struct Labels {
    bytes: Entity<TickingLabel>,
    detail: Entity<TickingLabel>,
}

/// A release transfer's readout: the bytes it has of its size and how fast it goes (for a
/// release moving to this computer, the bytes of the file being downloaded) on one line, over a
/// bar of the same bytes, all from each new progress the stream hands it.
pub struct GpuiTransferReadout {
    kind: StorageTransferKind,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    /// Made again with each language and theme, which change what they can show.
    labels: Labels,
    bar: Entity<GpuiProgressTrack>,
    reading: Option<TransferReading>,
    bytes_words: SharedString,
    detail_words: SharedString,
    following: Option<Box<dyn Any>>,
    report_bug: Rc<dyn Fn(&str)>,
}

impl GpuiTransferReadout {
    pub fn new(
        kind: StorageTransferKind,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        report_bug: Rc<dyn Fn(&str)>,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&theme, |readout, _, cx| readout.restyle(cx)).detach();
        cx.observe(&strings, |readout, _, cx| readout.restyle(cx)).detach();
        let style = theme.read(cx).theme();
        let id = match kind {
            StorageTransferKind::Upload => "storage-upload-progress",
            StorageTransferKind::Pin => "storage-pin-progress",
            StorageTransferKind::MoveToThisDevice => "storage-move-progress",
        };
        let bar = cx.new(|cx| GpuiProgressTrack::new(id, style, cx));
        let labels = Self::labels(kind, &theme, &strings, &report_bug, cx);
        let mut readout = Self {
            kind,
            theme,
            strings,
            labels,
            bar,
            reading: None,
            bytes_words: SharedString::default(),
            detail_words: SharedString::default(),
            following: None,
            report_bug,
        };
        readout.show(None, FastValueArrival::Current, cx);
        readout
    }

    /// Show each value `source` hands the readout.
    pub fn follow(&mut self, source: &ReleaseTransferSource, cx: &mut Context<Self>) {
        match source {
            ReleaseTransferSource::Upload(source) => self.follow_values(source, cx),
            ReleaseTransferSource::Pin(source) => self.follow_values(source, cx),
            ReleaseTransferSource::MoveToThisDevice(source) => self.follow_values(source, cx),
        }
    }

    fn follow_values<V>(&mut self, source: &LatestSource<V>, cx: &mut Context<Self>)
    where
        V: Clone + PartialEq + 'static,
        TransferReading: for<'a> From<&'a V>,
    {
        self.following = None;
        let readout = cx.weak_entity();
        let (current, following) = source.follow(move |value, cx| {
            let reading = value.map(TransferReading::from);
            // A released readout is no longer on screen.
            readout.update_unless_released(cx, |readout, cx| {
                readout.show(reading, FastValueArrival::Pushed, cx)
            });
        });
        self.following = Some(Box::new(following));
        let reading = current.as_ref().map(TransferReading::from);
        self.show(reading, FastValueArrival::Current, cx);
    }

    /// Set the words at once and glide the bar to the reading's share.
    pub fn show(
        &mut self,
        reading: Option<TransferReading>,
        arrival: FastValueArrival,
        cx: &mut Context<Self>,
    ) {
        self.reading = reading;
        self.word(cx);
        let name = self.kind.progress_name(self.strings.read(cx));
        let fill = match reading {
            Some(reading) => ProgressFill::Counted(reading.fraction as f32),
            None => ProgressFill::Empty,
        };
        self.bar.update(cx, |bar, cx| bar.show(name, fill, arrival, cx));
    }

    fn word(&mut self, cx: &mut Context<Self>) {
        let strings = self.strings.read(cx);
        let bytes: SharedString =
            self.reading.map(|reading| reading.bytes.text(strings)).unwrap_or_default().into();
        let detail: SharedString = match self.reading.and_then(|reading| reading.detail) {
            Some(TransferDetail::Rate(rate)) => {
                transfer_throughput(rate, strings).unwrap_or_default()
            }
            Some(TransferDetail::CurrentFile(bytes)) => {
                text!(strings, Localizable, "Current file: %@", bytes.text(strings)).into_owned()
            }
            None => String::new(),
        }
        .into();
        if self.bytes_words != bytes || self.detail_words != detail {
            self.bytes_words = bytes.clone();
            self.detail_words = detail.clone();
            cx.notify();
        }
        self.labels.bytes.update(cx, |label, cx| label.show(bytes, cx));
        self.labels.detail.update(cx, |label, cx| label.show(detail, cx));
    }

    fn restyle(&mut self, cx: &mut Context<Self>) {
        let theme = self.theme.read(cx).theme();
        self.bar.update(cx, |bar, cx| bar.set_theme(theme, cx));
        self.labels = Self::labels(self.kind, &self.theme, &self.strings, &self.report_bug, cx);
        self.word(cx);
        cx.notify();
    }

    /// Labels as wide as the widest words each can show.
    fn labels(
        kind: StorageTransferKind,
        theme: &Entity<GpuiWindowTheme>,
        strings: &Entity<Strings>,
        report_bug: &Rc<dyn Fn(&str)>,
        cx: &mut Context<Self>,
    ) -> Labels {
        let strings = strings.read(cx);
        let widest_bytes = ShownBytesProgress {
            done: ShownFileSize::new(999_900_000),
            total: ShownFileSize::new(999_900_000),
        }
        .text(strings);
        let widest_detail = match kind {
            StorageTransferKind::MoveToThisDevice => {
                text!(strings, Localizable, "Current file: %@", widest_bytes.as_str()).into_owned()
            }
            StorageTransferKind::Upload | StorageTransferKind::Pin => {
                transfer_throughput(Some(999_900_000), strings).expect("a nonzero rate has words")
            }
        };
        let rtl = TextDirection::translated(strings).is_rtl();
        let (start, end) = if rtl {
            (TextAlign::Right, TextAlign::Left)
        } else {
            (TextAlign::Left, TextAlign::Right)
        };
        let mut label = |widest, align| detail_ticking_label(widest, align, theme, report_bug, cx);
        Labels { bytes: label(widest_bytes, start), detail: label(widest_detail, end) }
    }
}

/// A transfer row's ticking words, in the detail style and the secondary color, as wide as
/// `widest`.
pub(crate) fn detail_ticking_label(
    widest: String,
    align: TextAlign,
    theme: &Entity<GpuiWindowTheme>,
    report_bug: &Rc<dyn Fn(&str)>,
    cx: &mut App,
) -> Entity<TickingLabel> {
    let style = GpuiThemeTextStyle::DETAIL;
    let color = theme.read(cx).theme().color(GpuiThemeColor::TEXT_SECONDARY);
    let report_bug = report_bug.clone();
    cx.new(|_| {
        TickingLabel::new(
            widest.into(),
            style.tabular_font(),
            style.size,
            style.line_height.expect("detail line height"),
            color.into(),
            align,
            move |bug| report_bug(bug),
        )
    })
}

impl Render for GpuiTransferReadout {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let direction = TextDirection::translated(self.strings.read(cx));
        let line = direction
            .row(GpuiThemeTextStyle::DETAIL.styled_div(true))
            .justify_between()
            .gap(ThemeSpace::RELATED)
            .child(shown_painted_text(self.labels.bytes.clone(), self.bytes_words.clone(), cx))
            .child(shown_painted_text(self.labels.detail.clone(), self.detail_words.clone(), cx));
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(ThemeSpace::RELATED + ThemeSpace::LINE)
            .child(line)
            .child(self.bar.clone().cached(StyleRefinement::default().w_full().h(px(4.))))
    }
}
