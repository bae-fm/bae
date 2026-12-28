use std::{rc::Rc, sync::Arc};

use bae_bridge_albums::{
    BridgeAlbums, BridgeReleaseFilesSnapshot, BridgeReleaseStorageBandSnapshot,
};
use bae_bridge_transfers::{
    BridgeStorageFileSnapshot, BridgeStorageInspectorSnapshot, BridgeTransfers,
};
use bae_gpui_bae_kit::{
    BridgeError, BridgeFile, BridgeReleaseFilesRequest, BridgeReleaseStorageBand,
    BridgeStorageInspector,
};
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use gpui::{Context, Entity, Subscription};

use crate::{
    bridge_list_queries::values, DetailReader, KeyedDetailDelivery, KeyedDetailQuery,
    KeyedDetailReader, StorageManagerStore,
};

pub type ReleaseFilesReader = KeyedDetailReader<BridgeReleaseFilesRequest, Vec<BridgeFile>>;

pub struct StorageReads {
    pub inspector: Box<dyn Fn() -> KeyedDetailQuery<String, BridgeStorageInspector>>,
    pub file: Box<dyn Fn() -> KeyedDetailQuery<String, BridgeFile>>,
    pub release_band: Box<dyn Fn() -> KeyedDetailQuery<String, BridgeReleaseStorageBand>>,
    pub release_files:
        Box<dyn Fn() -> KeyedDetailQuery<BridgeReleaseFilesRequest, Vec<BridgeFile>>>,
}

macro_rules! detail_query {
    ($source:expr, $set:ident, $request:expr, $map:expr) => {{
        let source = $source;
        let target = source.clone();
        KeyedDetailQuery {
            set_id: Box::new(move |id| target.$set(($request)(id))),
            values: values!(source, $map),
        }
    }};
}

macro_rules! detail {
    ($source:expr, $snapshot:ty) => {
        detail_query!($source, set_id, std::convert::identity, |answer: $snapshot| {
            KeyedDetailDelivery { id: answer.id, value: answer.value }
        })
    };
}

impl StorageReads {
    pub fn bridge(transfers: Arc<BridgeTransfers>, albums: Arc<BridgeAlbums>) -> Self {
        let inspector = transfers.clone();
        let band = albums.clone();
        Self {
            inspector: Box::new(move || {
                detail!(inspector.subscribe_storage_inspector(), BridgeStorageInspectorSnapshot)
            }),
            file: Box::new(move || {
                detail!(transfers.subscribe_storage_file(), BridgeStorageFileSnapshot)
            }),
            release_band: Box::new(move || {
                detail!(band.subscribe_release_storage_band(), BridgeReleaseStorageBandSnapshot)
            }),
            release_files: Box::new(move || {
                detail_query!(
                    albums.subscribe_release_files(),
                    set_request,
                    Some,
                    |answer: BridgeReleaseFilesSnapshot| {
                        KeyedDetailDelivery { id: answer.request, value: answer.files }
                    }
                )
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

/// The release on the pane, what core answered about it last, and the file selected among its
/// files.
struct InspectedRelease {
    id: String,
    read: ReleaseRead,
    file: Option<InspectedFile>,
}

/// What core answered the read of the release on the pane last.
enum ReleaseRead {
    /// The release. `None` while core owes the first answer, and where the library holds no
    /// such release.
    Answer(Option<BridgeStorageInspector>),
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

/// The inspector exists while the pane shows. It follows the release core names, and keeps the
/// one it shows until core has answered for the next.
pub struct StorageInspector {
    reads: StorageReads,
    count: UnansweredCount,
    on_cancel_error: Rc<dyn Fn(BridgeError)>,
    release_read: DetailReader<BridgeStorageInspector>,
    file_read: DetailReader<BridgeFile>,
    /// The release the selection names, which `release_read` follows.
    named: Option<String>,
    shown: Option<InspectedRelease>,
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
            let release = manager.read(cx).sole_release().map(str::to_owned);
            inspector.show_release(release, cx);
        });
        let mut inspector = Self {
            reads,
            count,
            on_cancel_error: Rc::new(on_cancel_error),
            release_read: DetailReader::default(),
            file_read: DetailReader::default(),
            named: None,
            shown: None,
            _selection: selection,
        };
        inspector.show_release(manager.read(cx).sole_release().map(str::to_owned), cx);
        inspector
    }

    /// The release on the pane; `None` with no release selected or several.
    pub fn release_id(&self) -> Option<&str> {
        self.shown.as_ref().map(|shown| shown.id.as_str())
    }

    pub fn release(&self) -> Option<&BridgeStorageInspector> {
        match &self.shown.as_ref()?.read {
            ReleaseRead::Answer(release) => release.as_ref(),
            ReleaseRead::Failed(_) => None,
        }
    }

    /// Why the last read of the release on the pane failed.
    pub fn release_failure(&self) -> Option<&BridgeError> {
        match &self.shown.as_ref()?.read {
            ReleaseRead::Failed(error) => Some(error),
            ReleaseRead::Answer(_) => None,
        }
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
        self.shown.as_ref()?.file.as_ref()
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

    fn show_release(&mut self, named: Option<String>, cx: &mut Context<Self>) {
        if self.named == named {
            return;
        }
        self.named = named.clone();
        let Some(id) = named else {
            self.shown = None;
            drop(self.file_read.close());
            drop(self.release_read.close());
            cx.notify();
            return;
        };
        // An answered release stays on the pane until core answers for this one.
        if self.release().is_none() {
            self.inspect(id.clone(), ReleaseRead::Answer(None));
            cx.notify();
        }
        let on_cancel = self.on_cancel_error.clone();
        if let Err(error) = self.release_read.show(
            id.clone(),
            |id| (self.reads.inspector)().start_at(id.clone()),
            &self.count,
            cx,
            Self::release_answered,
            move |error| on_cancel(error),
        ) {
            self.release_answered(id, Err(error));
            cx.notify();
        }
    }

    /// Read the release on the pane again, after its read failed.
    pub fn retry_release(&mut self, cx: &mut Context<Self>) {
        let Some(id) = self.release_id().map(str::to_owned) else { return };
        let on_cancel = self.on_cancel_error.clone();
        if let Err(error) = self.release_read.retry(
            |id| (self.reads.inspector)().start_at(id.clone()),
            &self.count,
            cx,
            Self::release_answered,
            move |error| on_cancel(error),
        ) {
            self.release_answered(id, Err(error));
            cx.notify();
        }
    }

    fn release_answered(
        &mut self,
        id: String,
        answer: Result<Option<BridgeStorageInspector>, BridgeError>,
    ) {
        self.inspect(id, answer.map_or_else(ReleaseRead::Failed, ReleaseRead::Answer));
    }

    /// Put the release `id` on the pane. A file selected in another release goes with it.
    fn inspect(&mut self, id: String, read: ReleaseRead) {
        match &mut self.shown {
            Some(shown) if shown.id == id => shown.read = read,
            _ => {
                drop(self.file_read.close());
                self.shown = Some(InspectedRelease { id, read, file: None });
            }
        }
    }

    pub fn select_file(&mut self, selected: Option<SelectedFile>, cx: &mut Context<Self>) {
        let Some(shown) = &mut self.shown else { return };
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
        let file = self.shown.as_mut().and_then(|shown| shown.file.as_mut());
        file.expect("a file's read ends with its selection").read = read;
    }
}
