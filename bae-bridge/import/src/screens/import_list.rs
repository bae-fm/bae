//! The import tab's list as the app reads it: the live reads of its rows,
//! count, summary and what the selected rows hold, each taking the view and
//! folds the app shows in its request, and the bulk actions over the rows the
//! app keeps selected.

use std::sync::Arc;

use bae_bridge_shared::BridgeError;

/// The import tab's list. Its view and count (`subscribe_list_view` and
/// `subscribe_list_count`) take the request the app shows; the list opens a separate live read for its
/// summary, Found's filter entries and what the selected rows hold. The app
/// keeps the view, the folded groups and the keys of the rows the person
/// selected, and passes the request and the keys to each call that reads or
/// acts on them; each action acts on the ones the list shows under the
/// request.
#[derive(uniffi::Object)]
pub struct ImportList {
    services: Arc<crate::ImportServices>,
    library: bae_app_base::OpenLibrary,
    runtime: bae_bridge_shared::OperationRuntime,
}

impl ImportList {
    pub(crate) fn new(
        services: Arc<crate::ImportServices>,
        library: bae_app_base::OpenLibrary,
        runtime: bae_bridge_shared::OperationRuntime,
    ) -> Arc<Self> {
        Arc::new(Self { services, library, runtime })
    }
}

#[uniffi::export]
impl ImportList {
    /// The stream the bulk actions over the selection report how far they
    /// have got in, from now until it is cancelled: its one key, `""`, while
    /// an action runs, and nothing once it ends. A stream handed out before
    /// it holds no later action's progress, and a cancelled one holds
    /// nothing from then on, a running action's included.
    pub fn selection_action_progress(
        &self,
    ) -> std::sync::Arc<crate::screens::ImportFastValueStream> {
        crate::screens::ImportFastValueStream::over(self.services.selection_action_progress())
    }

    /// Read the list `request` shows through its view, which keeps one live
    /// window of the list around the rows from position `first` to position
    /// `last` on screen, and moves it as the screen reports other rows.
    pub fn subscribe_list_view(
        &self,
        request: crate::types::BridgeImportListRequest,
        first: u64,
        last: u64,
    ) -> Result<std::sync::Arc<crate::screens::ImportListViewSubscription>, BridgeError> {
        Ok(crate::screens::list_view(
            self.services.open_list_view(
                self.services.import_list_reads(request.into_core()?),
                bae_bridge_shared::lists::view::Visible::new(first, last),
            ),
            self.runtime.clone(),
        ))
    }

    /// How many items the list `request` shows holds and how many its
    /// narrowing keeps, read live.
    pub fn subscribe_list_count(
        &self,
        request: crate::types::BridgeImportListRequest,
    ) -> Result<std::sync::Arc<crate::screens::ImportListCountSubscription>, BridgeError> {
        Ok(crate::screens::list_count(
            self.services.import_list_count(request.into_core()?),
            self.runtime.clone(),
        ))
    }

    /// The watched folders and whether Found has groups, read live.
    pub fn subscribe_summary(&self) -> std::sync::Arc<ImportSummarySubscription> {
        import_summary(self.services.import_list_summary(), self.runtime.clone())
    }

    /// Every entry of Found's filter and how many of Found's rows it holds,
    /// read live.
    pub fn subscribe_filter_entries(&self) -> std::sync::Arc<ImportFilterEntriesSubscription> {
        import_filter_entries(
            self.library.import().subscribe_filter_entries(),
            self.runtime.clone(),
        )
    }

    /// What the rows the app keeps selected hold and the actions they offer,
    /// whatever the list shows, read live. The read starts with no row, and
    /// `set_selected` names the rows.
    pub fn subscribe_selection(&self) -> std::sync::Arc<ImportSelectionSubscription> {
        import_selection(self.services.import_list_selection(), self.runtime.clone())
    }
}

pulled_read! {
    /// The import list's watched folders and whether Found has groups.
    ImportSummarySubscription:
        bae_store::live_query::LiveValues<crate::types::BridgeImportQueueSummary>
            => crate::types::BridgeImportQueueSummary,
    converted by std::convert::identity,
    built by import_summary
}

pulled_read! {
    /// Every entry of Found's filter, with how many of Found's rows it holds.
    ImportFilterEntriesSubscription:
        bae_store::live_query::LiveValues<Vec<bae_import::PendingFilterEntry>>
            => Vec<crate::types::BridgePendingFilterEntry>,
    converted by |entries: Vec<bae_import::PendingFilterEntry>| {
        entries.into_iter().map(crate::types::BridgePendingFilterEntry::from_core).collect::<Vec<_>>()
    },
    built by import_filter_entries
}

pulled_read! {
    /// What the rows the app keeps selected in the import list hold and the
    /// actions they offer. `set_selected` changes the rows without opening a
    /// new read.
    ImportSelectionSubscription:
        crate::live_reads::LiveImportSelection => crate::types::BridgeSelectionSummary,
    converted by crate::types::BridgeSelectionSummary::from_core,
    built by import_selection
}

#[uniffi::export]
impl ImportSelectionSubscription {
    /// Read what the rows at `selected` hold from now on.
    pub fn set_selected(&self, selected: Vec<Vec<u8>>) -> Result<(), BridgeError> {
        self.inner
            .set(keys(selected).into_iter().collect())
            .map(|_revision| ())
            .map_err(BridgeError::from)
    }
}

#[uniffi::export(async_runtime = "tokio")]
impl ImportList {
    /// What showing the list `after` in place of the list `before` comes to
    /// for `selected`, the rows the app keeps selected: where it opens and
    /// which selected keys leave the selection. Core decides it from the two
    /// requests: another tab, filter or search opens at the first selected
    /// row it shows, or its top, and takes out the selected rows it doesn't
    /// show; another order or fold keeps the person's place, and a fold takes
    /// out the selected rows it hid. The app opens the list under `after`
    /// there and takes the keys out of its selection.
    pub async fn view_change(
        self: std::sync::Arc<Self>,
        before: crate::types::BridgeImportListRequest,
        after: crate::types::BridgeImportListRequest,
        selected: Vec<Vec<u8>>,
    ) -> Result<crate::types::BridgeImportListViewChange, BridgeError> {
        let runtime = self.runtime.clone();
        runtime
            .run("ImportList.view_change", move || async move {
                Ok(self
                    .services
                    .import_list_view_change(
                        before.into_core()?,
                        after.into_core()?,
                        keys(selected),
                    )
                    .await?)
            })
            .await
    }

    /// What revealing the candidate from the list `request` shows: the
    /// request on the tab its placement puts it on, with the filters cleared
    /// and its group opened, and where it sits there; absent when no tab
    /// lists such a candidate. The app opens the list under the request at
    /// that place.
    pub async fn reveal_candidate(
        self: std::sync::Arc<Self>,
        request: crate::types::BridgeImportListRequest,
        candidate_key: Vec<u8>,
    ) -> Result<Option<crate::types::BridgeImportListReveal>, BridgeError> {
        let runtime = self.runtime.clone();
        runtime
            .run("ImportList.reveal_candidate", move || async move {
                Ok(self
                    .services
                    .reveal_import_candidate(request.into_core()?, candidate_key.into())
                    .await?)
            })
            .await
    }

    /// Where the candidate sits in what the list `request` shows; absent when
    /// the list doesn't show it.
    pub async fn candidate_position(
        self: std::sync::Arc<Self>,
        request: crate::types::BridgeImportListRequest,
        candidate_key: Vec<u8>,
    ) -> Result<Option<u64>, BridgeError> {
        let runtime = self.runtime.clone();
        runtime
            .run("ImportList.candidate_position", move || async move {
                Ok(self
                    .services
                    .import_candidate_position(request.into_core()?, candidate_key.into())
                    .await?)
            })
            .await
    }

    /// The release an arrow key picks in the list `request` shows: the next
    /// one past the last of the releases at `keys`, or the one before the first
    /// of them when `upward`, passing over group headers, and that last or
    /// first one itself when the list shows none past it. When the list shows
    /// none of `keys`, the first release at or past the position `top`. Absent
    /// when there is none.
    pub async fn release_beside(
        self: std::sync::Arc<Self>,
        request: crate::types::BridgeImportListRequest,
        keys: Vec<Vec<u8>>,
        top: u64,
        upward: bool,
    ) -> Result<Option<crate::types::BridgeImportListRelease>, BridgeError> {
        let runtime = self.runtime.clone();
        runtime
            .run("ImportList.release_beside", move || async move {
                let keys = keys.into_iter().map(Into::into).collect();
                Ok(self
                    .services
                    .import_list_release_beside(request.into_core()?, keys, top, upward)
                    .await?)
            })
            .await
    }

    /// The release typing `typed` selects in the list `request` shows with
    /// the releases at `keys` selected: the first whose title or folder name
    /// starts with the text, ignoring case, searched down from below the first
    /// selected release, or from it when `keeps_selected`, and going back to
    /// the top after the last. Absent when no release the list shows starts
    /// with the text.
    pub async fn release_typed(
        self: std::sync::Arc<Self>,
        request: crate::types::BridgeImportListRequest,
        keys: Vec<Vec<u8>>,
        typed: String,
        keeps_selected: bool,
    ) -> Result<Option<crate::types::BridgeImportListRelease>, BridgeError> {
        let runtime = self.runtime.clone();
        runtime
            .run("ImportList.release_typed", move || async move {
                let keys = keys.into_iter().map(Into::into).collect();
                Ok(self
                    .services
                    .import_list_release_typed(request.into_core()?, keys, typed, keeps_selected)
                    .await?)
            })
            .await
    }

    /// What Shift with an arrow key changes in the list `request` shows:
    /// [`Self::release_beside`]'s release; the releases from the one at
    /// `anchor` to it, in the list's order, or it alone without an `anchor`
    /// the list shows; and the release the key leaves behind, which is the one
    /// at `keys` when `keys` holds one, the list shows it and `anchor`, and it
    /// is outside those releases. All of them come from one read. Absent when
    /// there is no release to pick.
    pub async fn extend_beside(
        self: std::sync::Arc<Self>,
        request: crate::types::BridgeImportListRequest,
        keys: Vec<Vec<u8>>,
        anchor: Option<Vec<u8>>,
        top: u64,
        upward: bool,
    ) -> Result<Option<crate::types::BridgeImportListExtension>, BridgeError> {
        let runtime = self.runtime.clone();
        runtime
            .run("ImportList.extend_beside", move || async move {
                let keys = keys.into_iter().map(Into::into).collect();
                let request = request.into_core()?;
                Ok(self
                    .services
                    .import_list_extend_beside(request, keys, anchor.map(Into::into), top, upward)
                    .await?)
            })
            .await
    }

    /// The first candidate still being identified, in the order `order` runs.
    pub async fn first_identifying_candidate(
        self: std::sync::Arc<Self>,
        order: crate::types::BridgeImportListOrder,
    ) -> Result<Option<Vec<u8>>, BridgeError> {
        let runtime = self.runtime.clone();
        runtime
            .run("ImportList.first_identifying_candidate", move || async move {
                Ok(self
                    .services
                    .first_identifying_import_candidate(order.into_core())
                    .await?
                    .map(Vec::<u8>::from))
            })
            .await
    }

    /// The keys of every row the list `request` shows, loaded by the app or
    /// not: what Select All selects.
    pub async fn keys(
        self: std::sync::Arc<Self>,
        request: crate::types::BridgeImportListRequest,
    ) -> Result<Vec<Vec<u8>>, BridgeError> {
        let runtime = self.runtime.clone();
        runtime
            .run("ImportList.keys", move || async move {
                Ok(bytes(self.services.import_list_keys(request.into_core()?).await?))
            })
            .await
    }

    /// The keys of the rows the list `request` shows from the row `from` to
    /// the row `to`, both included, in the list's order: what Shift-clicking
    /// a row selects. When the list shows only one of `from` and `to`, the
    /// answer holds that row's key alone. When the list shows neither, the
    /// answer holds no keys.
    pub async fn keys_between(
        self: std::sync::Arc<Self>,
        request: crate::types::BridgeImportListRequest,
        from: Vec<u8>,
        to: Vec<u8>,
    ) -> Result<Vec<Vec<u8>>, BridgeError> {
        let runtime = self.runtime.clone();
        runtime
            .run("ImportList.keys_between", move || async move {
                Ok(bytes(
                    self.services
                        .import_list_keys_between(request.into_core()?, from.into(), to.into())
                        .await?,
                ))
            })
            .await
    }

    /// The folders of every candidate at `selected` the list `request` shows,
    /// as coven's bytes for each path.
    pub async fn selection_source_folders(
        self: std::sync::Arc<Self>,
        request: crate::types::BridgeImportListRequest,
        selected: Vec<Vec<u8>>,
    ) -> Result<Vec<Vec<u8>>, BridgeError> {
        let runtime = self.runtime.clone();
        runtime
            .run("ImportList.selection_source_folders", move || async move {
                Ok(self
                    .services
                    .import_selection_source_folders(&self.selected(request, selected, None).await?)
                    .await
                    .map_err(BridgeError::from)?
                    .iter()
                    .map(|folder| coven::path_bytes(folder))
                    .collect())
            })
            .await
    }

    /// Read every candidate at `selected` the list `request` shows as one
    /// release, and answer with its key, which the app selects.
    pub async fn combine_selection(
        self: std::sync::Arc<Self>,
        request: crate::types::BridgeImportListRequest,
        selected: Vec<Vec<u8>>,
    ) -> Result<Vec<u8>, BridgeError> {
        let runtime = self.runtime.clone();
        runtime
            .save("ImportList.combine_selection", move || async move {
                Ok(self
                    .services
                    .combine_import_selection(&self.selected(request, selected, None).await?)
                    .await
                    .map_err(BridgeError::from)?
                    .into())
            })
            .await
    }

    /// Read the one release at `selected` the list `request` shows as the
    /// releases it is made of, and answer with their keys, which the app
    /// selects.
    pub async fn separate_selection(
        self: std::sync::Arc<Self>,
        request: crate::types::BridgeImportListRequest,
        selected: Vec<Vec<u8>>,
    ) -> Result<Vec<Vec<u8>>, BridgeError> {
        let runtime = self.runtime.clone();
        runtime
            .save("ImportList.separate_selection", move || async move {
                Ok(bytes(
                    self.services
                        .separate_import_selection(&self.selected(request, selected, None).await?)
                        .await
                        .map_err(BridgeError::from)?,
                ))
            })
            .await
    }

    /// Run `action` on every candidate at `selected` the list `request` shows
    /// that offers it, in the order the list shows them, and answer with the
    /// candidates it failed on. How far it has got is the stream
    /// [`Self::selection_action_progress`] last handed out, which holds it
    /// while the action runs.
    pub async fn run_selection_action(
        self: std::sync::Arc<Self>,
        request: crate::types::BridgeImportListRequest,
        action: crate::types::BridgeCandidateAction,
        selected: Vec<Vec<u8>>,
    ) -> Result<Vec<crate::types::BridgeSelectionActionFailure>, BridgeError> {
        let runtime = self.runtime.clone();
        runtime
            .save("ImportList.run_selection_action", move || async move {
                let progress = self.services.selection_action_writer();
                let failures = self
                    .services
                    .run_import_selection_action(
                        &self.selected(request, selected, Some(action.into_core())).await?,
                        action.into_core(),
                        |completed, total| {
                            progress.set(
                                crate::types::BridgeImportFastValue::SelectionActionProgress {
                                    progress: crate::types::BridgeSelectionActionProgress::new(
                                        completed, total,
                                    ),
                                },
                            );
                        },
                    )
                    .await
                    .map_err(BridgeError::from)?;
                Ok(failures
                    .into_iter()
                    .map(|failure| crate::types::BridgeSelectionActionFailure {
                        candidate_key: failure.candidate_key.into(),
                        name: failure.name,
                        error: BridgeError::from(failure.error),
                    })
                    .collect())
            })
            .await
    }
}

impl ImportList {
    /// The rows at `selected` the list `request` shows, in its order; when
    /// `acting` names a command, only the rows that offer it.
    async fn selected(
        &self,
        request: crate::types::BridgeImportListRequest,
        selected: Vec<Vec<u8>>,
        acting: Option<bae_import::CandidateAction>,
    ) -> Result<crate::SelectedRows, BridgeError> {
        Ok(self.services.import_list_selected(request.into_core()?, keys(selected), acting).await?)
    }
}

/// Candidate keys as the app sends them.
fn keys(keys: Vec<Vec<u8>>) -> Vec<bae_import::CandidateKey> {
    keys.into_iter().map(bae_import::CandidateKey::from).collect()
}

/// Candidate keys as the app reads them.
fn bytes(keys: Vec<bae_import::CandidateKey>) -> Vec<Vec<u8>> {
    keys.into_iter().map(Vec::<u8>::from).collect()
}
