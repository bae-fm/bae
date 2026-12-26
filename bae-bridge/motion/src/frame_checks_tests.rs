use crate::{
    frame_checks::{
        held_item_stays, items_follow_path, items_paint, rest_moves_nothing, scroll_inside_content,
    },
    BridgeFrame, BridgeFrameItem, BridgeRect,
};

/// A frame of an 800 by 600 view that draws the `items`, each a 200 point
/// square at its left and top.
fn frame(items: &[(&str, f64, f64)]) -> BridgeFrame {
    BridgeFrame {
        offset: 0.,
        content_height: 900.,
        view_width: 800.,
        view_height: 600.,
        items: items
            .iter()
            .map(|(name, left, top)| {
                let rect = BridgeRect { left: *left, top: *top, width: 200., height: 200. };
                (name.to_string(), BridgeFrameItem { rect, opacity: 1. })
            })
            .collect(),
    }
}

#[test]
fn the_scroll_stays_inside_the_content() {
    let at = |offset| BridgeFrame { offset, ..frame(&[]) };
    assert_eq!(scroll_inside_content(&[at(0.), at(300.)]), [""; 0]);
    assert_eq!(scroll_inside_content(&[at(-1.), at(301.)]).len(), 2);
}

#[test]
fn the_held_item_stays() {
    let at = |top| frame(&[("a", 0., top)]);
    let (before, after) = (at(100.), at(140.));
    assert_eq!(held_item_stays(&[at(120.)], "a", &before, &after), [""; 0]);
    assert_eq!(held_item_stays(&[at(90.)], "a", &before, &after).len(), 1);
    assert_eq!(held_item_stays(&[frame(&[])], "a", &before, &after), ["frame 0: a is out of view"]);
}

#[test]
fn items_follow_the_path_as_far_as_the_motion_has_come() {
    let at = |left| frame(&[("a", left, 0.)]);
    let (before, after) = (at(0.), at(100.));
    let frames = [at(25.), at(75.)];
    assert_eq!(items_follow_path(&frames, &before, &after, &[0.25, 0.75]), [""; 0]);
    let jumps = [at(100.), at(100.)];
    assert_eq!(items_follow_path(&jumps, &before, &after, &[0.25, 0.75]).len(), 2);
    let lost = [frame(&[])];
    assert_eq!(items_follow_path(&lost, &before, &after, &[0.5]), ["frame 0: a is not drawn"]);
}

#[test]
fn items_paint_as_at_rest() {
    let rest = frame(&[("a", 0., 0.)]);
    assert_eq!(items_paint(std::slice::from_ref(&rest), &rest), [""; 0]);
    let mut faded = rest.clone();
    faded.items.get_mut("a").expect("the frame draws a").opacity = 0.5;
    assert_eq!(items_paint(&[faded], &rest), ["frame 0: a paints 0.5"]);
}

#[test]
fn nothing_moves_as_a_motion_rests() {
    let at = |top| frame(&[("a", 0., top)]);
    assert_eq!(rest_moves_nothing(&[at(40.), at(1.), at(0.)]), [""; 0]);
    assert_eq!(rest_moves_nothing(&[at(40.), at(10.), at(0.)]), ["a moves 10 as it comes to rest"]);
}
