use super::*;
use notify::event::{CreateKind, Flag};
use notify::EventKind;

fn created(path: impl Into<PathBuf>) -> Event {
    Event::new(EventKind::Create(CreateKind::File)).add_path(path.into())
}

fn lost_track(path: Option<&str>) -> Event {
    let event = Event::new(EventKind::Other).set_flag(Flag::Rescan);
    match path {
        Some(path) => event.add_path(PathBuf::from(path)),
        None => event,
    }
}

fn paths(batches: &[Vec<Event>]) -> Vec<Vec<String>> {
    let mut paths: Vec<Vec<String>> = batches
        .iter()
        .map(|batch| {
            let mut paths: Vec<String> = batch
                .iter()
                .flat_map(|event| &event.paths)
                .map(|path| path.to_string_lossy().into_owned())
                .collect();
            paths.sort();
            paths
        })
        .collect();
    paths.sort();
    paths
}

fn root() -> WatchedRoot {
    WatchedRoot { path: PathBuf::from("/music"), resolved: PathBuf::from("/music") }
}

/// A folder still being written to is held back; one that went quiet
/// goes out alone.
#[test]
fn each_folder_goes_out_once_it_is_quiet_and_not_before() {
    let mut batches = WatchBatches::new();
    let start = Instant::now();
    batches.add(&root(), created("/music/One/01.flac"), start);
    batches.add(&root(), created("/music/Two/01.flac"), start);
    batches.add(&root(), created("/music/Two/02.flac"), start + QUIET / 2);

    assert!(batches.take_quiet(start + QUIET / 2).is_empty());
    assert_eq!(
        paths(&batches.take_quiet(start + QUIET)),
        vec![vec!["/music/One/01.flac".to_string()]]
    );
    assert_eq!(
        paths(&batches.take_quiet(start + QUIET / 2 + QUIET)),
        vec![vec!["/music/Two/01.flac".to_string(), "/music/Two/02.flac".to_string()]]
    );
}

/// Every lost-track event is kept, each under the folder it names: none
/// replaces another.
#[test]
fn every_lost_track_event_is_kept() {
    let mut batches = WatchBatches::new();
    let start = Instant::now();
    batches.add(&root(), lost_track(Some("/music/One")), start);
    batches.add(&root(), lost_track(Some("/music/Two/Disc 1")), start);

    assert_eq!(
        paths(&batches.take_quiet(start + QUIET)),
        vec![vec!["/music/One".to_string()], vec!["/music/Two/Disc 1".to_string()]]
    );
}

/// A lost-track event naming no path, or a path holding the root, reads
/// the root: it goes out naming the root, with the folders under it.
#[test]
fn losing_track_of_the_whole_root_names_the_root() {
    for event in [lost_track(None), lost_track(Some("/"))] {
        let mut batches = WatchBatches::new();
        let start = Instant::now();
        batches.add(&root(), created("/music/One/01.flac"), start);
        batches.add(&root(), event, start);

        let taken = batches.take_quiet(start + QUIET);
        assert_eq!(taken.len(), 1);
        assert_eq!(
            paths(&taken),
            vec![vec!["/music".to_string(), "/music/One/01.flac".to_string()]]
        );
        assert!(taken[0].iter().any(|event| event.need_rescan()));
    }
}

/// A root reached through a symlink can lose track at a folder above where it
/// resolves to: the root is read, named as it is stored.
#[test]
fn losing_track_above_where_a_root_resolves_to_names_the_root() {
    let root = WatchedRoot {
        path: PathBuf::from("/var/music"),
        resolved: PathBuf::from("/private/var/music"),
    };
    let mut batches = WatchBatches::new();
    let start = Instant::now();
    batches.add(&root, lost_track(Some("/private/var")), start);

    let taken = batches.take_quiet(start + QUIET);
    assert_eq!(paths(&taken), vec![vec!["/var/music".to_string()]]);
    assert!(taken[0][0].need_rescan());
}
