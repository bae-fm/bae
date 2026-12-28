//! The rules a motion of a scrolled view keeps, as checks of the frames it
//! shows. Each check returns what breaks its rule, one line for each problem.

use crate::{BridgeFrame, BridgeRect};

/// How far a place that a frame shows may be from the one that the spring
/// gives at that frame: what the spring has still to go as it rests, and what
/// rounding to pixels adds.
pub const PATH_SLACK: f64 = 3.;

/// The problem with `shares` that are not one for each of `frames` frames.
pub fn one_share_for_each_frame(shares: &[f64], frames: usize) -> Option<String> {
    (shares.len() != frames).then(|| format!("{} shares for {frames} frames", shares.len()))
}

/// The view never scrolls before its content's start or past its end.
#[uniffi::export(name = "bridge_motion_scroll_inside_content")]
pub fn scroll_inside_content(frames: &[BridgeFrame]) -> Vec<String> {
    frames
        .iter()
        .enumerate()
        .filter_map(|(index, frame)| {
            let end = (frame.content_height - frame.view_height).max(0.);
            let offset = frame.offset;
            (offset < -0.5 || offset > end + 0.5)
                .then(|| format!("frame {index}: the offset {offset} is outside 0 to {end}"))
        })
        .collect()
}

/// The held item stands in view, between its top `before` the change and its
/// top `after` it, on every frame.
#[uniffi::export(name = "bridge_motion_held_item_stays")]
pub fn held_item_stays(
    frames: &[BridgeFrame],
    held: &str,
    before: &BridgeFrame,
    after: &BridgeFrame,
) -> Vec<String> {
    let (Some(start), Some(end)) = (before.items.get(held), after.items.get(held)) else {
        return vec![format!("{held} is not drawn both before and after the change")];
    };
    let (start, end) = (start.rect.top, end.rect.top);
    let (low, high) = (start.min(end) - 1., start.max(end) + 1.);
    frames
        .iter()
        .enumerate()
        .filter_map(|(index, frame)| {
            let Some(item) = frame.items.get(held).filter(|item| frame.shows(item.rect)) else {
                return Some(format!("frame {index}: {held} is out of view"));
            };
            let top = item.rect.top;
            (top < low || top > high)
                .then(|| format!("frame {index}: {held} at {top}, not {start} to {end}"))
        })
        .collect()
}

/// Every item drawn both `before` and `after` a change stands, on each frame,
/// on the straight path between its two places, as far along it as `shares`
/// says the change has come at that frame: 0 at its place before, 1 at its
/// place after. The share is what moves the item, such as a spring or the side
/// pane.
#[uniffi::export(name = "bridge_motion_items_follow_path")]
pub fn items_follow_path(
    frames: &[BridgeFrame],
    before: &BridgeFrame,
    after: &BridgeFrame,
    shares: &[f64],
) -> Vec<String> {
    if let Some(problem) = one_share_for_each_frame(shares, frames.len()) {
        return vec![problem];
    }
    let mut problems = Vec::new();
    for (name, start) in before.items_by_name() {
        let Some(end) = after.items.get(name) else { continue };
        for (index, (frame, share)) in frames.iter().zip(shares).enumerate() {
            let Some(item) = frame.items.get(name) else {
                problems.push(format!("frame {index}: {name} is not drawn"));
                continue;
            };
            let along = |from: f64, to: f64| from + (to - from) * share;
            let due = BridgeRect {
                left: along(start.rect.left, end.rect.left),
                top: along(start.rect.top, end.rect.top),
                width: along(start.rect.width, end.rect.width),
                height: along(start.rect.height, end.rect.height),
            };
            let off = item.rect.distance(due);
            if off > PATH_SLACK {
                problems.push(format!(
                    "frame {index}: {name} stands {off} off its path at {share} of the way, at \
                     {:?} and not {due:?}",
                    item.rect
                ));
            }
        }
    }
    problems
}

/// Each item whose middle is in view paints in every frame, as opaque as it
/// does at `rest` when `rest` draws it.
pub fn items_paint(frames: &[BridgeFrame], rest: &BridgeFrame) -> Vec<String> {
    let mut problems = Vec::new();
    for (index, frame) in frames.iter().enumerate() {
        for (name, item) in frame.items_by_name() {
            if !frame.shows_middle(item.rect) {
                continue;
            }
            let at_rest = rest.items.get(name).map_or(item.opacity, |item| item.opacity);
            if item.opacity <= 0. || item.opacity != at_rest {
                problems.push(format!("frame {index}: {name} paints {}", item.opacity));
            }
        }
    }
    problems
}

/// No item moves as the motion comes to rest, judged on frames one display
/// frame apart: the last frame that shows an item short of its place has it
/// within two points of it, one that the spring has still to go and one that
/// rounding to pixels adds.
pub fn rest_moves_nothing(frames: &[BridgeFrame]) -> Vec<String> {
    let Some(rest) = frames.last() else {
        return vec!["the motion has no frames".into()];
    };
    let mut problems = Vec::new();
    for (name, end) in rest.items_by_name() {
        let places = frames.iter().rev().filter_map(|frame| frame.items.get(name));
        let Some(last) = { places }.find(|item| item.rect != end.rect) else { continue };
        let moved = last.rect.distance(end.rect);
        if moved > 2. {
            problems.push(format!("{name} moves {moved} as it comes to rest"));
        }
    }
    problems
}
