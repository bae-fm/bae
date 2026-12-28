//! What each read of bae costs, and whether it costs more as the library holds
//! more of what the read does not return (spec/bae.md §11.12).
//!
//! The build lists every read that every crate declares (`//scripts:reads`),
//! so a new read is measured with no one adding it here. Each runs on
//! libraries that differ in one count, and the test counts SQLite's steps,
//! which are the same on a slow computer and a busy one. A read fails when it
//! takes more than [`MOST_STEPS`], when it would on a library of
//! [`MOST_ALBUMS`], when its steps grow faster than the rows it returns, and
//! when it returns no row for the values the test gives it. A read that has a
//! reason to do one of these has an entry in [`allowances`], and an entry that
//! its read does not need fails the test.
//!
//! The reads run on each library more than once ([`Asked`]): a list that a
//! filter narrows, or a queue whose last track plays, can make SQLite pass
//! every row to find a few.

mod allowances;
mod extras;
mod folders;
mod library;
mod lookups;
mod playing;
mod shared;
mod values;

use coven::growth::{
    failures, DeclaredRead, DeclaredStatement, Ran, Series, StatementName, StoreRun,
};
use library::{GrownLibrary, Holds};
use shared::Shared;
use std::collections::BTreeMap;

/// The most steps a read may take: about 15 ms of SQLite's work on an Apple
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

/// The series whose libraries have a release, and a folder to import, of more
/// and more tracks.
const TRACKS: &str = "tracks of one release";

/// The series whose libraries more and more people share.
const PEOPLE: &str = "people of the library";

/// How many people have the library that is shared: its owner, and the one who
/// asked to join.
const SHARED_BY: usize = 2;

/// How many albums the libraries that have more than the smallest one have,
/// all or one person's. A person has at most as many as the last.
const ALBUM_COUNTS: [usize; 2] = [100, 1_000];

/// How many albums the limit of a read's cost is for (spec/bae.md §11.12). The
/// check extends the steps of a read to this many.
const MOST_ALBUMS: usize = 100_000;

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
    /// The queue, while its first track plays and Up Next is empty.
    FirstPlays,
    /// The queue, while its last track plays and Up Next is empty.
    LastPlays,
}

impl Asked {
    /// Each one, those that move the queue last.
    const ALL: [Self; 4] = [Self::Whole, Self::Filtered, Self::FirstPlays, Self::LastPlays];

    /// Whether `read` can take other steps for this than for [`Asked::Whole`].
    fn differs_for(self, read: &DeclaredRead) -> bool {
        match self {
            Self::Whole => true,
            Self::Filtered => {
                read.parameters.iter().any(|parameter| values::narrowing(read, parameter).is_some())
            }
            Self::FirstPlays | Self::LastPlays => read.path.contains("playback"),
        }
    }
}

/// What each statement took on one library, for each thing the reads asked.
type LibraryRun = BTreeMap<Asked, BTreeMap<StatementName, Result<Ran, String>>>;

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
            Asked::Whole | Asked::Filtered => {}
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

/// [`run`] on a library that holds `holds`.
async fn run_on(reads: &[DeclaredRead], holds: Holds) -> LibraryRun {
    run(reads, &GrownLibrary::holding(holds).await).await
}

/// [`run`] on the library that two people share.
async fn run_on_shared(reads: &[DeclaredRead]) -> LibraryRun {
    run(reads, &Shared::new().await.library).await
}

/// The series `of` of the runs of what `asked` asks, on the smallest library
/// and on the `larger` ones, each with how many it has of what the series
/// grows, and `reaches`, how many of it a library can have. A read that takes
/// the same steps for `asked` as for whole lists is judged by the series of
/// those, and stands here with its run on the smallest library.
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

// The shared library's store runs its sync on other threads.
#[tokio::test(flavor = "multi_thread")]
async fn no_read_costs_more_as_the_library_grows() {
    let reads = &one_for_each_statement(&declared_reads());
    let larger = |sizes: [usize; 2], holds: fn(usize) -> Holds| async move {
        let [small, large] = sizes;
        let runs = tokio::join!(run_on(reads, holds(small)), run_on(reads, holds(large)));
        [(small, runs.0), (large, runs.1)]
    };
    let (smallest, albums, tracks, credits, shared) = tokio::join!(
        run_on(reads, Holds::FEW),
        larger(ALBUM_COUNTS, |albums| Holds { albums, ..Holds::FEW }),
        larger(TRACK_COUNTS, |tracks| Holds { tracks, ..Holds::FEW }),
        larger(ALBUM_COUNTS, |credits| Holds { credits, ..Holds::FEW }),
        run_on_shared(reads),
    );
    let few = (Holds::EACH, &smallest);
    let all = [
        series((ALBUMS, MOST_ALBUMS), Asked::Whole, few, &albums),
        series((FILTERED_ALBUMS, MOST_ALBUMS), Asked::Filtered, few, &albums),
        series((ALBUMS_AFTER_THE_PLAYING, MOST_ALBUMS), Asked::FirstPlays, few, &albums),
        series((ALBUMS_BEFORE_THE_PLAYING, MOST_ALBUMS), Asked::LastPlays, few, &albums),
        series((TRACKS, TRACK_COUNTS[1]), Asked::Whole, few, &tracks),
        series((ALBUMS_OF_ONE_PERSON, ALBUM_COUNTS[1]), Asked::Whole, few, &credits),
        series((FILTERED_ALBUMS_OF_ONE_PERSON, ALBUM_COUNTS[1]), Asked::Filtered, few, &credits),
        series((PEOPLE, SHARED_BY), Asked::Whole, (1, &smallest), &[(SHARED_BY, shared)]),
    ];
    let statements = reads.iter().flat_map(DeclaredRead::statement_names);
    let found: Vec<String> = failures(statements, &all, MOST_STEPS, &allowances::allowances())
        .iter()
        .map(ToString::to_string)
        .collect();
    assert!(found.is_empty(), "{} failures:\n{}", found.len(), found.join("\n"));
}
