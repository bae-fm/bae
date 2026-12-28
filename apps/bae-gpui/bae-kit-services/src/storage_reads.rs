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
use bae_gpui_bae_kit_store::{Delivery, PulledValues, UnansweredCount};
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

/// The release on the pane, core's answer about it once one has arrived, and the file selected
/// among its files.
struct InspectedRelease {
    id: String,
    answer: Option<BridgeStorageInspector>,
    file: Option<InspectedFile>,
}

/// The file selected among the shown release's files, and the details the pane shows.
struct InspectedFile {
    selected: SelectedFile,
    /// The selected file as core last answered, or the file selected before it until core answers
    /// for this one. `None` until the first answer and after a failed read.
    details: Option<BridgeFile>,
}

/// The inspector exists while the pane shows. It follows the release core names, and keeps the
/// one it shows until core has answered for the next.
pub struct StorageInspector {
    reads: StorageReads,
    count: UnansweredCount,
    on_error: Rc<dyn Fn(BridgeError)>,
    release_read: DetailReader<BridgeStorageInspector>,
    file_read: DetailReader<BridgeFile>,
    /// The release the selection names, which `release_read` follows.
    named: Option<String>,
    shown: Option<InspectedRelease>,
    _selection: Subscription,
}

impl StorageInspector {
    pub fn new(
        manager: &Entity<StorageManagerStore>,
        reads: StorageReads,
        count: UnansweredCount,
        on_error: impl Fn(BridgeError) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        let selection = cx.observe(manager, |inspector, manager, cx| {
            let release = manager.read(cx).sole_release().map(str::to_owned);
            inspector.show_release(release, cx);
        });
        let mut inspector = Self {
            reads,
            count,
            on_error: Rc::new(on_error),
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
        self.shown.as_ref()?.answer.as_ref()
    }

    /// The file selected among the release's files, whose details may not have answered yet.
    pub fn file_id(&self) -> Option<&str> {
        self.inspected_file().map(|file| file.selected.id.as_str())
    }

    /// The details on the pane, which are of the file selected before until core answers for the
    /// selected one.
    pub fn file(&self) -> Option<&BridgeFile> {
        self.inspected_file()?.details.as_ref()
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
            self.inspect(id.clone(), None, cx);
        }
        let on_cancel = self.on_error.clone();
        if let Err(error) = self.release_read.show_with_context(
            id.clone(),
            |id| (self.reads.inspector)().start_at(id.clone()),
            &self.count,
            cx,
            |inspector, id, answer, cx| match answer {
                Ok(answer) => {
                    inspector.inspect(id, answer, cx);
                    Delivery::Changed
                }
                Err(error) => {
                    inspector.inspect_unread(id, cx);
                    (inspector.on_error)(error);
                    Delivery::Changed
                }
            },
            move |error| on_cancel(error),
        ) {
            self.inspect_unread(id, cx);
            (self.on_error)(error);
        }
    }

    /// Put the release `id` on the pane. A file selected in another release goes with it.
    fn inspect(
        &mut self,
        id: String,
        answer: Option<BridgeStorageInspector>,
        cx: &mut Context<Self>,
    ) {
        match &mut self.shown {
            Some(shown) if shown.id == id => shown.answer = answer,
            _ => {
                drop(self.file_read.close());
                self.shown = Some(InspectedRelease { id, answer, file: None });
            }
        }
        cx.notify();
    }

    /// The read of `id` failed, so the pane leaves a release it kept from before.
    fn inspect_unread(&mut self, id: String, cx: &mut Context<Self>) {
        if self.release_id() != Some(id.as_str()) {
            self.inspect(id, None, cx);
        }
    }

    pub fn select_file(&mut self, selected: Option<SelectedFile>, cx: &mut Context<Self>) {
        let Some(shown) = &mut self.shown else { return };
        if shown.file.as_ref().map(|file| &file.selected) == selected.as_ref() {
            return;
        }
        // The details shown stay until core answers for the file selected now.
        let details = shown.file.take().and_then(|file| file.details);
        shown.file = selected.clone().map(|selected| InspectedFile { selected, details });
        if let Some(SelectedFile { id, .. }) = selected {
            let on_cancel = self.on_error.clone();
            if let Err(error) = self.file_read.show(
                id,
                |id| (self.reads.file)().start_at(id.clone()),
                &self.count,
                cx,
                |inspector, _, answer| match answer {
                    Ok(value) => inspector.detail(value),
                    Err(error) => {
                        inspector.detail(None);
                        (inspector.on_error)(error);
                    }
                },
                move |error| on_cancel(error),
            ) {
                self.detail(None);
                (self.on_error)(error);
            }
        } else {
            drop(self.file_read.close());
        }
        cx.notify();
    }

    /// Put `details` of the selected file on the pane.
    fn detail(&mut self, details: Option<BridgeFile>) {
        let file = self.shown.as_mut().and_then(|shown| shown.file.as_mut());
        file.expect("a file's read ends with its selection").details = details;
    }
}
