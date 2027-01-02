//! The import list's shared test fixtures: the list read the way a surface
//! reads it, and the checks of what the placement's triggers keep, over a
//! library a test writes through the import's own writes (`test_library`).

use super::*;
use crate::list::ImportListRead;
use crate::test_reads;
use crate::ImportList;
use crate::ImportListItem;
use crate::ImportListOrder;
use crate::ImportListRequest;
use crate::ImportListView;
use crate::PendingFilter;
use crate::PendingFilterEntry;
use bae_import_base::FolderReleaseDecisionKey;
use bae_import_base::TriageTab;
use std::time::{Duration, Instant};

pub use bae_import_tables::test_library::*;

#[expect(
    async_fn_in_trait,
    reason = "test helpers that only this workspace's tests implement and call"
)]
pub trait LibLibrary {
    /// The list's own tables over the library's store.
    fn import_list(&self) -> ImportList;
    /// How many entries each tab holds now.
    async fn tab_counts(&self) -> bae_import_base::TriageTabCounts;
    /// Check the counts kept beside the placement (`import_list_count`) hold,
    /// for each tab, item and filter entry, what a COUNT over every placement
    /// row says, and hold nothing else; and that the group counts
    /// (`import_list_group_count`) hold, for each group and filter entry, what
    /// a COUNT over the group's members says, and hold nothing else.
    async fn counted(&self);
    /// Each group's members in each filter entry, as a COUNT over the
    /// placement says, in the order of [`Library::stored_group_counts`].
    async fn placed_group_counts(&self) -> Vec<GroupCountRow>;
    /// The group counts kept beside the placement as they stand, in order.
    async fn stored_group_counts(&self) -> Vec<GroupCountRow>;
    /// The counts kept beside the placement as they stand, in order.
    async fn stored_counts(&self) -> Vec<CountRow>;
    /// Check the search index holds each release's folded shown text under
    /// its placement row's number, and nothing else; and that every header
    /// says whether its folder is offered to be read as one release.
    async fn searchable(&self);
    /// One read of `list` through one window over every item, with nothing
    /// selected.
    async fn read(&self, list: &ImportListRequest) -> ImportListRead;
    /// One read of `list` through one window over every item, with what the
    /// rows at `selected` hold and offer.
    async fn read_selecting(
        &self,
        list: &ImportListRequest,
        selected: Vec<bae_import_base::CandidateKey>,
    ) -> ImportListRead;
    /// The window of `limit` items from the item at `offset`, read as a view
    /// reads it after a jump: the key at the offset, then the window from
    /// it.
    async fn window_at(
        &self,
        list: &ImportListRequest,
        offset: u64,
        limit: u64,
    ) -> crate::ImportWindow;
    /// One read of a list opened on `view`.
    async fn shown(&self, view: ImportListView) -> ImportListRead;
    /// The items a list opened on `view` shows.
    async fn items(&self, view: ImportListView) -> Vec<String>;
    /// Run `write`, and check the search index and the counts kept beside
    /// the placement still say what the placement holds: every write here
    /// moves placement rows, and each must move the searched text and the
    /// counts with them.
    async fn run(&self, write: Write);
}

/// What a test reads of the list through a [`Library`]: the placement's own
/// counts and search index, and the list as a surface reads it.
impl LibLibrary for Library {
    /// The list's own tables over the library's store.
    fn import_list(&self) -> ImportList {
        ImportList::new(self.db.clone())
    }
    /// How many entries each tab holds now.
    async fn tab_counts(&self) -> bae_import_base::TriageTabCounts {
        self.import_list().load_tab_counts().await.unwrap()
    }
    /// Check the counts kept beside the placement (`import_list_count`) hold,
    /// for each tab, item and filter entry, what a COUNT over every placement
    /// row says, and hold nothing else; and that the group counts
    /// (`import_list_group_count`) hold, for each group and filter entry, what
    /// a COUNT over the group's members says, and hold nothing else.
    async fn counted(&self) {
        assert_eq!(
            self.stored_counts().await,
            read_rows(&self.db, |sql| {
                Ok(bae_store::statement_rows(sql, &test_reads::PlacedCountsParams {})?
                    .into_iter()
                    .map(|row| (row.tab, row.item, row.pending_entry, row.held))
                    .collect::<Vec<CountRow>>())
            })
            .await,
            "the counts kept beside the placement"
        );
        assert_eq!(
            self.stored_group_counts().await,
            self.placed_group_counts().await,
            "the group counts kept beside the placement"
        );
    }
    /// Each group's members in each filter entry, as a COUNT over the
    /// placement says, in the order of [`Library::stored_group_counts`].
    async fn placed_group_counts(&self) -> Vec<GroupCountRow> {
        read_rows(&self.db, |sql| {
            Ok(bae_store::statement_rows(sql, &test_reads::PlacedGroupCountsParams {})?
                .into_iter()
                .map(|row| {
                    let entry = row.pending_entry.expect("a group's member is in a filter entry");
                    (row.watched, row.group_text, entry, row.held)
                })
                .collect())
        })
        .await
    }
    /// The group counts kept beside the placement as they stand, in order.
    async fn stored_group_counts(&self) -> Vec<GroupCountRow> {
        read_rows(&self.db, |sql| {
            Ok(bae_store::statement_rows(sql, &test_reads::StoredGroupCountsParams {})?
                .into_iter()
                .map(|row| (row.watched, row.group_text, row.pending_entry, row.count))
                .collect())
        })
        .await
    }
    /// The counts kept beside the placement as they stand, in order.
    async fn stored_counts(&self) -> Vec<CountRow> {
        read_rows(&self.db, |sql| {
            Ok(bae_store::statement_rows(sql, &test_reads::StoredCountsParams {})?
                .into_iter()
                .map(|row| (row.tab, row.item, row.pending_entry, row.count))
                .collect())
        })
        .await
    }
    /// Check the search index holds each release's folded shown text under
    /// its placement row's number, and nothing else; and that every header
    /// says whether its folder is offered to be read as one release.
    async fn searchable(&self) {
        let (indexed, placed): (Vec<_>, Vec<_>) = read_rows(&self.db, |sql| {
            Ok((
                bae_store::statement_rows(sql, &test_reads::IndexedTextParams {})?
                    .into_iter()
                    .map(|row| (row.entry, row.title, row.artists))
                    .collect(),
                bae_store::statement_rows(sql, &test_reads::PlacedTextParams {})?
                    .into_iter()
                    .map(|row| (row.entry, row.filter_title, row.filter_people))
                    .collect(),
            ))
        })
        .await;
        assert_eq!(indexed, placed, "the search index");
        let unjudged: Vec<String> = read_rows(&self.db, |sql| {
            Ok(bae_store::statement_rows(sql, &test_reads::UnjudgedHeadersParams {})?
                .into_iter()
                .map(|row| row.folder)
                .collect())
        })
        .await;
        assert!(unjudged.is_empty(), "headers saying nothing of combining: {unjudged:?}");
        let misplaced: Vec<String> = read_rows(&self.db, |sql| {
            Ok(bae_store::statement_rows(sql, &test_reads::MisplacedRowsParams {})?
                .into_iter()
                .map(|row| row.folder)
                .collect())
        })
        .await;
        assert!(misplaced.is_empty(), "rows not sorting under their group: {misplaced:?}");
        self.db
            .write(|sql| Ok::<_, DbError>(sql.run(&test_reads::CheckSearchIndexParams {})?))
            .await
            .expect("the search index agrees with its own records");
    }
    /// One read of `list` through one window over every item, with nothing
    /// selected.
    async fn read(&self, list: &ImportListRequest) -> ImportListRead {
        self.read_selecting(list, Vec::new()).await
    }
    /// One read of `list` through one window over every item, with what the
    /// rows at `selected` hold and offer.
    async fn read_selecting(
        &self,
        list: &ImportListRequest,
        selected: Vec<bae_import_base::CandidateKey>,
    ) -> ImportListRead {
        self.import_list().read_import_list_for_test(list.clone(), selected).await.unwrap()
    }
    /// The window of `limit` items from the item at `offset`, read as a view
    /// reads it after a jump: the key at the offset, then the window from
    /// it.
    async fn window_at(
        &self,
        list: &ImportListRequest,
        offset: u64,
        limit: u64,
    ) -> crate::ImportWindow {
        let import_list = self.import_list();
        let key = key_at(&import_list, list, offset).await.expect("the list has items");
        import_list
            .read_import_window(list.clone(), bae_store::ListWindow { from: Some(key), limit })
            .await
            .unwrap()
    }
    /// One read of a list opened on `view`.
    async fn shown(&self, view: ImportListView) -> ImportListRead {
        let list = ImportListRequest::of(view);
        self.read(&list).await
    }
    /// The items a list opened on `view` shows.
    async fn items(&self, view: ImportListView) -> Vec<String> {
        sequence(&self.shown(view).await)
    }
    /// Run `write`, and check the search index and the counts kept beside
    /// the placement still say what the placement holds: every write here
    /// moves placement rows, and each must move the searched text and the
    /// counts with them.
    async fn run(&self, write: Write) {
        for step in write.0 {
            step.await;
        }
        self.searchable().await;
        self.counted().await;
    }
}

/// What `read` reads of the library.
pub async fn read_rows<T: Send + 'static>(
    db: &bae_store::Store,
    read: impl FnOnce(&bae_store::ReadContext<'_>) -> Result<T, DbError> + Send + 'static,
) -> T {
    db.read(move |sql| read(&sql)).await.unwrap()
}

/// One count of the placement's rows: their tab, their item, their entry of
/// Found's filter when they have one, and how many there are.
pub type CountRow = (String, String, Option<String>, i64);

/// One count of a group's members: the group's watched folder and folder,
/// their entry of Found's filter, and how many there are.
pub type GroupCountRow = (String, String, String, i64);

/// `tab` in the default order, unfiltered.
pub fn view(tab: TriageTab) -> ImportListView {
    ImportListView { tab, ..ImportListView::default() }
}

impl ImportListRequest {
    /// This request with `group` folded shut.
    pub fn folding(mut self, group: FolderReleaseDecisionKey) -> Self {
        match &mut self.folds {
            ImportListFolds::Only(folded) => {
                folded.insert(group);
            }
            ImportListFolds::AllBut(open) => {
                open.remove(&group);
            }
        }
        self
    }

    /// This request with `group` open.
    pub fn unfolding(mut self, group: &FolderReleaseDecisionKey) -> Self {
        match &mut self.folds {
            ImportListFolds::Only(folded) => {
                folded.remove(group);
            }
            ImportListFolds::AllBut(open) => {
                open.insert(group.clone());
            }
        }
        self
    }

    /// This request with every group folded shut, those Found gains later
    /// included.
    pub fn folding_all(self) -> Self {
        Self { folds: ImportListFolds::AllBut(Default::default()), ..self }
    }
}

/// The items one read holds, one readable line each: a header by its
/// group's name, a release or a folder that failed validation by its folder
/// below its watched folder.
pub fn sequence(projection: &ImportListRead) -> Vec<String> {
    projection.windows.iter().flat_map(|window| items_sequence(&unkeyed(&window.rows))).collect()
}

/// A window's items without their keys.
pub fn unkeyed(rows: &[bae_store::list_windows::Keyed<ImportListItem>]) -> Vec<ImportListItem> {
    rows.iter().map(|(item, _key)| item.clone()).collect()
}

/// `items`, one readable line each, as [`sequence`] gives them.
pub fn items_sequence(items: &[ImportListItem]) -> Vec<String> {
    items
        .iter()
        .map(|item| match item {
            ImportListItem::GroupHeader(crate::ImportGroupHeader { group, .. }) => {
                format!("group {}", group.name)
            }
            ImportListItem::Candidate { row, .. } => format!("candidate {}", display_path(row)),
            ImportListItem::Invalid { row, .. } => {
                format!("invalid {}", shown_folder(&row.folder, &row.watched_folder_path))
            }
        })
        .collect()
}

/// The folder of a release that bae's scan read from one folder, below its
/// watched folder, as the list's statements show it. A grouping's row names
/// no one folder, so these tests read only releases that bae's scan read from
/// one folder.
pub fn display_path(row: &bae_import_base::TriageRow) -> String {
    let folder = coven::path_from_bytes(row.candidate_key.as_bytes().to_vec())
        .unwrap_or_else(|_| panic!("{} is a folder's key", row.candidate_key));
    shown_folder(&folder, &row.watched_folder_path)
}

/// `folder` below `watched_folder_path`, as the list's statements show it.
pub fn shown_folder(folder: &std::path::Path, watched_folder_path: &std::path::Path) -> String {
    let relative = folder.strip_prefix(watched_folder_path).unwrap_or_else(|_| {
        panic!("{} is below {}", folder.display(), watched_folder_path.display())
    });
    bae_import_base::RelativeFolder::of(relative)
        .unwrap_or_else(|error| panic!("{} is a folder of names: {error}", relative.display()))
        .text()
}

/// The release row one read holds at `display_path`.
pub fn row_at<'a>(
    projection: &'a ImportListRead,
    display_path: &str,
) -> (&'a bae_import_base::TriageRow, &'a bae_import_base::triage::TriageListLiveState) {
    projection
        .windows
        .iter()
        .flat_map(|window| window.rows.iter().map(|(item, _key)| item))
        .find_map(|item| match item {
            ImportListItem::Candidate { row, live, .. }
                if self::display_path(row) == display_path =>
            {
                Some((row, live))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{display_path} is a row of the read"))
}

/// `view` narrowed to `filter`.
pub fn under(tab: TriageTab, filter: PendingFilter) -> ImportListView {
    ImportListView { pending_filter: filter, ..view(tab) }
}

/// `view` ordered by `order`.
pub fn ordered(tab: TriageTab, order: ImportListOrder) -> ImportListView {
    ImportListView { order, ..view(tab) }
}

/// Each entry's count of one read, in the menu's order.
pub fn entry_counts(entries: &[PendingFilterEntry]) -> Vec<(PendingFilter, u32)> {
    entries.iter().map(|entry| (entry.filter, entry.count)).collect()
}

/// Five releases, A to E, each with a state and nothing looked up.
pub async fn five_rows() -> Library {
    let lib = Library::over(crate::TEST_SCHEMA).await;
    lib.run(scanned_with_states(&lib, &["A", "B", "C", "D", "E"])).await;
    lib
}

pub fn rows(projection: &ImportListRead) -> Vec<bae_import_base::TriageRow> {
    projection
        .windows
        .iter()
        .flat_map(|window| window.rows.iter().map(|(item, _key)| item))
        .filter_map(|item| match item {
            ImportListItem::Candidate { row, .. } => Some(row.clone()),
            _ => None,
        })
        .collect()
}

/// The release rows one window holds.
pub fn window_rows(window: &crate::ImportWindow) -> Vec<bae_import_base::TriageRow> {
    window
        .rows
        .iter()
        .filter_map(|(item, _key)| match item {
            ImportListItem::Candidate { row, .. } => Some(row.clone()),
            _ => None,
        })
        .collect()
}

/// One read of a list: its view, and the rows its surface keeps selected.
pub struct ListRead {
    pub(crate) view: ImportListView,
    pub(crate) selected: Vec<bae_import_base::CandidateKey>,
}

/// `tab`, nothing selected.
pub async fn request(tab: TriageTab) -> ListRead {
    ListRead { view: ImportListView { tab, ..ImportListView::default() }, selected: Vec::new() }
}

impl ImportList {
    /// `read` as a list opened for it shows it.
    pub async fn load_import_list_read(&self, read: ListRead) -> Result<ImportListRead, DbError> {
        self.read_import_list_for_test(ImportListRequest::of(read.view), read.selected).await
    }
}

/// The key of the item at `position` in the list `list` shows, or of its last
/// item when it ends before it; `None` for a list with no items. Read as the
/// last key of the window from the list's top through `position`.
pub(crate) async fn key_at(
    import_list: &ImportList,
    list: &ImportListRequest,
    position: u64,
) -> Option<bae_store::list_windows::OrderKey> {
    let through = bae_store::ListWindow::top(position + 1);
    let window = import_list.read_import_window(list.clone(), through).await.unwrap();
    window.rows.into_iter().last().map(|(_item, key)| key)
}

/// The request of a list on `tab` in path order.
pub fn in_path_order(tab: bae_import_base::TriageTab) -> ImportListRequest {
    ImportListRequest::of(crate::ImportListView {
        tab,
        order: crate::ImportListOrder::PathAscending,
        ..crate::ImportListView::default()
    })
}

/// Scan `start..end` more folders into the import list, each its own album
/// folder under one of 100 artist folders, in a watched folder of their own.
pub(crate) async fn grow_import_list(
    db: &Store,
    tmp: &bae_util::test_files::TestFolder,
    start: u64,
    end: u64,
) -> Duration {
    scan_folders(db, tmp, start, end, |i| {
        format!("Artist {:03}/Album {:06}", (i * 7) % 100, (i * 16807) % 999_983)
    })
    .await
}

/// Scan `start..end` more folders as `Group {g:05}/Album {i}`, five albums to
/// a group, so every five albums have a header, all of them open.
pub(crate) async fn grow_grouped_import_list(
    db: &Store,
    tmp: &bae_util::test_files::TestFolder,
    start: u64,
    end: u64,
) -> Duration {
    scan_folders(db, tmp, start, end, |i| format!("Group {:05}/Album {i}", i / 5)).await
}

/// Scan `start..end` more folders as `Album {i}`, none below another folder,
/// so the list holds no group.
pub(crate) async fn grow_flat_import_list(
    db: &Store,
    tmp: &bae_util::test_files::TestFolder,
    start: u64,
    end: u64,
) -> Duration {
    scan_folders(db, tmp, start, end, |i| format!("Album {i}")).await
}

/// Scan the folders `name(start)..name(end)`, none with a folder date, into a
/// watched folder of their own.
async fn scan_folders(
    db: &Store,
    tmp: &bae_util::test_files::TestFolder,
    start: u64,
    end: u64,
    name: impl Fn(u64) -> String,
) -> Duration {
    scan_dated_folders(db, tmp, start, end, name, |_| None).await
}

/// Scan the folders `name(start)..name(end)`, each with the folder date `date`
/// gives it, into a watched folder of their own.
pub(crate) async fn scan_dated_folders(
    db: &Store,
    tmp: &bae_util::test_files::TestFolder,
    start: u64,
    end: u64,
    name: impl Fn(u64) -> String,
    date: impl Fn(u64) -> Option<bae_import_base::folder_scanner::FolderDate>,
) -> Duration {
    let tables = bae_import_tables::ImportTables::new(db.clone());
    let root = tmp.create_folder(format!("watched-{start}"));
    let root = tmp.canonicalize(&root).to_str().unwrap().to_string();
    let started = Instant::now();
    tables.add_watched_import_folder(std::path::Path::new(&root)).await.unwrap();
    let generation = tables
        .begin_folder_scan(std::path::Path::new(&root), bae_import_base::VolumeKind::Local)
        .await
        .unwrap();
    // In batches, as the scan writes what it reads.
    let ends: Vec<u64> = (start..end).step_by(1_000).map(|at| (at + 1_000).min(end)).collect();
    for (from, to) in (start..end).step_by(1_000).zip(ends) {
        let items = (from..to)
            .map(|i| {
                bae_import_tables::folder_scans::FolderEntryToWrite::Release(
                    bae_import_tables::folder_scans::ScanItemToWrite {
                        item: bae_import_base::folder_scanner::ScanItem::Valid(
                            bae_import_tables::tests::candidate(
                                std::path::Path::new(&root),
                                &name(i),
                            ),
                        ),
                        seed: bae_import_tables::folder_scans::ScanItemSeed::Tags(None),
                        folder_date: date(i),
                    },
                )
            })
            .collect();
        tables
            .save_folder_scan_items(
                std::path::Path::new(&root),
                generation,
                items,
                bae_import_tables::FoundReleases::Leave,
            )
            .await
            .unwrap()
            .expect("the open scan takes the entries");
    }
    tables
        .finish_folder_scan(std::path::Path::new(&root), generation, None)
        .await
        .unwrap()
        .unwrap();
    started.elapsed()
}
