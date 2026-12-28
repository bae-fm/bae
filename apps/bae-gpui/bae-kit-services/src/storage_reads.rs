use std::{rc::Rc, sync::Arc};

use bae_bridge_albums::{BridgeAlbums, BridgeReleaseFilesSnapshot};
use bae_bridge_transfers::BridgeTransfers;
use bae_gpui_bae_kit::{
    BridgeError, BridgeFile, BridgeReleaseFilesRequest, BridgeReleaseStorageBand,
    BridgeStorageInspector, BridgeStorageInspectorRequest,
};
use bae_gpui_bae_kit_store::{Delivery, PulledValues, UnansweredCount};
use gpui::{Context, Entity, Subscription};

use crate::{
    bridge_list_queries::values, detail_reader::detail, DetailReader, KeyedDetailDelivery,
    KeyedDetailQuery, KeyedDetailReader, StorageManagerStore,
};

pub type ReleaseFilesReader = KeyedDetailReader<BridgeReleaseFilesRequest, Vec<BridgeFile>>;

type InspectorQuery = KeyedDetailQuery<BridgeStorageInspectorRequest, BridgeStorageInspector>;

pub struct StorageReads {
    pub inspector: Box<dyn Fn() -> InspectorQuery>,
    pub file: Box<dyn Fn() -> KeyedDetailQuery<String, BridgeFile>>,
    pub release_band: Box<dyn Fn() -> KeyedDetailQuery<String, BridgeReleaseStorageBand>>,
    pub release_files:
        Box<dyn Fn() -> KeyedDetailQuery<BridgeReleaseFilesRequest, Vec<BridgeFile>>>,
}

impl StorageReads {
    pub fn bridge(transfers: Arc<BridgeTransfers>, albums: Arc<BridgeAlbums>) -> Self {
        let inspector = transfers.clone();
        let band = albums.clone();
        Self {
            inspector: Box::new(move || detail!(inspector.subscribe_storage_inspector())),
            file: Box::new(move || detail!(transfers.subscribe_storage_file())),
            release_band: Box::new(move || detail!(band.subscribe_release_storage_band())),
            release_files: Box::new(move || {
                let source = albums.subscribe_release_files();
                let target = source.clone();
                KeyedDetailQuery {
                    set_id: Box::new(move |request| target.set_request(Some(request))),
                    values: values!(source, |answer: BridgeReleaseFilesSnapshot| {
                        KeyedDetailDelivery { id: answer.request, value: answer.files }
                    }),
                }
            }),
        }
    }
}

/// The file selected among a release's files.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectedFile {
    pub id: String,
    /// Where the list shows the file, counted from zero. A release's files are written when it is
    /// imported, so a file keeps its place while it is selected.
    pub position: usize,
}

/// The release whose files the pane's file selection is among.
struct InspectedRelease {
    id: String,
    file: Option<InspectedFile>,
}

/// What the pane shows of core's answers.
enum Pane {
    /// No release: nothing is selected, the list has none or several of the selected ones, or no
    /// list shows.
    NoRelease,
    /// Core owes the answer and no release is on the pane: the first read of a selection, or the
    /// one that follows a failed read.
    Reading,
    /// The release, with the request it answers.
    Release { answered: BridgeStorageInspectorRequest, release: BridgeStorageInspector },
    /// Why the last read failed.
    Failed(BridgeError),
}

/// The file selected among the shown release's files, and what the pane shows under the list.
struct InspectedFile {
    selected: SelectedFile,
    /// The selected file as core last answered, or why that read failed. Until core answers for
    /// this file, the details of the file selected before it. `None` until the first answer.
    read: Option<FileRead>,
}

/// What core answered the read of the selected file's details.
enum FileRead {
    Details(BridgeFile),
    Failed(BridgeError),
}

/// The inspector exists while the pane shows. It asks core about the releases selected in the
/// list, and keeps the release it shows until core has answered for the next.
pub struct StorageInspector {
    reads: StorageReads,
    count: UnansweredCount,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
    release_read: KeyedDetailReader<BridgeStorageInspectorRequest, BridgeStorageInspector>,
    file_read: DetailReader<BridgeFile>,
    /// What core is asked about, which `release_read` follows; none before the list's first
    /// request.
    asked: Option<BridgeStorageInspectorRequest>,
    pane: Pane,
    /// The release on the pane, or the one it showed before the same request's read failed.
    inspected: Option<InspectedRelease>,
    _selection: Subscription,
}

impl StorageInspector {
    /// `on_cancel_error` hears why a read could not be cancelled. The pane shows why a read
    /// failed.
    pub fn new(
        manager: &Entity<StorageManagerStore>,
        reads: StorageReads,
        count: UnansweredCount,
        on_cancel_error: impl Fn(BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let selection = cx.observe(manager, |inspector, manager, cx| {
            let request = manager.read(cx).inspector_request();
            inspector.ask(request, cx);
        });
        let mut inspector = Self {
            reads,
            count,
            on_cancel_error: Rc::new(on_cancel_error),
            release_read: KeyedDetailReader::default(),
            file_read: DetailReader::default(),
            asked: None,
            pane: Pane::NoRelease,
            inspected: None,
            _selection: selection,
        };
        inspector.ask(manager.read(cx).inspector_request(), cx);
        inspector
    }

    /// The release on the pane, which stays through a failure to read it again.
    pub fn release_id(&self) -> Option<&str> {
        self.inspected.as_ref().map(|inspected| inspected.id.as_str())
    }

    pub fn release(&self) -> Option<&BridgeStorageInspector> {
        match &self.pane {
            Pane::Release { release, .. } => Some(release),
            Pane::NoRelease | Pane::Reading | Pane::Failed(_) => None,
        }
    }

    /// Why the last read of the release failed.
    pub fn release_failure(&self) -> Option<&BridgeError> {
        match &self.pane {
            Pane::Failed(error) => Some(error),
            Pane::NoRelease | Pane::Reading | Pane::Release { .. } => None,
        }
    }

    /// Whether the pane says there is no release to show: nothing is selected, or the list has
    /// none or several of the selected ones.
    pub fn has_no_release(&self) -> bool {
        matches!(self.pane, Pane::NoRelease)
    }

    /// The file selected among the release's files, whose details may not have answered yet.
    pub fn file_id(&self) -> Option<&str> {
        self.inspected_file().map(|file| file.selected.id.as_str())
    }

    /// The details on the pane, which are of the file selected before until core answers for the
    /// selected one.
    pub fn file(&self) -> Option<&BridgeFile> {
        match self.inspected_file()?.read.as_ref()? {
            FileRead::Details(details) => Some(details),
            FileRead::Failed(_) => None,
        }
    }

    /// Why the last read of the selected file's details failed.
    pub fn file_failure(&self) -> Option<&BridgeError> {
        match self.inspected_file()?.read.as_ref()? {
            FileRead::Failed(error) => Some(error),
            FileRead::Details(_) => None,
        }
    }

    /// Where the list shows the selected file.
    pub fn file_position(&self) -> Option<usize> {
        self.inspected_file().map(|file| file.selected.position)
    }

    fn inspected_file(&self) -> Option<&InspectedFile> {
        self.inspected.as_ref()?.file.as_ref()
    }

    /// The file the release's upload waits for, whose original is gone.
    pub fn waiting_file(&self) -> Option<&str> {
        self.release()?.waiting_file.as_deref()
    }

    /// Selects the file listed after the selected one, or before it, stopping at the ends of the
    /// list, and the first with none selected. Answers the selected file's place in the list.
    pub fn step_file(&mut self, forward: bool, cx: &mut Context<Self>) -> Option<usize> {
        let files = &self.release()?.files;
        let next = match self.file_position() {
            Some(position) if forward => position + 1,
            Some(position) => position.saturating_sub(1),
            None => 0,
        };
        let next = next.min(files.len().checked_sub(1)?);
        let id = files[next].id.clone();
        self.select_file(Some(SelectedFile { id, position: next }), cx);
        Some(next)
    }

    /// Ask core about `request`.
    fn ask(&mut self, request: Option<BridgeStorageInspectorRequest>, cx: &mut Context<Self>) {
        if self.asked == request {
            return;
        }
        let first = self.asked.is_none();
        self.asked = request.clone();
        let Some(request) = request else {
            // With no list, there is nothing to ask core about.
            self.leave_release();
            self.pane = Pane::NoRelease;
            drop(self.release_read.close());
            cx.notify();
            return;
        };
        // While core owes the first answer about a selection, the pane stays empty, for the list
        // may show one of the selected releases.
        if first && !request.selected.is_empty() {
            self.pane = Pane::Reading;
            cx.notify();
        }
        // A release stays on the pane until core answers for this request. A failure goes now.
        if matches!(self.pane, Pane::Failed(_)) {
            self.leave_release();
            self.pane = Pane::Reading;
            cx.notify();
        }
        let on_cancel = self.on_cancel_error.clone();
        if let Err(error) = self.release_read.show_filtered(
            request.clone(),
            |request| (self.reads.inspector)().start_at(request.clone()),
            &self.count,
            cx,
            Self::release_answered,
            move |error| on_cancel(error),
        ) {
            self.release_answered(request, Err(error));
            cx.notify();
        }
    }

    /// Read the release again, after its read failed.
    pub fn retry_release(&mut self, cx: &mut Context<Self>) {
        let Some(request) = self.asked.clone() else { return };
        let on_cancel = self.on_cancel_error.clone();
        if let Err(error) = self.release_read.retry(
            |request| (self.reads.inspector)().start_at(request.clone()),
            &self.count,
            cx,
            |inspector, request, answer| {
                inspector.release_answered(request, answer);
            },
            move |error| on_cancel(error),
        ) {
            self.release_answered(request, Err(error));
            cx.notify();
        }
    }

    /// Put core's answer for `request` on the pane. A file selected in a release goes when the
    /// pane leaves that release.
    fn release_answered(
        &mut self,
        request: BridgeStorageInspectorRequest,
        answer: Result<Option<BridgeStorageInspector>, BridgeError>,
    ) -> Delivery {
        match answer {
            Ok(Some(release)) => {
                // The pane already shows this answer, to an earlier request.
                if let Pane::Release { answered, release: shown } = &mut self.pane {
                    if *shown == release {
                        *answered = request;
                        return Delivery::Unchanged;
                    }
                }
                if self.release_id().is_some_and(|id| id != release.release_id) {
                    self.leave_release();
                }
                self.inspected.get_or_insert_with(|| InspectedRelease {
                    id: release.release_id.clone(),
                    file: None,
                });
                self.pane = Pane::Release { answered: request, release };
            }
            // The pane already shows no release.
            Ok(None) if matches!(self.pane, Pane::NoRelease) => return Delivery::Unchanged,
            Ok(None) => {
                self.leave_release();
                self.pane = Pane::NoRelease;
            }
            Err(error) => {
                // A release that answered an earlier request leaves with its file.
                if matches!(&self.pane, Pane::Release { answered, .. } if *answered != request) {
                    self.leave_release();
                }
                self.pane = Pane::Failed(error);
            }
        }
        Delivery::Changed
    }

    /// Drop the release on the pane with its selected file.
    fn leave_release(&mut self) {
        drop(self.file_read.close());
        self.inspected = None;
    }

    pub fn select_file(&mut self, selected: Option<SelectedFile>, cx: &mut Context<Self>) {
        let Some(shown) = &mut self.inspected else { return };
        if shown.file.as_ref().map(|file| &file.selected) == selected.as_ref() {
            return;
        }
        // The details shown stay until core answers for the file selected now. A failure says
        // nothing of that file.
        let read = shown
            .file
            .take()
            .and_then(|file| file.read)
            .filter(|read| matches!(read, FileRead::Details(_)));
        shown.file = selected.clone().map(|selected| InspectedFile { selected, read });
        if let Some(SelectedFile { id, .. }) = selected {
            let on_cancel = self.on_cancel_error.clone();
            if let Err(error) = self.file_read.show(
                id,
                |id| (self.reads.file)().start_at(id.clone()),
                &self.count,
                cx,
                |inspector, _, answer| inspector.file_answered(answer),
                move |error| on_cancel(error),
            ) {
                self.file_answered(Err(error));
            }
        } else {
            drop(self.file_read.close());
        }
        cx.notify();
    }

    /// Read the selected file's details again, after their read failed.
    pub fn retry_file(&mut self, cx: &mut Context<Self>) {
        let on_cancel = self.on_cancel_error.clone();
        if let Err(error) = self.file_read.retry(
            |id| (self.reads.file)().start_at(id.clone()),
            &self.count,
            cx,
            |inspector, _, answer| inspector.file_answered(answer),
            move |error| on_cancel(error),
        ) {
            self.file_answered(Err(error));
            cx.notify();
        }
    }

    fn file_answered(&mut self, answer: Result<Option<BridgeFile>, BridgeError>) {
        let read = match answer {
            Ok(details) => details.map(FileRead::Details),
            Err(error) => Some(FileRead::Failed(error)),
        };
        let file = self.inspected.as_mut().and_then(|shown| shown.file.as_mut());
        file.expect("a file's read ends with its selection").read = read;
    }
}
