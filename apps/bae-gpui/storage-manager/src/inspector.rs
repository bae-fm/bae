mod restore_file_sheet;
mod selected_file_details;

use std::{collections::HashMap, ops::Range, rc::Rc, time::SystemTime};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure},
    strings::Strings,
    text,
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeDownloadKind, BridgeDownloadOp, BridgeDownloadState, BridgeError, BridgeErrorCategory,
    BridgeOutputState, BridgeStorageInspectorFile, BridgeStorageInspectorTransfer,
    BridgeUnavailableOriginals, BridgeUploadStep, LibraryHome,
};
use bae_gpui_bae_kit::{diagnostics::AppBug, unless_released::UpdateUnlessReleased};
use bae_gpui_bae_kit_services::{SelectedFile, StorageInspector};
use bae_gpui_bae_kit_store::{DownloadStore, OutboxStore, RingShare, UnansweredCount};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, FailedReadNotice, GpuiDivider, NoticeLook, Presentations,
    WindowAction,
};
use bae_gpui_components::GpuiContentUnavailable;
use bae_gpui_services::{
    output_store::OutputStore,
    ui_store::{show_error, UiStore},
};
use gpui::{
    div, uniform_list, AnyElement, App, AppContext, Context, Entity, FocusHandle,
    InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render, ScrollStrategy,
    StyleRefinement, Styled, UniformListScrollHandle, Window,
};

use restore_file_sheet::RestoreFileSheet;
use selected_file_details::SelectedFileDetails;

use crate::{
    file_row::file_row_height, ExportPercentLabel, FailedTransfer, FailedTransferFocus, FilePlace,
    FileShares, GpuiFailedTransferRow, GpuiFileRow, GpuiOutputRow, GpuiTransferReadout,
    GpuiTransferSummary, OriginalNotice, ReleaseCommand, ReleaseTransferSource, ShowOriginal,
    StorageInspectorCommands, StorageTransferKind,
};

/// What the storage inspector reads, calls and draws with.
#[derive(Clone)]
pub struct StorageInspectorServices {
    home: Entity<LibraryHome>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    presentations: Entity<Presentations>,
    ui: Entity<UiStore>,
    unanswered: UnansweredCount,
    commands: StorageInspectorCommands,
    show_original: ShowOriginal,
    outbox: Entity<OutboxStore>,
    downloads: Entity<DownloadStore>,
    outputs: Entity<OutputStore>,
    clock: Rc<dyn Fn() -> SystemTime>,
    report_bug: Rc<dyn Fn(AppBug)>,
}

impl StorageInspectorServices {
    /// `home` is where the library is kept, which a failed move names,
    /// `presentations` is the window's stack, which the restore sheet and Details open over,
    /// `ui` its alert, which shows a command's failure, and `clock` the moment a queued entry's
    /// time is worded against.
    pub fn new(
        home: Entity<LibraryHome>,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        presentations: Entity<Presentations>,
        ui: Entity<UiStore>,
        unanswered: UnansweredCount,
        commands: StorageInspectorCommands,
        show_original: ShowOriginal,
        outbox: Entity<OutboxStore>,
        downloads: Entity<DownloadStore>,
        outputs: Entity<OutputStore>,
        clock: Rc<dyn Fn() -> SystemTime>,
        report_bug: Rc<dyn Fn(AppBug)>,
    ) -> Self {
        Self {
            home,
            theme,
            strings,
            presentations,
            ui,
            unanswered,
            commands,
            show_original,
            outbox,
            downloads,
            outputs,
            clock,
            report_bug,
        }
    }

    /// A readout of the transfer `source` hands on.
    fn readout(
        &self,
        kind: StorageTransferKind,
        source: &ReleaseTransferSource,
        cx: &mut App,
    ) -> Entity<GpuiTransferReadout> {
        let services = self.clone();
        cx.new(|cx| {
            let mut readout = GpuiTransferReadout::new(
                kind,
                services.theme,
                services.strings,
                services.report_bug,
                cx,
            );
            readout.follow(source, cx);
            readout
        })
    }
}

/// The controls of the transfer rows, which keep their focus from one draw to the next.
struct TransferFocus {
    original: FocusHandle,
    download: FailedTransferFocus,
    output_cancel: FocusHandle,
    output_details: FocusHandle,
    output_failure_cancel: FocusHandle,
    upload: FailedTransferFocus,
    moved: FailedTransferFocus,
}

/// What the pane keeps for the release it shows, all of which ends when it shows another.
struct ShownRelease {
    id: String,
    /// The rows of the files that have come into view, by file id.
    rows: HashMap<String, Entity<GpuiFileRow>>,
    download_readout: Option<(StorageTransferKind, Entity<GpuiTransferReadout>)>,
    upload_readout: Option<Entity<GpuiTransferReadout>>,
    export_percent: Option<Entity<ExportPercentLabel>>,
    /// What is open under the list, which takes its height from the list.
    below: Option<BelowList>,
    sheet: Option<Entity<RestoreFileSheet>>,
    scroll: UniformListScrollHandle,
}

impl ShownRelease {
    fn new(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            rows: HashMap::new(),
            download_readout: None,
            upload_readout: None,
            export_percent: None,
            below: None,
            sheet: None,
            scroll: UniformListScrollHandle::new(),
        }
    }
}

/// What is open under the file list.
#[derive(PartialEq)]
enum BelowList {
    /// The details of the file of this id.
    Details(String),
    /// Why the read of the selected file's details failed.
    Failure,
}

/// The selected release's transfers, its files and the details of the file selected among them.
/// Its reads end when it closes.
pub struct GpuiStorageInspector {
    inspector: Entity<StorageInspector>,
    services: StorageInspectorServices,
    shown: Option<ShownRelease>,
    details: Entity<SelectedFileDetails>,
    focus: TransferFocus,
}

impl GpuiStorageInspector {
    pub fn new(
        inspector: Entity<StorageInspector>,
        services: StorageInspectorServices,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_in(&inspector, window, |pane, _, window, cx| pane.show(window, cx)).detach();
        cx.observe(&services.home, |_, _, cx| cx.notify()).detach();
        cx.observe(&services.theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&services.strings, |_, _, cx| cx.notify()).detach();
        let details = cx.new(|cx| SelectedFileDetails::new(inspector.clone(), &services, cx));
        let mut pane = Self {
            inspector,
            services,
            shown: None,
            details,
            focus: TransferFocus {
                original: cx.focus_handle(),
                download: FailedTransferFocus::new(cx),
                output_cancel: cx.focus_handle(),
                output_details: cx.focus_handle(),
                output_failure_cancel: cx.focus_handle(),
                upload: FailedTransferFocus::new(cx),
                moved: FailedTransferFocus::new(cx),
            },
        };
        pane.show(window, cx);
        pane
    }

    /// Bring the rows, readouts and sheet to what the inspector reads now.
    fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        let release_id = self.inspector.read(cx).release_id().map(str::to_owned);
        if release_id.as_deref() != self.shown.as_ref().map(|shown| shown.id.as_str()) {
            let next = release_id.as_deref().map(ShownRelease::new);
            let old = std::mem::replace(&mut self.shown, next);
            if let Some(sheet) = old.and_then(|old| old.sheet) {
                sheet.update(cx, |sheet, cx| sheet.close(window, cx));
            }
        }
        let services = &self.services;
        let Some(shown) = &mut self.shown else { return };
        let inspector = self.inspector.read(cx);
        let Some(release) = inspector.release() else { return };
        let selected = inspector.file_id().map(str::to_owned);
        let waiting = inspector.waiting_file().is_some();
        // What opens under the list shrinks it, which can leave the selected row, and the keys
        // it has, out of view.
        let below = match inspector.file() {
            Some(file) => Some(BelowList::Details(file.id.clone())),
            None => inspector.file_failure().map(|_| BelowList::Failure),
        };
        if below != shown.below {
            if let Some(index) = inspector.file_position().filter(|_| below.is_some()) {
                shown.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
            }
            shown.below = below;
        }
        let mut files: HashMap<_, _> = release
            .files
            .iter()
            .filter(|file| shown.rows.contains_key(&file.id))
            .map(|file| (file.id.clone(), file.clone()))
            .collect();
        let downloading = release.transfers.iter().find_map(|transfer| match transfer {
            BridgeStorageInspectorTransfer::Download {
                operation: BridgeDownloadOp { kind, state: BridgeDownloadState::Active, .. },
                summary: Some(_),
            } => Some(StorageTransferKind::from(*kind)),
            _ => None,
        });
        let uncounted = release.transfers.iter().any(|transfer| {
            matches!(
                transfer,
                BridgeStorageInspectorTransfer::Download { operation, summary: None }
                    if matches!(
                        operation.state,
                        BridgeDownloadState::Queued | BridgeDownloadState::Active
                    )
            )
        });
        let exporting = release.transfers.iter().any(|transfer| {
            matches!(
                transfer,
                BridgeStorageInspectorTransfer::Output { operation }
                    if operation.state == BridgeOutputState::Active
            )
        });
        let uploading = release.transfers.iter().any(|transfer| {
            matches!(
                transfer,
                BridgeStorageInspectorTransfer::Upload { upload, .. }
                    if upload.step == BridgeUploadStep::Sending
            )
        });

        shown.rows.retain(|id, row| match files.remove(id) {
            Some(file) => {
                let selected = selected.as_ref() == Some(id);
                row.update(cx, |row, cx| row.show(file, selected, cx));
                true
            }
            None => false,
        });
        match downloading {
            Some(kind) => {
                if shown.download_readout.as_ref().is_none_or(|(shown, _)| *shown != kind) {
                    let downloads = services.downloads.read(cx);
                    let source = match kind {
                        StorageTransferKind::MoveToThisDevice => {
                            ReleaseTransferSource::MoveToThisDevice(
                                downloads.move_to_this_device_progress(&shown.id),
                            )
                        }
                        StorageTransferKind::Pin | StorageTransferKind::Upload => {
                            ReleaseTransferSource::Pin(downloads.download_progress(&shown.id))
                        }
                    };
                    shown.download_readout = Some((kind, services.readout(kind, &source, cx)));
                }
            }
            None => shown.download_readout = None,
        }
        if !uploading {
            shown.upload_readout = None;
        } else if shown.upload_readout.is_none() {
            let source = services.outbox.read(cx).upload_progress(&shown.id);
            let source = ReleaseTransferSource::Upload(source);
            shown.upload_readout = Some(services.readout(StorageTransferKind::Upload, &source, cx));
        }
        if !exporting {
            shown.export_percent = None;
        } else if shown.export_percent.is_none() {
            let source = services.outputs.read(cx).export_progress(&shown.id);
            let services = services.clone();
            shown.export_percent = Some(cx.new(|cx| {
                ExportPercentLabel::new(
                    &source,
                    services.theme,
                    services.strings,
                    services.report_bug,
                    cx,
                )
            }));
        }
        if !waiting {
            if let Some(sheet) = shown.sheet.take() {
                sheet.update(cx, |sheet, cx| sheet.close(window, cx));
            }
        }
        if uncounted {
            self.report_uncounted(window, cx);
        }
    }

    /// Core counts the files of each download that waits its turn or runs, so one without counts
    /// is a bug.
    fn report_uncounted(&self, window: &Window, cx: &mut Context<Self>) {
        let bug = "A download that waits its turn or runs has no file counts";
        (self.services.report_bug)(bug.into());
        let error = BridgeError::diagnostic(BridgeErrorCategory::Internal, bug.to_owned());
        let window = window.window_handle().window_id();
        show_error(&self.services.ui, &self.services.strings, window, &error, None, cx);
    }

    fn restore(&mut self, missing: &str, window: &mut Window, cx: &mut Context<Self>) {
        let Some(shown) = &mut self.shown else { return };
        if shown.sheet.as_ref().is_some_and(|sheet| sheet.read(cx).is_presented(cx)) {
            return;
        }
        let (inspector, services) = (self.inspector.clone(), self.services.clone());
        let missing = missing.to_owned();
        let sheet = cx.new(|cx| RestoreFileSheet::new(missing, &inspector, services, cx));
        RestoreFileSheet::present(&sheet, window, cx);
        shown.sheet = Some(sheet);
    }

    /// The press that sends `command` about the release `release_id`, and shows its failure in
    /// the window.
    fn send(&self, command: &ReleaseCommand, release_id: &str) -> WindowAction {
        let services = self.services.clone();
        let (command, release_id) = (command.clone(), release_id.to_owned());
        Rc::new(move |window, cx| {
            let call = command(release_id.clone(), cx);
            let mut sent = services.unanswered.command();
            let (ui, strings) = (services.ui.clone(), services.strings.clone());
            let window = window.window_handle().window_id();
            // The command goes on after the pane closes.
            cx.spawn(async move |cx| {
                if let Err(error) = sent.run(call).await {
                    cx.update(|cx| show_error(&ui, &strings, window, &error, None, cx));
                }
                drop(sent);
            })
            .detach();
        })
    }

    fn transfer(
        &self,
        shown: &ShownRelease,
        transfer: &BridgeStorageInspectorTransfer,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.services.theme.read(cx).theme();
        let commands = &self.services.commands;
        match transfer {
            BridgeStorageInspectorTransfer::Download { operation, summary } => {
                let cancel = self.send(&commands.cancel_download, &operation.release_id);
                match (&operation.state, summary) {
                    (BridgeDownloadState::Failed { error }, _) => {
                        let failed = FailedTransfer::Download {
                            operation: operation.clone(),
                            error: error.clone(),
                            retry: self.send(&commands.retry_download, &operation.release_id),
                        };
                        self.failed(failed, &self.focus.download, cancel, window, cx)
                    }
                    (BridgeDownloadState::Waiting { original }, _) => {
                        let waiting = FailedTransfer::PinWaiting {
                            operation: operation.clone(),
                            original: original.clone(),
                            retry: self.send(&commands.retry_download, &operation.release_id),
                        };
                        self.failed(waiting, &self.focus.download, cancel, window, cx)
                    }
                    (_, Some(summary)) => GpuiTransferSummary {
                        id: "storage-cancel-download".into(),
                        counts: summary.clone(),
                        readout: shown
                            .download_readout
                            .as_ref()
                            .map(|(_, readout)| readout.clone().into_any_element()),
                        cancel_focus: self.focus.download.cancel.clone(),
                        on_cancel: cancel,
                    }
                    .element(theme, self.services.strings.read(cx), window, cx)
                    .into_any_element(),
                    // `show` reports this.
                    (_, None) => div().into_any_element(),
                }
            }
            BridgeStorageInspectorTransfer::Output { operation } => GpuiOutputRow {
                op: operation,
                now: (self.services.clock)(),
                percent: shown.export_percent.clone(),
                cancel_focus: self.focus.output_cancel.clone(),
                details_focus: self.focus.output_details.clone(),
                failure_cancel_focus: self.focus.output_failure_cancel.clone(),
                on_cancel: self.send(&commands.cancel_output, &operation.release_id),
                presentations: self.services.presentations.clone(),
            }
            .element(theme, &self.services.strings, window, cx)
            .into_any_element(),
            BridgeStorageInspectorTransfer::Upload { release, upload } => {
                let cancel = self.send(&commands.cancel_release_transition, &release.id);
                let waiting = self.inspector.read(cx).waiting_file().map(str::to_owned);
                let Some(missing) = waiting else {
                    return GpuiTransferSummary {
                        id: "storage-cancel-upload".into(),
                        counts: upload.summary.clone(),
                        readout: shown.upload_readout.clone().map(IntoElement::into_any_element),
                        cancel_focus: self.focus.upload.cancel.clone(),
                        on_cancel: cancel,
                    }
                    .element(theme, self.services.strings.read(cx), window, cx)
                    .into_any_element();
                };
                let pane = cx.weak_entity();
                let name = missing.clone();
                let restore: WindowAction = Rc::new(move |window, cx| {
                    // A released pane is no longer on screen.
                    pane.update_unless_released(cx, |pane, cx| pane.restore(&name, window, cx));
                });
                let waiting =
                    FailedTransfer::UploadWaiting { release: release.clone(), missing, restore };
                self.failed(waiting, &self.focus.upload, cancel, window, cx)
            }
            BridgeStorageInspectorTransfer::MoveFailed { release, failure } => {
                let cancel = self.send(&commands.cancel_release_transition, &release.id);
                let failed = FailedTransfer::MoveFailed {
                    release: release.clone(),
                    failure: failure.clone(),
                };
                self.failed(failed, &self.focus.moved, cancel, window, cx)
            }
        }
    }

    /// What is wrong with the originals of the release `release_id`, which this computer keeps.
    fn originals(
        &self,
        release_id: &str,
        originals: &BridgeUnavailableOriginals,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        let theme = self.services.theme.read(cx).theme();
        let strings = self.services.strings.read(cx);
        let show = self.services.show_original.clone();
        let (release, file) = (release_id.to_owned(), originals.file_name.clone());
        let notice = OriginalNotice {
            id: "storage-original",
            originals,
            focus: &self.focus.original,
            on_show: Rc::new(move |window, cx| show(release.clone(), file.clone(), window, cx)),
        };
        div()
            .w_full()
            .flex_none()
            .child(
                div()
                    .px(ThemeSpace::EDGE)
                    .py(ThemeSpace::RELATED)
                    .child(notice.notice(NoticeLook::Quiet, strings).element(theme, strings, cx)),
            )
            .child(GpuiDivider::horizontal().element(theme, window))
            .into_any_element()
    }

    /// Why the release's read failed, in place of its transfers and files.
    fn release_failure(
        &self,
        error: DisplayError,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.services.theme.read(cx).theme();
        let inspector = self.inspector.clone();
        let notice = FailedReadNotice {
            id: "storage-release-failed",
            error,
            retry: Rc::new(move |_, cx| {
                inspector.update(cx, |inspector, cx| inspector.retry_release(cx));
            }),
        };
        let services = &self.services;
        notice.centered_element(&services.presentations, &services.strings, theme, window, cx)
    }

    /// The row of the transfer that stopped.
    fn failed(
        &self,
        transfer: FailedTransfer,
        focus: &FailedTransferFocus,
        on_cancel: WindowAction,
        window: &Window,
        cx: &App,
    ) -> AnyElement {
        GpuiFailedTransferRow {
            transfer,
            focus: focus.clone(),
            home: self.services.home.clone(),
            on_cancel,
            presentations: self.services.presentations.clone(),
        }
        .element(self.services.theme.read(cx).theme(), &self.services.strings, window, cx)
        .into_any_element()
    }

    /// Gives a new row's ring the stream of the file it follows.
    fn shares(&self) -> FileShares {
        let (outbox, downloads) = (self.services.outbox.clone(), self.services.downloads.clone());
        Rc::new(move |place, ring, cx| {
            let source = match place {
                FilePlace::Sending { file_id } => outbox.read(cx).file_share(file_id),
                FilePlace::Downloading { kind: BridgeDownloadKind::Pin, file_id } => {
                    downloads.read(cx).file_share(file_id)
                }
                FilePlace::Downloading { kind: BridgeDownloadKind::MoveToThisDevice, file_id } => {
                    downloads.read(cx).move_file_shares().source(file_id.as_str())
                }
                FilePlace::Stored
                | FilePlace::Stopped(_)
                | FilePlace::QueuedUpload
                | FilePlace::QueuedDownload(_) => return,
            };
            ring.update(cx, |ring, cx| {
                ring.show(RingShare::Followed { source, turns_without_share: false }, cx)
            });
        })
    }

    /// The row of `file`, which the list shows at `position`, made when the list first needs it.
    fn row(
        &mut self,
        position: usize,
        file: BridgeStorageInspectorFile,
        selected: bool,
        cx: &mut Context<Self>,
    ) -> Option<Entity<GpuiFileRow>> {
        let shares = self.shares();
        let (theme, strings) = (self.services.theme.clone(), self.services.strings.clone());
        let home = self.services.home.clone();
        let inspector = self.inspector.clone();
        let rows = &mut self.shown.as_mut()?.rows;
        let row = rows.entry(file.id.clone()).or_insert_with(|| {
            let pressed = SelectedFile { id: file.id.clone(), position };
            let press = move |_: &mut Window, cx: &mut App| {
                inspector
                    .update(cx, |inspector, cx| inspector.select_file(Some(pressed.clone()), cx));
            };
            cx.new(|cx| GpuiFileRow::new(file, selected, home, theme, strings, shares, press, cx))
        });
        Some(row.clone())
    }

    fn file_rows(
        &mut self,
        range: Range<usize>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let inspector = self.inspector.read(cx);
        let Some(release) = inspector.release() else { return Vec::new() };
        let selected = inspector.file_id().map(str::to_owned);
        let files = release.files[range.clone()].to_vec();
        range
            .zip(files)
            .filter_map(|(position, file)| {
                let selected = selected.as_ref() == Some(&file.id);
                let row = self.row(position, file, selected, cx)?;
                let style = StyleRefinement::default().w_full().h(file_row_height());
                Some(row.cached(style).into_any_element())
            })
            .collect()
    }

    /// The up and down arrows select the file before or after the selected one, and give its row
    /// the keys.
    fn step(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let down = match event.keystroke.key.as_str() {
            "down" => true,
            "up" => false,
            _ => return,
        };
        let inspector = self.inspector.clone();
        let Some(index) = inspector.update(cx, |inspector, cx| inspector.step_file(down, cx))
        else {
            return;
        };
        let Some(release) = inspector.read(cx).release() else { return };
        let file = release.files[index].clone();
        let Some(row) = self.row(index, file, true, cx) else { return };
        let Some(shown) = &self.shown else { return };
        shown.scroll.scroll_to_item(index, ScrollStrategy::Nearest);
        let focus = row.read(cx).focus().clone();
        window.focus(&focus, cx);
        cx.stop_propagation();
    }
}

impl Render for GpuiStorageInspector {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.services.theme.read(cx).theme();
        let pane = div()
            .id("storage-inspector")
            .debug_selector(|| "storage-inspector".into())
            .size_full()
            .flex()
            .flex_col();
        if self.inspector.read(cx).has_no_release() {
            let strings = self.services.strings.read(cx);
            let title = text!(strings, Localizable, "Select a release").into_owned().into();
            let empty = GpuiContentUnavailable { title, description: None, actions: Vec::new() };
            return pane.child(empty.element(theme, cx));
        }
        if let Some(error) = self.inspector.read(cx).release_failure() {
            let error = error.display_error(self.services.strings.read(cx));
            return pane.children(error.map(|error| self.release_failure(error, window, cx)));
        }
        // The release's read is local; nothing shows while core owes the first answer about a
        // selection, or the answer that follows a failed read.
        let Some(release) = self.inspector.read(cx).release() else { return pane };
        let Some(shown) = &self.shown else { return pane };
        let transfers = release.transfers.clone();
        let originals = release
            .unavailable
            .as_ref()
            .map(|originals| self.originals(&release.release_id, originals, window, cx));
        let (has_files, count) = (release.has_files, release.files.len());
        let transfers: Vec<_> =
            transfers.iter().map(|transfer| self.transfer(shown, transfer, window, cx)).collect();
        let files = if has_files {
            div()
                .flex_1()
                .min_h_0()
                .pt(ThemeSpace::INLINE)
                .on_key_down(cx.listener(Self::step))
                .child(
                    uniform_list("storage-inspector-files", count, cx.processor(Self::file_rows))
                        .track_scroll(&shown.scroll)
                        .size_full(),
                )
                .into_any_element()
        } else {
            let strings = self.services.strings.read(cx);
            let title = text!(strings, Localizable, "No files").into_owned().into();
            let empty = GpuiContentUnavailable { title, description: None, actions: Vec::new() };
            div().flex_1().min_h_0().child(empty.element(theme, cx)).into_any_element()
        };
        pane.children(originals).children(transfers).child(files).child(self.details.clone())
    }
}
