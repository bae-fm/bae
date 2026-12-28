use super::*;

/// A run's share is in the shares from its first report until the run ends.
#[test]
fn a_run_s_share_goes_as_the_run_ends() {
    let shares = RunningShares::new(ShownRun::LastStarted);
    let mut watch = shares.watch();
    let first = shares.run("release-1");
    let second = shares.run("release-2");
    assert!(watch.shares().is_empty(), "a run that has reported nothing has no share");

    first.reached(0.25);
    second.reached(0.5);
    assert_eq!(watch.shares(), HashMap::from([("release-1", 0.25), ("release-2", 0.5)]));

    drop(first);
    assert_eq!(watch.shares(), HashMap::from([("release-2", 0.5)]));
}

/// With two runs at one key, the run that started last shows, and the one
/// before it shows again once that one ends.
#[test]
fn the_run_that_started_last_shows() {
    let shares = RunningShares::new(ShownRun::LastStarted);
    let mut watch = shares.watch_key("track");
    let first = shares.run("track");
    let second = shares.run("track");
    second.reached(0.0);
    first.reached(0.8);
    assert_eq!(watch.share(), Some(0.0));

    drop(second);
    assert_eq!(watch.share(), Some(0.8));
}

/// With two runs at one key, the one that has come furthest shows, and a run
/// that has reported nothing hides none of it.
#[test]
fn the_run_that_has_come_furthest_shows() {
    let shares = RunningShares::new(ShownRun::Furthest);
    let mut watch = shares.watch_key("file");
    let first = shares.run("file");
    first.reached(0.6);
    let joined = shares.run("file");
    assert_eq!(watch.share(), Some(0.6));

    joined.reached(0.2);
    assert_eq!(watch.share(), Some(0.6));

    drop(first);
    assert_eq!(watch.share(), Some(0.2));
}

/// A run that reports past its total reads as done.
#[test]
fn a_share_past_the_total_reads_as_done() {
    let shares = RunningShares::new(ShownRun::LastStarted);
    let mut watch = shares.watch_key("track");
    let run = shares.run("track");
    run.reached(1.25);
    assert_eq!(watch.share(), Some(1.0));
}
