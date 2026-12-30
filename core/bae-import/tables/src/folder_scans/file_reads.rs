//! What the store knows that a pass over a watched root takes with it: what
//! was decided about the root's folders and files and what the scans stored of
//! each file they read, so the pass reads no file again that is unchanged (see
//! [`FileReads`]); and, for each batch of items the pass is about to write,
//! what seeds each one.

use super::fragments::{ScanItems, Sidecars, SnapshotFileTags};
use super::read::{CandidateRow, CoveredFolders};
use super::sidecar::sidecar_of;
use super::tag_snapshot::{stored_songs, track_readings};
use super::*;
use bae_import_base::file_tag_reader::FileTagReader;
use bae_import_base::file_tag_snapshot::{
    DistinctPictures, FileObservation, FileTagSnapshot, TagReading,
};
use bae_import_base::folder_scanner::{
    FileReads, FileVersion, FolderEntry, FolderReleaseDecisions, ScanItem, StoredCandidateEdits,
};
use bae_import_base::left_out::FolderInputs;
use bae_store::statement_rows;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

coven::read!(
    KnownOfRootRows(root: Vec<u8>, below_first: Vec<u8>, below_past: Vec<u8>) {
        root_generation: Option<i64>
    },
    r#"
    SELECT item.*,
        @crate::folder_scans::fragments::SnapshotFileTags(parent: reading)
            AS file_tags,
        sidecar.*, decided.*, anchored.*,
        (SELECT scanned.generation FROM folder_scan_roots AS scanned
         WHERE scanned.watched_folder_path = :root) AS root_generation
    FROM @crate::folder_scans::row_fragments::RootKeys(
        root: :root,
        decided: @crate::import_state::file_decision_rows::DecidedFileHashes,
        anchored: @crate::release_groupings::row_fragments::AnchoredGroupingKeys(
            under: (SELECT :root, :below_first, :below_past))) AS known
    LEFT JOIN scan_candidate_tag_snapshot AS reading
        ON reading.watched_folder_path = :root AND reading.candidate_path = known.item_key
    LEFT JOIN @crate::folder_scans::fragments::Sidecars AS sidecar
        ON sidecar.sidecar_folder = known.sidecar_key
    LEFT JOIN @crate::import_state::file_decision_rows::FileEdits(
        keys: @crate::import_state::file_decision_rows::DecidedFileHashes) AS decided
        ON decided.content_hash = known.decided_hash
    LEFT JOIN @crate::release_groupings::fragments::Groupings(
        keys: @crate::release_groupings::row_fragments::AnchoredGroupingKeys(
            under: (SELECT :root, :below_first, :below_past))) AS anchored
        ON anchored.stored_key = known.anchored_key
    -- The items join last: SQLite reads all of them for each key when they
    -- join first, and by their path when they join here.
    LEFT JOIN @crate::folder_scans::fragments::ScanItems(keys: (
        SELECT entry.path AS candidate_key
        FROM scan_candidate AS entry
        WHERE entry.watched_folder_path = :root)) AS item
        ON item.path = known.item_key AND item.source_kind = 'folder'
    ORDER BY known.item_key, known.sidecar_key
"#
);

/// One element of [`StoredFolderRows`]' `climb` array: a folder, and the range
/// of the paths below it, in hex.
#[derive(serde::Serialize)]
struct Climbed {
    folder: String,
    below_first: String,
    below_past: String,
}

// What the store holds of the highest folder of the watched folder `root` that
// `climb` reaches: the folder, its entries with the tags read from their tracks,
// its sidecars, and how it and the folders below it read. `climb`, a JSON array
// of [`Climbed`], lists a folder and then each folder above it, up to `root`. A
// climb reaches the first of them, and the next one while that holds no release
// and no files still downloading outside the folder that the climb comes from.
// The file decisions are read by the hashes of the files that the folder turns
// out to yield.
coven::read!(
    StoredFolderRows(root: Vec<u8>, climb: String) {
        read_folder: Vec<u8>,
        root_generation: Option<i64>
    },
    r#"
    WITH RECURSIVE listed(at, folder, below_first, below_past) AS MATERIALIZED (
        SELECT climbed.key, unhex(climbed.value ->> 'folder'),
            unhex(climbed.value ->> 'below_first'), unhex(climbed.value ->> 'below_past')
        FROM json_each(:climb) AS climbed),
    reached(at) AS (
        SELECT 0
        UNION ALL
        SELECT parent.at
        FROM reached
        CROSS JOIN listed AS own ON own.at = reached.at
        CROSS JOIN listed AS parent ON parent.at = reached.at + 1
        WHERE NOT EXISTS (
                SELECT 1 FROM scan_candidate AS in_it
                WHERE in_it.watched_folder_path = :root AND in_it.source_kind = 'folder'
                  AND in_it.folder = parent.folder)
            AND NOT EXISTS (
                SELECT 1 FROM scan_candidate AS before
                WHERE before.watched_folder_path = :root AND before.source_kind = 'folder'
                  AND before.folder >= parent.below_first AND before.folder < own.folder)
            -- A name that starts with the folder's own, such as `Album 2`
            -- beside `Album`, sorts between the folder and what is below it.
            AND NOT EXISTS (
                SELECT 1 FROM scan_candidate AS between_them
                WHERE between_them.watched_folder_path = :root
                  AND between_them.source_kind = 'folder'
                  AND between_them.folder > own.folder
                  AND between_them.folder < own.below_first)
            AND NOT EXISTS (
                SELECT 1 FROM scan_candidate AS after
                WHERE after.watched_folder_path = :root AND after.source_kind = 'folder'
                  AND after.folder >= own.below_past AND after.folder < parent.below_past)
            AND NOT EXISTS (
                SELECT 1 FROM scan_sidecar AS downloading
                WHERE downloading.watched_folder_path = :root
                  AND downloading.state IN ('downloading', 'release_downloading')
                  AND downloading.folder >= parent.folder
                  AND downloading.folder < parent.below_past
                  AND (downloading.folder = parent.folder
                       OR downloading.folder >= parent.below_first)
                  AND downloading.folder != own.folder
                  AND NOT (downloading.folder >= own.below_first
                           AND downloading.folder < own.below_past))),
    highest(folder, below_first, below_past) AS MATERIALIZED (
        SELECT listed.folder, listed.below_first, listed.below_past
        FROM listed WHERE listed.at = (SELECT max(reached.at) FROM reached))
    SELECT highest.folder AS read_folder, item.*,
        @crate::folder_scans::fragments::SnapshotFileTags(parent: reading)
            AS file_tags,
        sidecar.*, anchored.*,
        (SELECT scanned.generation FROM folder_scan_roots AS scanned
         WHERE scanned.watched_folder_path = :root) AS root_generation
    FROM highest
    LEFT JOIN @crate::folder_scans::row_fragments::FolderKeys(
        root: :root, under: (SELECT * FROM highest),
        anchored: @crate::release_groupings::row_fragments::AnchoredGroupingKeys(
            under: (SELECT * FROM highest))) AS known
    LEFT JOIN scan_candidate_tag_snapshot AS reading
        ON reading.watched_folder_path = :root AND reading.candidate_path = known.item_key
    LEFT JOIN @crate::folder_scans::fragments::Sidecars AS sidecar
        ON sidecar.sidecar_folder = known.sidecar_key
    LEFT JOIN @crate::release_groupings::fragments::Groupings(
        keys: @crate::release_groupings::row_fragments::AnchoredGroupingKeys(
            under: (SELECT * FROM highest))) AS anchored
        ON anchored.stored_key = known.anchored_key
    -- The items join last, as in `KnownOfRootRows`. SQLite expects few rows in a
    -- range, and reads all of the items for each key when it expects few:
    -- `likelihood` says that most rows can be in it, and `INDEXED BY` keeps the
    -- read from passing over the watched folder's other entries.
    LEFT JOIN @crate::folder_scans::fragments::ScanItems(keys: (
        SELECT entry.path AS candidate_key
        FROM highest AS under
        CROSS JOIN scan_candidate AS entry INDEXED BY idx_scan_candidate_root_folder
        WHERE entry.watched_folder_path = :root AND entry.source_kind = 'folder'
            AND likelihood(entry.folder >= under.folder, 0.9)
            AND likelihood(entry.folder < under.below_past, 0.9)
            AND (entry.folder = under.folder OR entry.folder >= under.below_first))) AS item
        ON item.path = known.item_key AND item.source_kind = 'folder'
    ORDER BY known.item_key, known.sidecar_key
"#
);

impl ImportTables {
    /// What the store knows of `watched_folder_path` as a pass over it begins,
    /// in one statement: the file decisions of every candidate one was made
    /// for, which the pass applies to whatever files it finds; each stored
    /// folder reading below the root, by path below it; and what the root's
    /// scans stored about each file they read — its entries, its folders'
    /// sidecars and the tags read from its releases' tracks — for a pass that
    /// reads any other track's tags through `tags`, opens each file in a
    /// place of `files` and tells `inputs` of a file it can't use. A store that
    /// says two things about one file fails the read.
    pub async fn load_known_of_root(
        &self,
        watched_folder_path: &Path,
        tags: Arc<dyn FileTagReader>,
        files: coven::FileBudget,
        inputs: FolderInputs,
    ) -> Result<
        (StoredCandidateEdits, FolderReleaseDecisions, FileReads),
        bae_import_base::ImportError,
    > {
        let root = watched_folder_path.to_path_buf();
        let (below_first, below_past) = bae_import_base::watched_path::paths_below(&root);
        let request =
            KnownOfRootRowsParams { root: coven::path_bytes(&root), below_first, below_past };
        self.store
            .read(move |sql| Ok(statement_rows(&sql, &request)?))
            .process(move |rows| known_of_root(&root, rows, tags, files, inputs))
            .await
    }

    /// What the store holds of the part of `watched_folder_path` that how
    /// `folder` reads can change, read in one snapshot: `folder`, or the
    /// highest folder above it below the watched folder that holds no release
    /// outside the one beneath it, and no folder still downloading there. A
    /// folder with a second release below it, or a download, yields its
    /// releases and its sidecar the same way however either one reads, so
    /// nothing from it up changes.
    ///
    /// With it comes what a scan read of each of its files. The same `tags`,
    /// `files` and `inputs` as [`Self::load_known_of_root`] takes read a file
    /// whose reading the store does not hold.
    pub async fn load_stored_folder(
        &self,
        watched_folder_path: &Path,
        folder: &Path,
        tags: Arc<dyn FileTagReader>,
        files: coven::FileBudget,
        inputs: FolderInputs,
    ) -> Result<(StoredFolder, FileReads), bae_import_base::ImportError> {
        let root = watched_folder_path.to_path_buf();
        let climb: Vec<Climbed> = folder
            .ancestors()
            .take_while(|above| *above != root)
            .map(|above| {
                let (below_first, below_past) = bae_import_base::watched_path::paths_below(above);
                Climbed {
                    folder: hex::encode(coven::path_bytes(above)),
                    below_first: hex::encode(below_first),
                    below_past: hex::encode(below_past),
                }
            })
            .collect();
        let request = StoredFolderRowsParams {
            root: coven::path_bytes(&root),
            climb: serde_json::to_string(&climb)
                .map_err(|error| DbError::encode("the folders above a decided one", error))?,
        };
        self.store
            .read(move |sql| Ok(statement_rows(&sql, &request)?))
            .process(move |rows| stored_folder(&root, rows, tags, files, inputs))
            .await
    }

    /// What the store holds that seeds each of `items`, in their order. An
    /// item stored at a key in `moved` is read for its seed whatever its
    /// entry says: that entry changed after a read found it unchanged. The
    /// pass keeps the pictures of the tracks `keeps_pictures` says it does.
    ///
    /// One statement reads what each item's key holds. For an item whose key
    /// holds an entry that may be the item, it reads that entry and nothing of
    /// its tags, so a pass over unchanged releases loads no picture. A second
    /// statement, in the same snapshot, reads for every other item what the
    /// store holds of the tags and pictures of its tracks, under whatever key
    /// each track's file version is stored; it takes no track whose pictures
    /// the pass keeps.
    pub async fn load_scan_batch_readings(
        &self,
        items: &[ScanItem],
        moved: &HashSet<CandidateKey>,
        keeps_pictures: impl Fn(&FileVersion) -> bool,
    ) -> Result<Vec<ScanItemReadings>, DbError> {
        let wanted: Vec<Option<CandidateWanted>> =
            items.iter().map(|item| CandidateWanted::of(item, moved, &keeps_pictures)).collect();
        self.store
            .read(move |sql| {
                let asked: Vec<Asked<'_>> = wanted
                    .iter()
                    .enumerate()
                    .filter_map(|(at, wanted)| {
                        wanted.as_ref().map(|candidate| Asked { at, candidate })
                    })
                    .collect();
                let mut read = read_batch(&sql, &asked)?;
                let seeded: Vec<Asked<'_>> =
                    asked.iter().filter(|asked| !read.contains_key(&asked.at)).copied().collect();
                read.extend(read_songs(&sql, &seeded)?);
                Ok((0..wanted.len())
                    .map(|at| match read.remove(&at) {
                        // An item with no files to read tags from.
                        None => ScanItemReadings::Stored(None),
                        Some(reading) => reading,
                    })
                    .collect())
            })
            .await
    }
}

/// A folder under a watched folder as the store holds it.
pub struct StoredFolder {
    /// The folder on disk.
    pub folder: PathBuf,
    /// The releases and sidecars read from it and from the folders below it.
    pub entries: Vec<FolderEntry>,
    /// How it and the folders below it read.
    pub decisions: FolderReleaseDecisions,
}

/// The entries of a watched folder that a read of what the store knows of it
/// gives, and the tags read from their tracks.
#[derive(Default)]
struct KnownEntries {
    entries: Vec<FolderEntry>,
    sidecars: Vec<FolderEntry>,
    tags: Vec<(FileVersion, TagReading)>,
}

impl KnownEntries {
    /// Take one row's entry and sidecar, whichever it has.
    fn take(
        &mut self,
        item: Option<ScanItems>,
        file_tags: &SnapshotFileTags,
        sidecar: Option<Sidecars>,
        root_generation: Option<i64>,
    ) -> Result<(), bae_import_base::ImportError> {
        if let Some(item) = item {
            let item = CandidateRow::of(item)?.item()?;
            read::check_generations(std::slice::from_ref(&item), root_generation)?;
            self.tags.extend(track_readings(&item.key, &file_tags.tag_files)?);
            self.entries.push(FolderEntry::Release(item.item));
        }
        if let Some(sidecar) = sidecar {
            self.sidecars.push(FolderEntry::Sidecar(sidecar_of(sidecar)?));
        }
        Ok(())
    }

    /// The entries, the releases first, and what the scans read of each of
    /// their files.
    fn reads(
        self,
        tags: Arc<dyn FileTagReader>,
        files: coven::FileBudget,
        inputs: FolderInputs,
    ) -> Result<(Vec<FolderEntry>, FileReads), bae_import_base::ImportError> {
        let Self { mut entries, sidecars, tags: read_tags } = self;
        entries.extend(sidecars);
        let reads = FileReads::stored(&entries, &read_tags, tags, files, inputs)?;
        Ok((entries, reads))
    }
}

/// What `rows`, read of the watched root `root`, say a pass knows of it.
fn known_of_root(
    root: &Path,
    rows: Vec<KnownOfRootRowsRow>,
    tags: Arc<dyn FileTagReader>,
    files: coven::FileBudget,
    inputs: FolderInputs,
) -> Result<(StoredCandidateEdits, FolderReleaseDecisions, FileReads), bae_import_base::ImportError>
{
    let mut known = KnownEntries::default();
    let mut edits = Vec::new();
    let mut groupings = Vec::new();
    for row in rows {
        known.take(row.item, &row.file_tags, row.sidecar, row.root_generation)?;
        edits.extend(row.decided);
        groupings.extend(row.anchored);
    }
    let (_, reads) = known.reads(tags, files, inputs)?;
    Ok((
        StoredCandidateEdits::new(crate::import_state::file_decision_rows::edits_by_hash(edits)?),
        crate::release_groupings::folder_release_decisions(root, groupings)?,
        reads,
    ))
}

/// The folder of the watched root `root` that `rows` are of, and what a scan read
/// of each of its files.
fn stored_folder(
    root: &Path,
    rows: Vec<StoredFolderRowsRow>,
    tags: Arc<dyn FileTagReader>,
    files: coven::FileBudget,
    inputs: FolderInputs,
) -> Result<(StoredFolder, FileReads), bae_import_base::ImportError> {
    let read_folder =
        rows.first().expect("the read gives a row of the folder it is of").read_folder.clone();
    let folder = path_column::decode(read_folder)?;
    let mut known = KnownEntries::default();
    let mut groupings = Vec::new();
    for row in rows {
        known.take(row.item, &row.file_tags, row.sidecar, row.root_generation)?;
        groupings.extend(row.anchored);
    }
    let (entries, reads) = known.reads(tags, files, inputs)?;
    let decisions = crate::release_groupings::folder_release_decisions(root, groupings)?;
    Ok((StoredFolder { folder, entries, decisions }, reads))
}

/// What the store holds that seeds one scan item.
pub enum ScanItemReadings {
    /// A tentative item whose files a settled entry already reads.
    Settled,
    /// The entry stored at the item's key is exactly the item: its write
    /// keeps that entry and takes no seed.
    Unchanged,
    /// The tags and pictures the store holds of the item's tracks, at the
    /// versions it holds them, without the tracks whose pictures the pass
    /// keeps: none for an item with no tracks or nothing stored of them.
    Stored(Option<FileTagSnapshot>),
}

/// One candidate [`ImportTables::load_scan_batch_readings`] asks after.
pub struct CandidateWanted {
    item: ScanItem,
    watched_folder_path: PathBuf,
    key: CandidateKey,
    /// The candidate's audio files whose pictures the pass doesn't keep, in
    /// the candidate's order, each as the scan read it.
    songs: Vec<(FileObservation, FileVersion)>,
    coverage: bae_import_base::folder_scanner::Coverage,
    /// Whether the item is tentative, so a settled entry may already read it.
    tentative: bool,
    /// Whether the entry stored at its key may be the item: false once that
    /// entry changed after a read found it so.
    may_be_unchanged: bool,
}

impl CandidateWanted {
    /// None for an item with no files to read tags from.
    pub fn of(
        item: &ScanItem,
        moved: &HashSet<CandidateKey>,
        keeps_pictures: &impl Fn(&FileVersion) -> bool,
    ) -> Option<Self> {
        let (ScanItem::Discovered(candidate) | ScanItem::Valid(candidate)) = item else {
            return None;
        };
        let key = candidate.key();
        Some(Self {
            item: item.clone(),
            may_be_unchanged: !moved.contains(&key),
            watched_folder_path: candidate.watched_folder_path.clone(),
            key,
            songs: candidate
                .files
                .audio()
                .filter(|file| !keeps_pictures(&file.version))
                .map(|file| (FileObservation::scanned(file), file.version.clone()))
                .collect(),
            coverage: item.coverage(),
            tentative: matches!(item, ScanItem::Discovered(_)),
        })
    }
}

/// One candidate of a batch.
#[derive(Clone, Copy)]
pub struct Asked<'a> {
    /// The item's place in the batch.
    at: usize,
    candidate: &'a CandidateWanted,
}

/// One candidate as an element of [`ScanBatchReadings`]' `wanted` array, its
/// paths and key in hex.
#[derive(serde::Serialize)]
pub struct WantedElement {
    /// The item's place in the batch.
    at: usize,
    root: String,
    key: String,
    folder: String,
    above: String,
    below_first: Option<String>,
    below_past: Option<String>,
    tentative: bool,
    may_be_unchanged: bool,
}

impl WantedElement {
    pub fn of(asked: &Asked<'_>) -> Self {
        let wanted = asked.candidate;
        let covered = CoveredFolders::of(&wanted.watched_folder_path, &wanted.coverage);
        let (below_first, below_past) = covered.below.unzip();
        Self {
            at: asked.at,
            root: hex::encode(covered.root),
            key: hex::encode(wanted.key.as_bytes()),
            folder: hex::encode(covered.folder),
            above: covered.above,
            below_first: below_first.map(hex::encode),
            below_past: below_past.map(hex::encode),
            tentative: wanted.tentative,
            may_be_unchanged: wanted.may_be_unchanged,
        }
    }
}

coven::read!(
    ScanBatchReadings(wanted: String) { at: i64, settled: bool },
    r#"
    SELECT asked.value ->> 'at' AS at,
        (asked.value ->> 'at') IN (
            SELECT reader.reader_at
            FROM @crate::folder_scans::fragments::FolderReaders(covered: (
                SELECT covered.value ->> 'at' AS at, unhex(covered.value ->> 'root') AS root,
                    unhex(covered.value ->> 'folder') AS folder,
                    covered.value ->> 'above' AS above,
                    unhex(covered.value ->> 'below_first') AS below_first,
                    unhex(covered.value ->> 'below_past') AS below_past, NULL AS besides
                FROM json_each(:wanted) AS covered
                WHERE covered.value ->> 'tentative')) AS reader
        ) AS settled,
        stored.*
    FROM json_each(:wanted) AS asked
    LEFT JOIN @crate::folder_scans::fragments::ScanItems(keys: (
        SELECT DISTINCT unhex(unchanged.value ->> 'key') AS candidate_key
        FROM json_each(:wanted) AS unchanged
        WHERE unchanged.value ->> 'may_be_unchanged')) AS stored
        ON stored.path = unhex(asked.value ->> 'key')
        AND (asked.value ->> 'may_be_unchanged') AND stored.source_kind = 'folder'
"#
);

/// Read what each candidate of `asked` holds at its key, in one statement, by
/// their places in the batch: the candidates left out of the answer take a
/// seed.
fn read_batch(
    sql: &ReadContext<'_>,
    asked: &[Asked<'_>],
) -> Result<HashMap<usize, ScanItemReadings>, DbError> {
    if asked.is_empty() {
        return Ok(HashMap::new());
    }
    let elements: Vec<WantedElement> = asked.iter().map(WantedElement::of).collect();
    let request = ScanBatchReadingsParams {
        wanted: serde_json::to_string(&elements)
            .map_err(|error| DbError::encode("the candidates to read seeds of", error))?,
    };
    let by_place: HashMap<usize, &Asked<'_>> =
        asked.iter().map(|asked| (asked.at, asked)).collect();
    let mut answered = HashMap::new();
    for row in statement_rows(sql, &request)? {
        let ScanBatchReadingsRow { at, settled, stored } = row;
        let asked = usize::try_from(at)
            .ok()
            .and_then(|at| by_place.get(&at))
            .expect("each row is of a candidate the statement asked after");
        let candidate = asked.candidate;
        if candidate.tentative && settled {
            answered.insert(asked.at, ScanItemReadings::Settled);
            continue;
        }
        let Some(stored) = stored.filter(|_| candidate.may_be_unchanged) else {
            continue;
        };
        if CandidateRow::of(stored)?.item()?.item == candidate.item {
            answered.insert(asked.at, ScanItemReadings::Unchanged);
        }
    }
    Ok(answered)
}

/// One candidate's tracks as an element of [`StoredSongs`]' `wanted` array,
/// their paths in hex.
#[derive(serde::Serialize)]
pub struct WantedSongs {
    /// The item's place in the batch.
    at: usize,
    songs: Vec<WantedSong>,
}

/// One version of a track.
#[derive(serde::Serialize)]
pub struct WantedSong {
    path: String,
    size: u64,
    modified_at_ns: i64,
}

// The tag readings that hold a file version of each item of `wanted`: for each
// version one candidate that stored it, and each such candidate's snapshot with
// the pictures of the versions it was taken for.
coven::read!(
    StoredSongs(wanted: String) { at: i64 },
    r#"
    SELECT tags.snapshot_at AS at, tags.*
    FROM @crate::folder_scans::fragments::TagSnapshot(wanted: (
        SELECT source.at AS at, source.candidate_key AS candidate_key,
            json_group_array(json_object('relative_path', source.relative_path,
                'size', source.file_size, 'modified_at_ns', source.modified_at_ns)) AS found
        FROM (
            SELECT item.value ->> 'at' AS at, MIN(file.candidate_path) AS candidate_key,
                file.relative_path AS relative_path, tag.file_size AS file_size,
                tag.modified_at_ns AS modified_at_ns
            FROM json_each(:wanted) AS item
            CROSS JOIN json_each(item.value, '$.songs') AS song
            CROSS JOIN scan_candidate_file AS file
                ON file.absolute_path = unhex(song.value ->> 'path')
            CROSS JOIN scan_candidate_file_tag AS tag
                ON tag.watched_folder_path = file.watched_folder_path
                AND tag.candidate_path = file.candidate_path
                AND tag.relative_path = file.relative_path
            WHERE tag.file_size = song.value ->> 'size'
                AND tag.modified_at_ns = song.value ->> 'modified_at_ns'
            GROUP BY item.value ->> 'at', song.value ->> 'path'
        ) AS source
        GROUP BY source.at, source.candidate_key)) AS tags
"#
);

/// What seeds each candidate of `asked`, by its place in the batch: what the
/// store holds of its tracks, read in one statement.
fn read_songs(
    sql: &ReadContext<'_>,
    asked: &[Asked<'_>],
) -> Result<HashMap<usize, ScanItemReadings>, DbError> {
    let elements: Vec<WantedSongs> = asked
        .iter()
        .filter(|asked| !asked.candidate.songs.is_empty())
        .map(|asked| WantedSongs {
            at: asked.at,
            songs: asked
                .candidate
                .songs
                .iter()
                .map(|(_, version)| WantedSong {
                    path: hex::encode(coven::path_bytes(&version.path)),
                    size: version.size,
                    modified_at_ns: version.modified_at_ns,
                })
                .collect(),
        })
        .collect();
    let mut held: HashMap<usize, HashMap<FileVersion, _>> = HashMap::new();
    if !elements.is_empty() {
        let request = StoredSongsParams {
            wanted: serde_json::to_string(&elements)
                .map_err(|error| DbError::encode("the tracks to read the tags of", error))?,
        };
        let by_place: HashMap<usize, &Asked<'_>> =
            asked.iter().map(|asked| (asked.at, asked)).collect();
        for row in statement_rows(sql, &request)? {
            let StoredSongsRow { at, tags } = row;
            let asked = usize::try_from(at)
                .ok()
                .and_then(|at| by_place.get(&at))
                .expect("each row is of a candidate the statement asked after");
            held.entry(asked.at).or_default().extend(stored_songs(&asked.candidate.key, tags)?);
        }
    }
    Ok(asked
        .iter()
        .map(|asked| {
            let songs = held.remove(&asked.at).unwrap_or_default();
            let mut files = Vec::new();
            let mut pictures = DistinctPictures::default();
            for (observation, version) in &asked.candidate.songs {
                let Some(song) = songs.get(version) else {
                    continue;
                };
                for picture in &song.pictures {
                    pictures.add(picture);
                }
                let mut fact = song.fact.clone();
                fact.observation = observation.clone();
                files.push(fact);
            }
            let reading = (!files.is_empty())
                .then(|| FileTagSnapshot { files, pictures: pictures.into_pictures() });
            (asked.at, ScanItemReadings::Stored(reading))
        })
        .collect())
}

#[cfg(test)]
#[path = "file_reads_tests.rs"]
pub mod tests;
