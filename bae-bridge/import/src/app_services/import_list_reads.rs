//! The import list's live reads on [`ImportServices`], in the shapes every list
//! uses: the reads a request opens (its window and a key's position) and its
//! count, then the summary, Found's filter entries and the selection. Each read
//! takes the request the surface shows, and ends when the library closes. Then
//! the reads a surface makes once: the rows and keys a selection takes, what a
//! view change comes to, where a candidate shows, and which candidate bae
//! identifies first.

use super::{ImportServices, SelectedRows};
use bae_import::{CandidateAction, CandidateKey, ImportListOrder, ImportListRequest};
use bae_store::live_query::LiveValues;

impl ImportServices {
    /// The reads the list `request` shows opens: its window, which sends the
    /// window's rows at once, again after each write the window reads, and
    /// again each time the view moves the window; the position of a key; and
    /// the key at a position.
    pub fn import_list_reads(&self, request: ImportListRequest) -> crate::lists::ListReads {
        let (for_position, for_key) = (request.clone(), request.clone());
        bae_bridge_shared::lists::reads::list_reads(
            self,
            move |services, window| services.subscribe_import_list_window(request.clone(), window),
            move |services, key| services.subscribe_import_list_position(for_position.clone(), key),
            move |services, position| {
                let request = for_key.clone();
                async move { services.import_list_key_at(request, position).await }
            },
        )
    }

    /// The release beside the releases at `keys` in the list `request` shows,
    /// going down it, or up it when `upward`. When the list shows none of
    /// `keys`, the first release at or past the position `top`.
    pub(crate) async fn import_list_release_beside(
        &self,
        request: ImportListRequest,
        keys: Vec<bae_import::CandidateKey>,
        top: u64,
        upward: bool,
    ) -> Result<Option<crate::types::BridgeImportListRelease>, bae_store::DbError> {
        self.library
            .store()
            .read(move |sql| {
                crate::reads::release_beside::release_beside(&sql, &request, &keys, top, upward)
            })
            .await
    }

    /// The rows at `keys` the list `request` shows, in its order: what a bulk
    /// action runs over. When the caller names a command in `acting`, only the
    /// rows that offer it.
    pub async fn import_list_selected(
        &self,
        request: ImportListRequest,
        keys: Vec<CandidateKey>,
        acting: Option<CandidateAction>,
    ) -> Result<SelectedRows, bae_store::DbError> {
        self.library
            .store()
            .read(move |sql| crate::reads::selected_rows::selected(&sql, &request, &keys, acting))
            .await
    }

    /// The keys of every release the list `request` shows, loaded by a
    /// surface or not: what Select All selects.
    pub async fn import_list_keys(
        &self,
        request: ImportListRequest,
    ) -> Result<Vec<CandidateKey>, bae_store::DbError> {
        self.library
            .store()
            .read(move |sql| crate::reads::shown_releases::shown_keys(&sql, &request))
            .await
    }

    /// The releases the list `request` shows from the release `from` to the
    /// release `to`, both included, in the list's order: what Shift-clicking
    /// a row selects. When the list shows only one of `from` and `to`, that
    /// release alone; when it shows neither, no keys.
    pub(crate) async fn import_list_keys_between(
        &self,
        request: ImportListRequest,
        from: CandidateKey,
        to: CandidateKey,
    ) -> Result<Vec<CandidateKey>, bae_store::DbError> {
        self.library
            .store()
            .read(move |sql| crate::reads::shown_releases::keys_between(&sql, &request, &from, &to))
            .await
    }

    /// What showing the list `after` in place of the list `before` comes to
    /// for the keys of `selected`: where it opens, and which of them leave the
    /// selection.
    pub async fn import_list_view_change(
        &self,
        before: ImportListRequest,
        after: ImportListRequest,
        selected: Vec<CandidateKey>,
    ) -> Result<crate::types::BridgeImportListViewChange, bae_store::DbError> {
        self.library
            .store()
            .read(move |sql| {
                crate::reads::view_change::view_change(&sql, &before, &after, &selected)
            })
            .await
    }

    /// What Shift with an arrow key changes in the list `request` shows:
    /// [`Self::import_list_release_beside`]'s release, the releases from the
    /// one at `anchor` to it, and the release the key leaves.
    pub(crate) async fn import_list_extend_beside(
        &self,
        request: ImportListRequest,
        keys: Vec<bae_import::CandidateKey>,
        anchor: Option<bae_import::CandidateKey>,
        top: u64,
        upward: bool,
    ) -> Result<Option<crate::types::BridgeImportListExtension>, bae_store::DbError> {
        self.library
            .store()
            .read(move |sql| {
                crate::reads::release_beside::extend_beside(
                    &sql, &request, &keys, anchor, top, upward,
                )
            })
            .await
    }

    /// What revealing the candidate at `key` from the list `request` shows,
    /// and where the candidate sits there; `None` when no tab lists such a
    /// candidate.
    pub(crate) async fn reveal_import_candidate(
        &self,
        request: ImportListRequest,
        key: CandidateKey,
    ) -> Result<Option<crate::types::BridgeImportListReveal>, bae_store::DbError> {
        self.library
            .store()
            .read(move |sql| crate::reads::reveal::reveal(&sql, &request, &key))
            .await
    }

    /// The key of the item at `position` in the list `request` shows, or of
    /// its last item when it ends before it; `None` for a list with no items.
    pub async fn import_list_key_at(
        &self,
        request: ImportListRequest,
        position: u64,
    ) -> Result<Option<bae_store::list_windows::OrderKey>, bae_store::DbError> {
        self.library
            .store()
            .read(move |sql| crate::reads::key_at::key_at(&sql, &request, position))
            .await
    }

    /// Where the candidate at `key` sits in what the list `request` shows;
    /// `None` when it does not show it.
    pub(crate) async fn import_candidate_position(
        &self,
        request: ImportListRequest,
        key: CandidateKey,
    ) -> Result<Option<u64>, bae_store::DbError> {
        self.library
            .store()
            .read(move |sql| crate::reads::shown_releases::position_of(&sql, &request, &key))
            .await
    }

    /// The first candidate in the order `order`, every tab's rows unfiltered,
    /// whose identification is queued, running or having its answer written;
    /// `None` when none is.
    pub(crate) async fn first_identifying_import_candidate(
        &self,
        order: ImportListOrder,
    ) -> Result<Option<CandidateKey>, bae_store::DbError> {
        self.library
            .store()
            .read(move |sql| crate::reads::first_identifying::first_identifying(&sql, order))
            .await
    }

    /// One window of the list `request` shows, each item with its key.
    fn subscribe_import_list_window(
        &self,
        request: ImportListRequest,
        window: bae_store::ListWindow,
    ) -> crate::lists::LiveListWindow {
        crate::lists::LiveListWindow::new(
            self.library.import().subscribe_list_window(request, window),
            |_read, read: bae_import::ImportWindow| {
                let (items, keys) = read.rows.into_iter().unzip();
                Some(crate::lists::ListWindowValue { window: read.window, rows: items, keys })
            },
        )
    }

    /// How many items the list `request` shows holds, and how many its
    /// narrowing keeps: the first value at once, then one each time a write
    /// moves either.
    pub fn import_list_count(
        &self,
        request: ImportListRequest,
    ) -> LiveValues<crate::lists::ListCount> {
        self.library.import().values_until_closed(
            self.library.import().subscribe_list_count(request).process(|count| {
                Ok(crate::lists::ListCount {
                    rows: count.rows,
                    narrowed: count.narrowed,
                    tabs: count.tabs,
                })
            }),
        )
    }

    /// How many items of the list `request` shows come before the one at
    /// `key`.
    fn subscribe_import_list_position(
        &self,
        request: ImportListRequest,
        key: bae_store::list_windows::OrderKey,
    ) -> bae_bridge_shared::lists::values::LiveListPosition {
        bae_bridge_shared::lists::values::LiveListPosition::new(
            self.library.import().subscribe_list_position(request, key),
            |read, rows_before| {
                Some(bae_bridge_shared::lists::values::ListPosition {
                    key: read.request.clone(),
                    before: bae_bridge_shared::lists::values::RowsBefore {
                        row: rows_before,
                        group: 0,
                    },
                })
            },
        )
    }

    /// Whether bae watches any folder and whether Found has groups.
    pub(crate) fn import_list_summary(&self) -> LiveValues<crate::types::BridgeImportQueueSummary> {
        self.library.import().values_until_closed(
            crate::reads::list_status::subscribe_queue_summary(self.library.store()),
        )
    }

    /// What the rows the surface keeps selected hold and the actions the
    /// person can run on them, whatever the list shows. The selection starts
    /// empty, and the caller changes it on this same read.
    pub fn import_list_selection(&self) -> crate::live_reads::LiveImportSelection {
        crate::live_reads::LiveImportSelection::new(
            self.library.import().subscribe_list_selection(),
            |_read, summary| Some(summary),
        )
    }
}
