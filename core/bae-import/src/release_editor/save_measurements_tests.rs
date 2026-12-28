use super::*;

/// A save's share is in the counts from its first measure until the save ends,
/// whether it succeeds or not.
#[test]
fn a_save_s_share_goes_as_the_save_ends() {
    let measurements = SaveMeasurements::new();
    let mut watch = measurements.watch();
    let first = measurements.measure("release-1");
    let second = measurements.measure("release-2");
    assert!(watch.shares().is_empty(), "a save that has measured nothing has no share");

    first.measured(0.25);
    second.measured(0.5);
    assert_eq!(
        watch.shares(),
        HashMap::from([("release-1".to_string(), 0.25), ("release-2".to_string(), 0.5)])
    );

    drop(first);
    assert_eq!(watch.shares(), HashMap::from([("release-2".to_string(), 0.5)]));
}
