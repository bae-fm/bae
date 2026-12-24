//! The import list's live reads on [`ImportServices`], in the shapes every list
//! uses: the reads a request opens (its window and a key's position) and its
//! count, then the summary, Found's filter entries and the selection. Each read
//! takes the request the surface shows, and ends when the library closes.

use super::ImportServices;
use bae_import::ImportListRequest;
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
                async move { services.library.import().list_key_at(request, position).await }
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
                    rows_before,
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
