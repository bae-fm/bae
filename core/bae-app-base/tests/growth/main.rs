//! What each read and each write of bae costs, and whether it costs more as the
//! library holds more of what the read does not return or the write does not
//! change (spec/bae.md §11.12).
//!
//! The build lists the reads and the writes that the crates declare
//! (`//scripts:reads` and `//scripts:writes`), so a new read is measured with no
//! one adding it here, and a new write fails the test until a save in [`saves`]
//! runs it. A write that changes a row only where there is cloud storage gets
//! its row from the removal of a release on the shared library ([`shared`]).
//! Each read and write runs on libraries that differ in one count, and the test
//! counts SQLite's steps, which are the same on a slow computer and a busy one.
//! A statement fails when it takes more than [`MOST_STEPS`], when it would on a
//! library of [`MOST_ALBUMS`], when its steps grow faster than the rows it
//! returns or changes, and when it returns or changes no row. A statement that
//! has a reason to do one of these has an entry in [`allowances`], and an entry
//! that its statement does not need fails the test.
//!
//! The reads run on each library more than once ([`Asked`]): a list that a
//! filter narrows, or a queue whose last track plays, can make SQLite pass
//! every row to find a few.
//!
//! The series are in three tests, which run beside each other in shards: those
//! of more albums, of one release's tracks and one person's listed albums, and
//! of the library's people. Each
//! test grows the libraries that its series compare and runs every read and
//! write on its series. The test of the people also says which statements
//! return or change no row.

mod allowances;
mod extras;
mod folders;
mod lacked_sources;
mod library;
mod lookups;
mod playing;
mod saves;
mod shared;
mod values;

use coven::growth::{
    failures, Allows, DeclaredRead, DeclaredStatement, DeclaredWrite, GrowthFailure, Ran, Series,
    StatementName, StoreRun,
};
use library::{GrownLibrary, Holds};
use shared::Shared;
use std::collections::{BTreeMap, BTreeSet};

/// The most steps a read or a write may take: about 15 ms of SQLite's work on an Apple
/// Silicon Mac.
const MOST_STEPS: usize = 400_000;

/// Where a read stops, so one that would run for minutes fails in under a
/// second: past what the reads that [`allowances`] lets take more steps take.
const STOP_AFTER: usize = 25 * MOST_STEPS;

/// The series whose libraries have more and more albums, and folders to
/// import.
const ALBUMS: &str = "albums";

/// [`ALBUMS`], for a list that a filter narrows to few of them or none.
const FILTERED_ALBUMS: &str = "albums under a filter";

/// [`ALBUMS`], with Up Next empty and the first of the queue's tracks playing.
const ALBUMS_AFTER_THE_PLAYING: &str = "albums after the playing track";

/// [`ALBUMS`], with Up Next empty and the last of the queue's tracks playing.
const ALBUMS_BEFORE_THE_PLAYING: &str = "albums before the playing track";

/// The series whose libraries have more and more albums of one person.
const ALBUMS_OF_ONE_PERSON: &str = "albums of one person";

/// [`ALBUMS_OF_ONE_PERSON`], for the ones that the person has one role on, and
/// for a list that a filter narrows.
const FILTERED_ALBUMS_OF_ONE_PERSON: &str = "albums of one person under a filter";

/// [`ALBUMS_OF_ONE_PERSON`], for the works that the person's page lists, where
/// a read serves their albums too.
const WORKS_OF_ONE_PERSON: &str = "albums of one person, for their listed works";

/// The series whose libraries have a person for whom the catalogs list more and
/// more albums.
const LISTED_ALBUMS: &str = "listed albums of one person";

/// [`LISTED_ALBUMS`], for the section of one of the person's roles.
const FILTERED_LISTED_ALBUMS: &str = "listed albums of one person under a filter";

/// [`LISTED_ALBUMS`], for the works that the person's page lists.
const WORKS_BESIDE_LISTED_ALBUMS: &str = "listed albums of one person, for their listed works";

/// The series whose libraries have a release, a folder to import and a page of a
/// lacked album of more and more tracks, and a page of a lacked work of as many
/// parts.
const TRACKS: &str = "tracks of one release";

/// The series whose libraries more and more people share.
const PEOPLE: &str = "people of the library";

/// Each series of the check.
const SERIES: [&str; 12] = [
    ALBUMS,
    FILTERED_ALBUMS,
    ALBUMS_AFTER_THE_PLAYING,
    ALBUMS_BEFORE_THE_PLAYING,
    ALBUMS_OF_ONE_PERSON,
    FILTERED_ALBUMS_OF_ONE_PERSON,
    WORKS_OF_ONE_PERSON,
    LISTED_ALBUMS,
    FILTERED_LISTED_ALBUMS,
    WORKS_BESIDE_LISTED_ALBUMS,
    TRACKS,
    PEOPLE,
];

/// How many people have the library that is shared: its owner, and the one who
/// asked to join.
const SHARED_BY: usize = 2;

/// How many albums the libraries that have more than the smallest one have,
/// all or one person's. A person has at most as many as the last.
const ALBUM_COUNTS: [usize; 2] = [100, 1_000];

/// How many albums the limit of a statement's cost is for (spec/bae.md §11.12).
/// The check extends the steps of a statement to this many.
const MOST_ALBUMS: usize = 100_000;

/// How many albums the catalogs list for one person in the libraries that list
/// more than the smallest one does: a session musician's lists have thousands.
const LISTED_COUNTS: [usize; 2] = [100, 1_000];

/// How many albums of other people, and how many albums that credit the named
/// person, each library of the series of listed albums has, the smallest one's
/// too: enough for the library to hold a tenth of the most listed albums, half
/// among each. No statement's steps grow with them in the series.
const BESIDE_LISTED: usize = LISTED_COUNTS[1] / 20;

/// How many tracks the named release of such a library has: at most a box
/// set's.
const TRACK_COUNTS: [usize; 2] = [50, 200];

/// What the reads ask of a library, and what plays in it.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Asked {
    /// Whole lists, while a track halfway down the queue plays.
    Whole,
    /// Lists that a filter narrows, or the albums of one of a person's roles.
    Filtered,
    /// The works that a person's page lists, from a read that serves the albums
    /// that the catalogs list too.
    Works,
    /// The queue, while its first track plays and Up Next is empty.
    FirstPlays,
    /// The queue, while its last track plays and Up Next is empty.
    LastPlays,
}

impl Asked {
    /// Each one, those that move the queue last.
    const ALL: [Self; 5] =
        [Self::Whole, Self::Filtered, Self::Works, Self::FirstPlays, Self::LastPlays];

    /// Whether `read` can take other steps for this than for [`Asked::Whole`].
    fn differs_for(self, read: &DeclaredRead) -> bool {
        match self {
            Self::Whole => true,
            Self::Filtered => {
                read.parameters.iter().any(|parameter| values::narrowing(read, parameter).is_some())
            }
            Self::Works => values::lists_albums_or_works(read),
            Self::FirstPlays | Self::LastPlays => read.path.contains("playback"),
        }
    }
}

/// What each statement of some reads or writes took on one library.
type StatementRun = BTreeMap<StatementName, Result<Ran, String>>;

/// What each statement took on one library, for each thing the reads asked.
type LibraryRun = BTreeMap<Asked, StatementRun>;

/// Every read that a crate of the app declares.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: the build hands the test its list of reads as a file"
)]
fn declared_reads() -> Vec<DeclaredRead> {
    let path = std::env::var("BAE_READS").expect("Bazel names the list of reads");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let crates: Vec<Vec<DeclaredRead>> = serde_json::from_str(&text).unwrap();
    crates.into_iter().flatten().collect()
}

/// `reads`, one for each statement: a value can depend on which variant of a
/// read's choice it is for.
fn one_for_each_statement(reads: &[DeclaredRead]) -> Vec<DeclaredRead> {
    let one = |read: &DeclaredRead, statement: &DeclaredStatement| DeclaredRead {
        path: read.path.clone(),
        parameters: read.parameters.clone(),
        statements: vec![statement.clone()],
    };
    reads
        .iter()
        .flat_map(|read| read.statements.iter().map(|statement| one(read, statement)))
        .collect()
}

/// The runs of `reads` on `library`, each for the things asked that it can take
/// other steps for.
async fn run(reads: &[DeclaredRead], library: &GrownLibrary) -> LibraryRun {
    let mut runs = LibraryRun::new();
    for asked in Asked::ALL {
        match asked {
            Asked::Whole | Asked::Filtered | Asked::Works => {}
            Asked::FirstPlays => library.play_alone(0).await,
            Asked::LastPlays => library.play_alone(library.holds.albums - 1).await,
        }
        let differing: Vec<DeclaredRead> =
            reads.iter().filter(|read| asked.differs_for(read)).cloned().collect();
        let ran = library
            .store
            .run_reads_for_test(&differing, STOP_AFTER, |read, parameter| {
                library.value(read, parameter, asked)
            })
            .await
            .unwrap();
        runs.insert(asked, ran);
    }
    runs
}

/// [`run`] on a library that holds `holds`, then what each of `writes` took as
/// the saves ran on it. The saves come last, since they change the library.
async fn run_on(reads: &[DeclaredRead], writes: &[DeclaredWrite], holds: Holds) -> LibraryRun {
    let library = GrownLibrary::holding(holds).await;
    let mut runs = run(reads, &library).await;
    let saved = library.store.run_writes_for_test(writes, saves::save(&library)).await.unwrap();
    runs.get_mut(&Asked::Whole).expect("each run asks for whole lists").extend(saved);
    runs
}

/// [`run`] on the library that two people share, and what each of `writes`
/// took as the removal of a release ran on it.
async fn run_on_shared(
    reads: &[DeclaredRead],
    writes: &[DeclaredWrite],
) -> (LibraryRun, StatementRun) {
    let shared = Shared::new(writes).await;
    (run(reads, &shared.library).await, shared.removal)
}

/// The statements that returned or changed a row in `run`.
fn with_rows(run: &LibraryRun) -> BTreeSet<&StatementName> {
    run.values()
        .flatten()
        .filter(|(_, ran)| ran.as_ref().is_ok_and(|ran| ran.rows > 0))
        .map(|(statement, _)| statement)
        .collect()
}

/// The series `of` of the runs of what `asked` asks, on the smallest library
/// and on the `larger` ones, each with how many it has of what the series
/// grows, and `reaches`, how many of it a library can have. A read that takes
/// the same steps for `asked` as for whole lists is judged by the series of
/// those, and stands here with its run on the smallest library, as each write
/// does in a series of another thing asked.
fn series(
    (of, reaches): (&str, usize),
    asked: Asked,
    (least, smallest): (usize, &LibraryRun),
    larger: &[(usize, LibraryRun)],
) -> Series {
    let store = |size: usize, run: &LibraryRun| {
        let mut ran = smallest[&Asked::Whole].clone();
        ran.extend(run[&asked].clone());
        StoreRun { size, ran }
    };
    let mut stores = vec![store(least, smallest)];
    stores.extend(larger.iter().map(|(size, run)| store(*size, run)));
    Series { of: of.to_string(), reaches, stores }
}

/// The writes that the saves cannot run, since they run as a library is made or
/// joined, before it has an album.
const NOT_RUN: [&str; 3] = [
    "bae_members::profiles::joining::CreateJoiningProfile",
    "bae_members::profiles::joining::MoveProfileCircle",
    "bae_members::profiles::rating_systems::InsertRatingSystems",
];

/// The writes of the app but those in [`NOT_RUN`], as [`declared_reads`] gives
/// its reads.
#[expect(
    clippy::disallowed_methods,
    reason = "file system: the build hands the test its list of writes as a file"
)]
fn declared_writes() -> Vec<DeclaredWrite> {
    let path = std::env::var("BAE_WRITES").expect("Bazel names the list of writes");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("{path}: {error}"));
    let crates: Vec<Vec<DeclaredWrite>> = serde_json::from_str(&text).unwrap();
    let mut writes: Vec<DeclaredWrite> = crates.into_iter().flatten().collect();
    let declared = writes.len();
    writes.retain(|write| !NOT_RUN.contains(&write.path.as_str()));
    assert_eq!(writes.len() + NOT_RUN.len(), declared, "each is one of the app's writes");
    writes
}

/// A library of the series of listed albums, whose person the catalogs list
/// `listed` albums for.
fn listing(listed: usize) -> Holds {
    Holds { listed, albums: BESIDE_LISTED, credits: BESIDE_LISTED, ..Holds::FEW }
}

/// [`run_on`] the libraries that `holds` makes of each of `sizes`.
async fn larger(
    reads: &[DeclaredRead],
    writes: &[DeclaredWrite],
    sizes: [usize; 2],
    holds: fn(usize) -> Holds,
) -> [(usize, LibraryRun); 2] {
    let [small, large] = sizes;
    let of = |size| run_on(reads, writes, holds(size));
    let runs = tokio::join!(of(small), of(large));
    [(small, runs.0), (large, runs.1)]
}

/// Fail for what `part`, some of the series of the check, shows of `reads` and
/// `writes`. `smallest` is the run on the library of [`Holds::FEW`].
///
/// coven judges, over the series it is given, whether a statement returns or
/// changes a row at all and whether an allowance is needed. A part has only
/// some of the series, so it leaves to another test what it can't see.
fn judge(reads: &[DeclaredRead], writes: &[DeclaredWrite], part: &[Series], smallest: &LibraryRun) {
    let has_rows = with_rows(smallest);
    let in_part = |of: &str| part.iter().any(|series| series.of == of);
    let left_to_another = |failure: &GrowthFailure| match failure {
        // The test of the people says it: its two libraries are the smallest
        // and the shared one, which together give each statement its row. Its
        // series has the smallest one's run of whole lists alone, and the test
        // of the albums judges the other runs there.
        GrowthFailure::NoRows { statement } => !in_part(PEOPLE) || has_rows.contains(statement),
        // The test of the series that grows `of` says whether it is needed.
        GrowthFailure::NeedlessAllowance { allows: Allows::GrowthWith(of), .. } => {
            !in_part(of) && SERIES.contains(of)
        }
        // A statement takes more than the most steps on the libraries of the
        // most albums, so their test says whether each still does.
        GrowthFailure::NeedlessAllowance { allows: Allows::MoreSteps, .. } => !in_part(ALBUMS),
        _ => false,
    };
    let statements = reads
        .iter()
        .flat_map(DeclaredRead::statement_names)
        .chain(writes.iter().map(DeclaredWrite::name));
    let found: Vec<String> = failures(statements, part, MOST_STEPS, &allowances::allowances())
        .iter()
        .filter(|failure| !left_to_another(failure))
        .map(ToString::to_string)
        .collect();
    assert!(found.is_empty(), "{} failures:\n{}", found.len(), found.join("\n"));
}

#[tokio::test(flavor = "multi_thread")]
async fn no_read_and_no_save_costs_more_as_the_albums_grow() {
    let reads = &one_for_each_statement(&declared_reads());
    let writes = &declared_writes();
    let (smallest, albums, credits) = tokio::join!(
        run_on(reads, writes, Holds::FEW),
        larger(reads, writes, ALBUM_COUNTS, |albums| Holds { albums, ..Holds::FEW }),
        larger(reads, writes, ALBUM_COUNTS, |credits| Holds { credits, ..Holds::FEW }),
    );
    let few = (Holds::EACH, &smallest);
    let part = [
        series((ALBUMS, MOST_ALBUMS), Asked::Whole, few, &albums),
        series((FILTERED_ALBUMS, MOST_ALBUMS), Asked::Filtered, few, &albums),
        series((ALBUMS_AFTER_THE_PLAYING, MOST_ALBUMS), Asked::FirstPlays, few, &albums),
        series((ALBUMS_BEFORE_THE_PLAYING, MOST_ALBUMS), Asked::LastPlays, few, &albums),
        series((ALBUMS_OF_ONE_PERSON, ALBUM_COUNTS[1]), Asked::Whole, few, &credits),
        series((FILTERED_ALBUMS_OF_ONE_PERSON, ALBUM_COUNTS[1]), Asked::Filtered, few, &credits),
        series((WORKS_OF_ONE_PERSON, ALBUM_COUNTS[1]), Asked::Works, few, &credits),
    ];
    judge(reads, writes, &part, &smallest);
}

#[tokio::test(flavor = "multi_thread")]
async fn no_read_and_no_save_costs_more_as_a_release_or_a_persons_lists_grow() {
    let reads = &one_for_each_statement(&declared_reads());
    let writes = &declared_writes();
    let (smallest, tracks, least_listed, listed) = tokio::join!(
        run_on(reads, writes, Holds::FEW),
        larger(reads, writes, TRACK_COUNTS, |tracks| Holds { tracks, ..Holds::FEW }),
        run_on(reads, writes, listing(Holds::EACH)),
        larger(reads, writes, LISTED_COUNTS, listing),
    );
    let few = (Holds::EACH, &smallest);
    let few_listed = (Holds::EACH, &least_listed);
    let part = [
        series((TRACKS, TRACK_COUNTS[1]), Asked::Whole, few, &tracks),
        series((LISTED_ALBUMS, LISTED_COUNTS[1]), Asked::Whole, few_listed, &listed),
        series((FILTERED_LISTED_ALBUMS, LISTED_COUNTS[1]), Asked::Filtered, few_listed, &listed),
        series((WORKS_BESIDE_LISTED_ALBUMS, LISTED_COUNTS[1]), Asked::Works, few_listed, &listed),
    ];
    judge(reads, writes, &part, &smallest);
}

// The shared library's store runs its sync on other threads.
#[tokio::test(flavor = "multi_thread")]
async fn no_read_and_no_save_costs_more_as_more_people_share_the_library() {
    let reads = &one_for_each_statement(&declared_reads());
    let writes = &declared_writes();
    let (smallest, (mut shared, removal)) =
        tokio::join!(run_on(reads, writes, Holds::FEW), run_on_shared(reads, writes));
    // The removal ran on a nearly empty library, so its work doesn't compare
    // with that of the smallest library's saves. The shared library's run takes
    // from it the statements that those saves change no row with.
    let changed = with_rows(&smallest);
    let removal = removal.into_iter().filter(|(statement, _)| !changed.contains(statement));
    shared.get_mut(&Asked::Whole).expect("each run asks for whole lists").extend(removal);
    let part = [series((PEOPLE, SHARED_BY), Asked::Whole, (1, &smallest), &[(SHARED_BY, shared)])];
    judge(reads, writes, &part, &smallest);
}
