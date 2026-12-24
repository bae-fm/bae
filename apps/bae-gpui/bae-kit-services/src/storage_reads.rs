use std::{rc::Rc, sync::Arc};

use bae_bridge_albums::BridgeAlbums;
use bae_bridge_transfers::BridgeTransfers;
use bae_gpui_bae_kit::{
    BridgeError, BridgeFile, BridgeReleaseFilesRequest, BridgeReleaseStorageBand,
    BridgeStorageInspector, BridgeStorageInspectorTransfer, BridgeUploadStep,
};
use bae_gpui_bae_kit_store::{PulledValues, UnansweredCount};
use gpui::{Context, Entity, Subscription};

use crate::{
    DetailReader, KeyedDetailDelivery, KeyedDetailQuery, KeyedDetailReader, StorageManagerStore,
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
        let cancel = source.clone();
        KeyedDetailQuery {
            set_id: Box::new(move |id| target.$set(($request)(id))),
            values: PulledValues::new(
                move || {
                    let pull = source.clone().next();
                    async move { pull.await.map($map) }
                },
                move || cancel.clone().cancel(),
            ),
        }
    }};
}

macro_rules! detail {
    ($source:expr) => {
        detail_query!($source, set_id, std::convert::identity, |answer| KeyedDetailDelivery {
            id: answer.id,
            value: answer.value
        })
    };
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
                detail_query!(albums.subscribe_release_files(), set_request, Some, |answer| {
                    KeyedDetailDelivery { id: answer.request, value: answer.files }
                })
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

/// The inspector exists while the pane shows. It follows the release core names.
pub struct StorageInspector {
    reads: StorageReads,
    count: UnansweredCount,
    on_error: Rc<dyn Fn(BridgeError)>,
    release_read: DetailReader<BridgeStorageInspector>,
    file_read: DetailReader<BridgeFile>,
    release_id: Option<String>,
    release: Option<BridgeStorageInspector>,
    selected: Option<SelectedFile>,
    file: Option<BridgeFile>,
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
            release_id: None,
            release: None,
            selected: None,
            file: None,
            _selection: selection,
        };
        inspector.show_release(manager.read(cx).sole_release().map(str::to_owned), cx);
        inspector
    }

    /// The release the selection names; `None` with no release selected or several.
    pub fn release_id(&self) -> Option<&str> {
        self.release_id.as_deref()
    }

    pub fn release(&self) -> Option<&BridgeStorageInspector> {
        self.release.as_ref()
    }

    /// The file selected among the release's files, whose details may not have answered yet.
    pub fn file_id(&self) -> Option<&str> {
        self.selected.as_ref().map(|selected| selected.id.as_str())
    }

    pub fn file(&self) -> Option<&BridgeFile> {
        self.file.as_ref()
    }

    /// Where the list shows the selected file.
    pub fn file_position(&self) -> Option<usize> {
        self.selected.as_ref().map(|selected| selected.position)
    }

    /// The file the release's upload waits for, whose original is gone.
    pub fn waiting_file(&self) -> Option<&str> {
        self.release.as_ref()?.transfers.iter().find_map(|transfer| match transfer {
            BridgeStorageInspectorTransfer::Upload { upload, .. } => match &upload.step {
                BridgeUploadStep::WaitingForFile { file_name } => Some(file_name.as_str()),
                BridgeUploadStep::Sending | BridgeUploadStep::Queued => None,
            },
            _ => None,
        })
    }

    /// Selects the file listed after the selected one, or before it, stopping at the ends of the
    /// list, and the first with none selected. Answers the selected file's place in the list.
    pub fn step_file(&mut self, forward: bool, cx: &mut Context<Self>) -> Option<usize> {
        let files = &self.release.as_ref()?.files;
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

    fn show_release(&mut self, release_id: Option<String>, cx: &mut Context<Self>) {
        if self.release_id == release_id {
            return;
        }
        self.release_id = release_id.clone();
        self.release = None;
        self.select_file(None, cx);
        if let Some(id) = release_id {
            let on_cancel = self.on_error.clone();
            if let Err(error) = self.release_read.show(
                id,
                |id| (self.reads.inspector)().start_at(id.clone()),
                &self.count,
                cx,
                |inspector, _, answer| match answer {
                    Ok(value) => inspector.release = value,
                    Err(error) => (inspector.on_error)(error),
                },
                move |error| on_cancel(error),
            ) {
                (self.on_error)(error);
            }
        } else {
            drop(self.release_read.close());
        }
        cx.notify();
    }

    pub fn select_file(&mut self, selected: Option<SelectedFile>, cx: &mut Context<Self>) {
        let selected = self.release_id.as_ref().and(selected);
        if self.selected == selected {
            return;
        }
        self.selected = selected.clone();
        self.file = None;
        if let Some(SelectedFile { id, .. }) = selected {
            let on_cancel = self.on_error.clone();
            if let Err(error) = self.file_read.show(
                id,
                |id| (self.reads.file)().start_at(id.clone()),
                &self.count,
                cx,
                |inspector, _, answer| match answer {
                    Ok(value) => inspector.file = value,
                    Err(error) => (inspector.on_error)(error),
                },
                move |error| on_cancel(error),
            ) {
                (self.on_error)(error);
            }
        } else {
            drop(self.file_read.close());
        }
        cx.notify();
    }
}
