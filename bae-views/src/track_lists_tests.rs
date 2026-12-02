use super::*;

fn ids(names: &[&str]) -> Vec<String> {
    names.iter().map(|name| name.to_string()).collect()
}

/// A range runs from the anchor to the target in the list's order, whichever
/// comes first, and lists a track that two rows show once.
#[test]
fn a_range_runs_from_the_anchor_to_the_target_in_list_order() {
    let list = ids(&["c", "a", "d", "a", "b"]);
    assert_eq!(range_between(&list, "a", "b"), ids(&["a", "d", "b"]));
    assert_eq!(range_between(&list, "b", "c"), ids(&["c", "a", "d", "b"]));
    assert_eq!(range_between(&list, "d", "d"), ids(&["d"]));
}

/// A list that lacks the anchor gives the target alone, and one that lacks the
/// target gives nothing.
#[test]
fn a_range_with_a_track_the_list_lacks_gives_the_target_or_nothing() {
    let list = ids(&["a", "b"]);
    assert_eq!(range_between(&list, "z", "b"), ids(&["b"]));
    assert_eq!(range_between(&list, "a", "z"), Vec::<String>::new());
}

/// Picked tracks come in the list's order, a track in two rows once, and a pick
/// the list lacks is not among them.
#[test]
fn picked_tracks_follow_the_list_and_leave_out_the_picks_it_lacks() {
    let list = ids(&["c", "a", "d", "a", "b"]);
    let picked = picked_in_list_order(&list, &ids(&["b", "y", "a", "x", "y", "c"]));
    assert_eq!(picked, ids(&["c", "a", "b"]));
}
