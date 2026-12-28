//! The count of the folders that whole-folder passes have read.

use super::*;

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

/// A root that ends stays in the sum while another is read, so the sum does
/// not fall as one ends; the next pass after both ended starts the sum again.
#[test]
fn a_root_that_ends_stays_in_the_sum_until_none_is_read() {
    let counter = ScanCounter::new();
    let mut watch = counter.watch();
    let first = counter.begin(Path::new("/first"));
    let second = counter.begin(Path::new("/second"));
    assert_eq!(watch.counts(), counts(&[], None));

    first.listed(2);
    second.listed(3);
    first.read(2);
    first.finished();
    second.read(1);
    assert_eq!(
        watch.counts(),
        counts(&[("/first", count(2, 2)), ("/second", count(1, 3))], Some(count(3, 5)))
    );

    second.read(2);
    second.finished();
    let third = counter.begin(Path::new("/third"));
    third.listed(1);
    assert_eq!(watch.counts(), counts(&[("/third", count(0, 1))], Some(count(0, 1))));
}

/// A pass that fails or is cancelled takes its root's count out, and the
/// root's next pass counts it from the beginning beside what the others read.
#[test]
fn a_pass_that_ends_unfinished_takes_its_count_out() {
    let counter = ScanCounter::new();
    let mut watch = counter.watch();
    let first = counter.begin(Path::new("/first"));
    let second = counter.begin(Path::new("/second"));
    first.listed(4);
    second.listed(4);
    first.read(3);
    second.read(1);

    drop(first);
    assert_eq!(watch.counts(), counts(&[("/second", count(1, 4))], Some(count(1, 4))));

    let again = counter.begin(Path::new("/first"));
    again.listed(4);
    assert_eq!(
        watch.counts(),
        counts(&[("/first", count(0, 4)), ("/second", count(1, 4))], Some(count(1, 8)))
    );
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
