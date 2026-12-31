//! What tests read of the lists' queue, and the calls of a list they store and
//! hold without a catalog.

use super::*;
use bae_catalogs::artist_lists::ListEntries;

// Where each queued list stands, for a test that waits for its reading.
coven::read!(
    QueuedListProgress { list_key: String, from_position: u32, failure: Option<String> },
    r#"
    SELECT queued.list_key, queued.from_position, queued.failure
    FROM artist_list_queue AS queued
    ORDER BY queued.list_key
"#
);

// The titles a list has stored, for a test.
coven::read!(
    ListedTitles(list_key: String) { title: String },
    r#"
    SELECT item.title FROM artist_list_items AS item
    WHERE item.list_key = :list_key
    ORDER BY item.title
"#
);

impl Records {
    /// The titles the list `list` has stored.
    pub async fn listed_titles_for_test(&self, list: ArtistList) -> Vec<String> {
        let statement = ListedTitlesParams { list_key: list.key().to_string() };
        let rows = self.store.read_rows(statement).await.expect("the list reads");
        rows.into_iter().map(|row| row.title).collect()
    }

    /// Wait until the queued lists, each with where it is read from and why its
    /// last call failed, satisfy `reached`.
    pub async fn artist_lists_until_for_test(
        &self,
        reached: impl Fn(&[(ArtistList, u32, Option<String>)]) -> bool,
    ) {
        let query = self.store.subscribe(QueuedListProgressParams {}).process(|rows| {
            rows.into_iter()
                .map(|row| {
                    let list = ArtistList::from_key(&row.list_key).ok_or_else(|| {
                        DbError::unreadable("a queued list", row.list_key.clone())
                    })?;
                    Ok((list, row.from_position, row.failure))
                })
                .collect::<Result<Vec<_>, DbError>>()
        });
        let mut queue = self.store.results(query);
        tokio::time::timeout(bae_util::test_channels::HANG_GUARD, async {
            loop {
                let rows = queue.next().await.expect("the queue is followed");
                if reached(&rows.expect("the queue reads")) {
                    return;
                }
            }
        })
        .await
        .expect("the lists reach the state");
    }

    /// Save `items` as the whole of the list `list` of the catalog artist
    /// `artist_key`, through the write that stores a catalog's last page.
    pub async fn save_artist_list_for_test(
        &self,
        list: ArtistList,
        artist_key: &str,
        items: Vec<ListedItem>,
    ) -> Result<(), DbError> {
        let total = u32::try_from(items.len()).expect("a test lists few items");
        let entries = ListEntries { total, fetched: total };
        let read = ListRead { items, unresolved: Vec::new(), next: ListNext::Done, entries };
        self.store_list_read_for_test(list, artist_key, read).await
    }

    /// Store `read` as what a call of the list `list` of `artist_key` from its
    /// start answered.
    pub async fn store_list_read_for_test(
        &self,
        list: ArtistList,
        artist_key: &str,
        read: ListRead,
    ) -> Result<(), DbError> {
        let step = step_for_test(list, artist_key);
        self.store_list_read(&step, CatalogServer::Official, read).await
    }

    /// Resolve at most `targets` of the roles the list `list` of `artist_key`
    /// waits on, to `items`.
    pub async fn resolve_roles_for_test(
        &self,
        list: ArtistList,
        artist_key: &str,
        targets: usize,
        items: Vec<ListedItem>,
    ) -> Result<(), DbError> {
        let step = step_for_test(list, artist_key);
        let waiting = self.unresolved_roles(&step, targets).await?.expect("a role waits");
        self.store_resolved_roles(&step, waiting, items).await
    }

    /// Queue the lists of `person_id`, as their page's opening does.
    pub async fn queue_artist_lists_for_test(&self, person_id: &str) -> Result<(), DbError> {
        self.queue_artist_lists(person_id, true).await
    }

    /// Hold the queued list `list` of `artist_key` back as unreachable until
    /// `next_at`, or, with `needs_key`, as one whose catalog asks for a key.
    pub async fn hold_artist_list_for_test(
        &self,
        list: ArtistList,
        artist_key: &str,
        next_at: Option<i64>,
        needs_key: bool,
    ) -> Result<(), DbError> {
        let failure = if needs_key { ListFailure::NeedsKey } else { ListFailure::Unreachable };
        self.hold_list(&step_for_test(list, artist_key), next_at, failure).await
    }

    /// Hold the queued list `list` of `artist_key` back as one of an artist
    /// that the mirror doesn't have.
    pub async fn lack_artist_list_for_test(
        &self,
        list: ArtistList,
        artist_key: &str,
    ) -> Result<(), DbError> {
        self.hold_list(&step_for_test(list, artist_key), None, ListFailure::NoRecord).await
    }

    /// Read each queued list on at once, as the library's opening does.
    pub async fn read_every_list_now_for_test(&self) -> Result<(), DbError> {
        self.read_every_list_now().await
    }
}

/// The step that reads the list `list` of `artist_key` from its start.
fn step_for_test(list: ArtistList, artist_key: &str) -> ListStep {
    ListStep { list, artist_key: artist_key.to_owned(), from: 0, listed: false, server: None }
}
