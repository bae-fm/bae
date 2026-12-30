//! The count of the folders that whole-folder passes have read.

use super::*;
use std::collections::HashSet;

fn count(read: u32, listed: u32) -> FolderCount {
    FolderCount { read, listed }
}

/// The counts of `roots`, each under its path, summed as `total`.
fn counts(roots: &[(&str, FolderCount)], total: Option<FolderCount>) -> ScanCounts {
    ScanCounts {
        roots: roots.iter().map(|(root, count)| (PathBuf::from(root), *count)).collect(),
        total,
    }
}

/// The paths the coordinator holds as scanning.
fn scanning(roots: &[&str]) -> HashSet<PathBuf> {
    roots.iter().map(PathBuf::from).collect()
}

/// A root that ends stays in the sum while another is scanning, so the sum
/// does not fall as one ends; the next scan after both ended starts the sum
/// again.
#[test]
fn a_root_that_ends_stays_in_the_sum_until_none_is_scanning() {
    let counter = ScanCounter::new();
    let mut watch = counter.watch();
    counter.scanning(scanning(&["/first", "/second"]));
    let first = counter.begin(Path::new("/first"));
    let second = counter.begin(Path::new("/second"));
    assert_eq!(watch.counts(), counts(&[], None));

    first.listed(2);
    second.listed(3);
    first.read(2);
    first.finished();
    counter.scanning(scanning(&["/second"]));
    second.read(1);
    assert_eq!(
        watch.counts(),
        counts(&[("/first", count(2, 2)), ("/second", count(1, 3))], Some(count(3, 5)))
    );

    second.read(2);
    second.finished();
    counter.scanning(scanning(&[]));
    counter.scanning(scanning(&["/third"]));
    assert_eq!(watch.counts(), counts(&[], None));
    let third = counter.begin(Path::new("/third"));
    third.listed(1);
    assert_eq!(watch.counts(), counts(&[("/third", count(0, 1))], Some(count(0, 1))));
}

/// A root whose pass is cancelled and owed again stays held as scanning, so
/// the root that ended beside it stays in the sum while no pass reads either.
#[test]
fn a_root_that_restarts_keeps_the_ended_root_in_the_sum() {
    let counter = ScanCounter::new();
    let mut watch = counter.watch();
    counter.scanning(scanning(&["/first", "/second"]));
    let first = counter.begin(Path::new("/first"));
    let second = counter.begin(Path::new("/second"));
    first.listed(4);
    second.listed(2);
    first.read(3);
    second.read(2);
    second.finished();
    counter.scanning(scanning(&["/first"]));

    drop(first);
    assert_eq!(watch.counts(), counts(&[("/second", count(2, 2))], Some(count(2, 2))));

    let again = counter.begin(Path::new("/first"));
    again.listed(4);
    assert_eq!(
        watch.counts(),
        counts(&[("/first", count(0, 4)), ("/second", count(2, 2))], Some(count(2, 6)))
    );
}

/// A root that ended and is held as scanning again, as when the person removes
/// its folder or a scan of it is owed, takes its old count out.
#[test]
fn a_root_scanning_again_takes_its_old_count_out() {
    let counter = ScanCounter::new();
    let mut watch = counter.watch();
    counter.scanning(scanning(&["/first", "/second"]));
    let first = counter.begin(Path::new("/first"));
    let _second = counter.begin(Path::new("/second"));
    first.listed(4);
    first.read(4);
    first.finished();
    counter.scanning(scanning(&["/second"]));
    assert_eq!(watch.counts(), counts(&[("/first", count(4, 4))], Some(count(4, 4))));

    counter.scanning(scanning(&["/first", "/second"]));
    assert_eq!(watch.counts(), counts(&[], None));
}

/// A root with no folder in it adds nothing to show.
#[test]
fn a_root_with_no_folder_is_not_counted() {
    let counter = ScanCounter::new();
    let mut watch = counter.watch();
    let empty = counter.begin(Path::new("/empty"));
    empty.listed(0);
    assert_eq!(watch.counts(), counts(&[], None));
}

/// A scan runs from the first root held as scanning until none is.
#[tokio::test]
async fn a_scan_runs_while_a_root_is_scanning() {
    let counter = ScanCounter::new();
    let mut running = counter.watch_running();
    assert!(running.until(false).await);
    counter.scanning(scanning(&["/first", "/second"]));
    assert!(running.until(true).await);
    counter.scanning(scanning(&["/second"]));
    assert!(running.until(true).await);
    counter.scanning(scanning(&[]));
    assert!(running.until(false).await);
}
