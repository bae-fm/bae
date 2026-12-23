mod restore_file_sheet;

use std::{collections::HashMap, ops::Range, rc::Rc, time::SystemTime};

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeDownloadKind, BridgeDownloadOp, BridgeDownloadState, BridgeOutputState,
    BridgeStorageInspectorTransfer,
};
use bae_gpui_bae_kit_services::StorageInspector;
use bae_gpui_bae_kit_store::{DownloadStore, OutboxStore, UnansweredCount};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, GpuiDivider, Presentations, WindowAction,
};
use bae_gpui_components::GpuiContentUnavailable;
use bae_gpui_services::{
    output_store::OutputStore,
    ui_store::{show_error, UiStore},
};
use gpui::{
    div, prelude::FluentBuilder, uniform_list, AnyElement, App, AppContext, Context, Entity,
    FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, ParentElement, Render,
    ScrollStrategy, StyleRefinement, Styled, UniformListScrollHandle, Window,
};

use restore_file_sheet::RestoreFileSheet;

use crate::{
    failed_transfer_row::absence, file_row::file_row_height, ExportPercentLabel, FailedTransfer,
    FailedTransferFocus, FilePlace, FileShares, GpuiFailedTransferRow, GpuiFileDetails,
    GpuiFileRow, GpuiTransferReadout, GpuiTransferSummary, OutputRow, ReleaseCommand,
    ReleaseTransferSource, StorageInspectorCommands, StorageTransferKind,
};

/// What the storage inspector reads, calls and draws with.
#[derive(Clone)]
pub struct StorageInspectorServices {
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    presentations: Entity<Presentations>,
    ui: Entity<UiStore>,
    unanswered: UnansweredCount,
    commands: StorageInspectorCommands,
    outbox: Entity<OutboxStore>,
    downloads: Entity<DownloadStore>,
    outputs: Entity<OutputStore>,
    clock: Rc<dyn Fn() -> SystemTime>,
    report_bug: Rc<dyn Fn(&str)>,
}

impl StorageInspectorServices {
    /// `presentations` is the window's stack, which the restore sheet and Details open over,
    /// `ui` its alert, which shows a command's failure, and `clock` the moment a queued entry's
    /// time is worded against.
    pub fn new(
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        presentations: Entity<Presentations>,
        ui: Entity<UiStore>,
        unanswered: UnansweredCount,
        commands: StorageInspectorCommands,
        outbox: Entity<OutboxStore>,
        downloads: Entity<DownloadStore>,
        outputs: Entity<OutputStore>,
        clock: Rc<dyn Fn() -> SystemTime>,
        report_bug: Rc<dyn Fn(&str)>,
    ) -> Self {
        Self {
            theme,
            strings,
            presentations,
            ui,
            unanswered,
            commands,
            outbox,
            downloads,
            outputs,
            clock,
            report_bug,
        }
    }
}

/// The controls of the transfer rows, which keep their focus from one draw to the next.
struct TransferFocus {
    download: FailedTransferFocus,
    output: FocusHandle,
    upload: FailedTransferFocus,
    moved: FailedTransferFocus,
}

/// The selected release's transfers, its files and the details of the file selected among them.
/// Its reads end when it closes.
pub struct GpuiStorageInspector {
    inspector: Entity<StorageInspector>,
    services: StorageInspectorServices,
    /// The release the rows, readouts and sheet were made for.
    release_id: Option<String>,
    /// The rows of the files that have come into view, by file id.
    rows: HashMap<String, Entity<GpuiFileRow>>,
    download_readout: Option<(StorageTransferKind, Entity<GpuiTransferReadout>)>,
    upload_readout: Option<Entity<GpuiTransferReadout>>,
    export_percent: Option<Entity<ExportPercentLabel>>,
    sheet: Option<Entity<RestoreFileSheet>>,
    scroll: UniformListScrollHandle,
    /// The file whose row takes the keys once the list shows it.
    focus_file: Option<String>,
    focus: TransferFocus,
    close_details: FocusHandle,
}

impl GpuiStorageInspector {
    pub fn new(
        inspector: Entity<StorageInspector>,
        services: StorageInspectorServices,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe_in(&inspector, window, |pane, _, window, cx| pane.show(window, cx)).detach();
        cx.observe(&services.theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&services.strings, |_, _, cx| cx.notify()).detach();
        let mut pane = Self {
            inspector,
            services,
            release_id: None,
            rows: HashMap::new(),
            download_readout: None,
            upload_readout: None,
            export_percent: None,
            sheet: None,
            scroll: UniformListScrollHandle::new(),
            focus_file: None,
            focus: TransferFocus {
                download: FailedTransferFocus::new(cx),
                output: cx.focus_handle(),
                upload: FailedTransferFocus::new(cx),
                moved: FailedTransferFocus::new(cx),
            },
            close_details: cx.focus_handle(),
        };
        pane.show(window, cx);
        pane
    }

    /// The row of the file `file`, once the list has shown it.
    pub fn file_row(&self, file: &str) -> Option<&Entity<GpuiFileRow>> {
        self.rows.get(file)
    }

    /// Bring the rows, readouts and sheet to what the inspector reads now.
    fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        cx.notify();
        let inspector = self.inspector.read(cx);
        let release_id = inspector.release_id().map(str::to_owned);
        if release_id != self.release_id {
            self.release_id = release_id;
            self.rows.clear();
            self.download_readout = None;
            self.upload_readout = None;
            self.export_percent = None;
            self.focus_file = None;
            self.scroll = UniformListScrollHandle::new();
            self.close_sheet(window, cx);
        }
        let Some(release_id) = self.release_id.clone() else { return };
        let inspector = self.inspector.read(cx);
        let Some(release) = inspector.release() else { return };
        let selected = inspector.file_id().map(str::to_owned);
        let mut files: HashMap<_, _> = release
            .files
            .iter()
            .filter(|file| self.rows.contains_key(&file.id))
            .map(|file| (file.id.clone(), file.clone()))
            .collect();
        let downloading = release.transfers.iter().find_map(|transfer| match transfer {
            BridgeStorageInspectorTransfer::Download {
                operation: BridgeDownloadOp { kind, state: BridgeDownloadState::Active, .. },
                summary: Some(_),
            } => Some(match kind {
                BridgeDownloadKind::Pin => StorageTransferKind::Pin,
                BridgeDownloadKind::MoveToThisDevice => StorageTransferKind::MoveToThisDevice,
            }),
            _ => None,
        });
        let exporting = release.transfers.iter().any(|transfer| {
            matches!(
                transfer,
                BridgeStorageInspectorTransfer::Output { operation }
                    if operation.state == BridgeOutputState::Active
            )
        });
        let upload = release.transfers.iter().find_map(|transfer| match transfer {
            BridgeStorageInspectorTransfer::Upload { upload, .. } => Some(upload),
            _ => None,
        });
        let uploading =
            upload.is_some_and(|upload| upload.missing.is_none() && upload.progress.uploading > 0);
        let waiting = upload.is_some_and(|upload| upload.missing.is_some());

        self.rows.retain(|id, row| match files.remove(id) {
            Some(file) => {
                let selected = selected.as_ref() == Some(id);
                row.update(cx, |row, cx| row.show(file, selected, cx));
                true
            }
            None => false,
        });
        match downloading {
            Some(kind) => {
                if self.download_readout.as_ref().is_none_or(|(shown, _)| *shown != kind) {
                    let downloads = self.services.downloads.read(cx);
                    let source = match kind {
                        StorageTransferKind::MoveToThisDevice => {
                            ReleaseTransferSource::MoveToThisDevice(
                                downloads.move_to_this_device_progress(&release_id),
                            )
                        }
                        StorageTransferKind::Pin | StorageTransferKind::Upload => {
                            ReleaseTransferSource::Pin(downloads.download_progress(&release_id))
                        }
                    };
                    self.download_readout = Some((kind, self.readout(kind, &source, cx)));
                }
            }
            None => self.download_readout = None,
        }
        if !uploading {
            self.upload_readout = None;
        } else if self.upload_readout.is_none() {
            let source = self.services.outbox.read(cx).upload_progress(&release_id);
            let source = ReleaseTransferSource::Upload(source);
            self.upload_readout = Some(self.readout(StorageTransferKind::Upload, &source, cx));
        }
        if !exporting {
            self.export_percent = None;
        } else if self.export_percent.is_none() {
            let source = self.services.outputs.read(cx).export_progress(&release_id);
            let services = self.services.clone();
            self.export_percent = Some(cx.new(|cx| {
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
            self.close_sheet(window, cx);
        }
    }

    fn readout(
        &self,
        kind: StorageTransferKind,
        source: &ReleaseTransferSource,
        cx: &mut Context<Self>,
    ) -> Entity<GpuiTransferReadout> {
        let services = self.services.clone();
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

    fn close_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(sheet) = self.sheet.take() {
            sheet.update(cx, |sheet, cx| sheet.close(window, cx));
        }
    }

    fn restore(&mut self, missing: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.sheet.as_ref().is_some_and(|sheet| sheet.read(cx).is_presented(cx)) {
            return;
        }
        let services = self.services.clone();
        let heading = absence(missing, services.strings.read(cx));
        let sheet = cx.new(|cx| RestoreFileSheet::new(heading, services, cx));
        RestoreFileSheet::present(&sheet, window, cx);
        self.sheet = Some(sheet);
    }

    /// The press that sends `command` about the release `release_id`, and shows its failure in
    /// the window.
    fn send(&self, command: &ReleaseCommand, release_id: &str) -> WindowAction {
        let services = self.services.clone();
        let (command, release_id) = (command.clone(), release_id.to_owned());
        Rc::new(move |window, cx| {
            let call = command(release_id.clone());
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
        transfer: &BridgeStorageInspectorTransfer,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = self.services.theme.read(cx).theme();
        let commands = &self.services.commands;
        let presentations = self.services.presentations.clone();
        match transfer {
            BridgeStorageInspectorTransfer::Download { operation, summary: Some(summary) } => {
                GpuiTransferSummary {
                    id: "storage-cancel-download".into(),
                    counts: summary.clone(),
                    readout: self
                        .download_readout
                        .as_ref()
                        .map(|(_, readout)| readout.clone().into_any_element()),
                    cancel_focus: self.focus.download.cancel.clone(),
                    on_cancel: self.send(&commands.cancel_download, &operation.release_id),
                }
                .element(theme, self.services.strings.read(cx), window, cx)
                .into_any_element()
            }
            BridgeStorageInspectorTransfer::Download { operation, summary: None } => {
                GpuiFailedTransferRow {
                    transfer: FailedTransfer::Download(operation.clone()),
                    focus: self.focus.download.clone(),
                    on_cancel: self.send(&commands.cancel_download, &operation.release_id),
                    on_action: self.send(&commands.retry_download, &operation.release_id),
                    presentations,
                }
                .element(theme, &self.services.strings, window, cx)
                .into_any_element()
            }
            BridgeStorageInspectorTransfer::Output { operation } => {
                let row = OutputRow {
                    op: operation,
                    now: (self.services.clock)(),
                    percent: self.export_percent.clone(),
                    cancel_focus: self.focus.output.clone(),
                    on_cancel: self.send(&commands.cancel_output, &operation.release_id),
                }
                .element(theme, self.services.strings.read(cx), cx);
                div()
                    .w_full()
                    .child(row)
                    .child(GpuiDivider::horizontal().element(theme, window))
                    .into_any_element()
            }
            BridgeStorageInspectorTransfer::Upload { release, upload } => {
                let cancel = self.send(&commands.cancel_release_transition, &release.id);
                let Some(missing) = upload.missing.clone() else {
                    return GpuiTransferSummary {
                        id: "storage-cancel-upload".into(),
                        counts: upload.summary.clone(),
                        readout: self.upload_readout.clone().map(IntoElement::into_any_element),
                        cancel_focus: self.focus.upload.cancel.clone(),
                        on_cancel: cancel,
                    }
                    .element(theme, self.services.strings.read(cx), window, cx)
                    .into_any_element();
                };
                let pane = cx.weak_entity();
                let name = missing.clone();
                GpuiFailedTransferRow {
                    transfer: FailedTransfer::UploadWaiting {
                        title: release.title.clone(),
                        file_count: release.file_count,
                        total_size: release.total_size,
                        missing,
                    },
                    focus: self.focus.upload.clone(),
                    on_cancel: cancel,
                    on_action: Rc::new(move |window, cx| {
                        // A released pane is no longer on screen.
                        drop(pane.update(cx, |pane, cx| pane.restore(&name, window, cx)));
                    }),
                    presentations,
                }
                .element(theme, &self.services.strings, window, cx)
                .into_any_element()
            }
            BridgeStorageInspectorTransfer::MoveFailed { release, changed, detail } => {
                let cancel = self.send(&commands.cancel_release_transition, &release.id);
                GpuiFailedTransferRow {
                    transfer: FailedTransfer::MoveFailed {
                        title: release.title.clone(),
                        file_count: release.file_count,
                        total_size: release.total_size,
                        changed: changed.clone(),
                        detail: detail.clone(),
                    },
                    focus: self.focus.moved.clone(),
                    on_cancel: cancel.clone(),
                    on_action: cancel,
                    presentations,
                }
                .element(theme, &self.services.strings, window, cx)
                .into_any_element()
            }
        }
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
            ring.update(cx, |ring, cx| ring.follow(&source, cx));
        })
    }

    fn file_rows(
        &mut self,
        range: Range<usize>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let inspector = self.inspector.read(cx);
        let Some(release) = inspector.release() else { return Vec::new() };
        let selected = inspector.file_id().map(str::to_owned);
        let new: Vec<_> = release.files[range.clone()]
            .iter()
            .filter(|file| !self.rows.contains_key(&file.id))
            .cloned()
            .collect();
        let shown: Vec<_> = release.files[range].iter().map(|file| file.id.clone()).collect();
        for file in new {
            let id = file.id.clone();
            let selected = selected.as_ref() == Some(&id);
            let shares = self.shares();
            let (theme, strings) = (self.services.theme.clone(), self.services.strings.clone());
            let inspector = self.inspector.clone();
            let pressed = id.clone();
            let press = move |_: &mut Window, cx: &mut App| {
                inspector
                    .update(cx, |inspector, cx| inspector.select_file(Some(pressed.clone()), cx));
            };
            let row =
                cx.new(|cx| GpuiFileRow::new(file, selected, theme, strings, shares, press, cx));
            self.rows.insert(id, row);
        }
        shown
            .into_iter()
            .map(|id| {
                let row = &self.rows[&id];
                if self.focus_file.as_ref() == Some(&id) {
                    self.focus_file = None;
                    let focus = row.read(cx).focus().clone();
                    window.defer(cx, move |window, cx| window.focus(&focus, cx));
                }
                let style = StyleRefinement::default().w_full().h(file_row_height());
                row.clone().cached(style).into_any_element()
            })
            .collect()
    }

    /// The up and down arrows select the file before or after the selected one.
    fn step(&mut self, event: &KeyDownEvent, _: &mut Window, cx: &mut Context<Self>) {
        if event.keystroke.modifiers.modified() {
            return;
        }
        let down = match event.keystroke.key.as_str() {
            "down" => true,
            "up" => false,
            _ => return,
        };
        let inspector = self.inspector.read(cx);
        let Some(release) = inspector.release() else { return };
        let selected =
            inspector.file_id().and_then(|id| release.files.iter().position(|file| file.id == id));
        let next = match selected {
            Some(index) if down => index + 1,
            Some(index) => index.saturating_sub(1),
            None => 0,
        };
        let Some(file) = release.files.get(next.min(release.files.len().saturating_sub(1))) else {
            return;
        };
        let id = file.id.clone();
        self.scroll.scroll_to_item(next, ScrollStrategy::Nearest);
        self.focus_file = Some(id.clone());
        self.inspector.update(cx, |inspector, cx| inspector.select_file(Some(id), cx));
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
        let inspector = self.inspector.read(cx);
        if inspector.release_id().is_none() {
            let strings = self.services.strings.read(cx);
            let title = text!(strings, Localizable, "Select a release").into_owned().into();
            let empty = GpuiContentUnavailable { title, description: None, actions: Vec::new() };
            return pane.child(empty.element(theme, cx));
        }
        // The release's read is local; nothing shows until it answers.
        let Some(release) = inspector.release() else { return pane };
        let transfers = release.transfers.clone();
        let (has_files, count) = (release.has_files, release.files.len());
        let file = inspector.file().cloned();
        let transfers: Vec<_> =
            transfers.iter().map(|transfer| self.transfer(transfer, window, cx)).collect();
        let files = if has_files {
            div()
                .flex_1()
                .min_h_0()
                .pt(ThemeSpace::INLINE)
                .on_key_down(cx.listener(Self::step))
                .child(
                    uniform_list("storage-inspector-files", count, cx.processor(Self::file_rows))
                        .track_scroll(&self.scroll)
                        .size_full(),
                )
                .into_any_element()
        } else {
            let strings = self.services.strings.read(cx);
            let title = text!(strings, Localizable, "No files").into_owned().into();
            let empty = GpuiContentUnavailable { title, description: None, actions: Vec::new() };
            div().flex_1().min_h_0().child(empty.element(theme, cx)).into_any_element()
        };
        let details = file.map(|file| {
            let inspector = self.inspector.clone();
            GpuiFileDetails {
                file,
                close_focus: self.close_details.clone(),
                on_close: Rc::new(move |_, cx| {
                    inspector.update(cx, |inspector, cx| inspector.select_file(None, cx));
                }),
            }
            .element(theme, self.services.strings.read(cx), window, cx)
        });
        pane.children(transfers)
            .child(files)
            .when_some(details, |pane, details| pane.child(details))
    }
}
