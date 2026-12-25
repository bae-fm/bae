//! The rules the grid's motions keep, as checks of the frames they show. Each
//! check returns what breaks its rule, one line for each problem.

use std::{collections::BTreeSet, f64::consts::PI};

use crate::{
    layout::SIDE_INSET, BridgeAlbumGridFrame, BridgeAlbumGridRect, BridgeAlbumGridSpring,
    ALBUM_GRID_ROW_GAP,
};

/// The grid never scrolls before its content's start or past its end.
#[uniffi::export(name = "bridge_album_grid_scroll_inside_content")]
pub fn scroll_inside_content(frames: &[BridgeAlbumGridFrame]) -> Vec<String> {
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

/// No frame draws two cards over each other. This holds for a change that
/// keeps each card in its row, not for one that moves cards between rows.
#[uniffi::export(name = "bridge_album_grid_cards_in_own_rows")]
pub fn cards_in_own_rows(frames: &[BridgeAlbumGridFrame]) -> Vec<String> {
    let mut problems = Vec::new();
    for (index, frame) in frames.iter().enumerate() {
        let cards = frame.cards_by_name();
        for (at, (name, card)) in cards.iter().enumerate() {
            // Two cards can touch where rounding puts them.
            let rect = card.rect;
            let inner = BridgeAlbumGridRect {
                left: rect.left + 1.,
                top: rect.top + 1.,
                width: rect.width - 2.,
                height: rect.height - 2.,
            };
            for (other, over) in &cards[at + 1..] {
                if inner.overlaps(over.rect) {
                    problems.push(format!("frame {index}: {other} over {name}"));
                }
            }
        }
    }
    problems
}

/// The held card stands in view, between its top `before` the change and its
/// top `after` it, on every frame.
#[uniffi::export(name = "bridge_album_grid_held_card_stays")]
pub fn held_card_stays(
    frames: &[BridgeAlbumGridFrame],
    held: &str,
    before: &BridgeAlbumGridFrame,
    after: &BridgeAlbumGridFrame,
) -> Vec<String> {
    let (Some(start), Some(end)) = (before.cards.get(held), after.cards.get(held)) else {
        return vec![format!("{held} is not drawn both before and after the change")];
    };
    let (start, end) = (start.rect.top, end.rect.top);
    let (low, high) = (start.min(end) - 1., start.max(end) + 1.);
    frames
        .iter()
        .enumerate()
        .filter_map(|(index, frame)| {
            let Some(card) = frame.cards.get(held).filter(|card| frame.shows(card.rect)) else {
                return Some(format!("frame {index}: {held} is out of view"));
            };
            let top = card.rect.top;
            (top < low || top > high)
                .then(|| format!("frame {index}: {held} at {top}, not {start} to {end}"))
        })
        .collect()
}

/// Every card drawn both `before` and `after` a change stands, on each frame,
/// on the straight path between its two places, as far along it as `shares`
/// says the change has come at that frame: 0 at its place before, 1 at its
/// place after. The share is what moves the card, such as a spring or the side
/// pane.
#[uniffi::export(name = "bridge_album_grid_cards_follow_path")]
pub fn cards_follow_path(
    frames: &[BridgeAlbumGridFrame],
    before: &BridgeAlbumGridFrame,
    after: &BridgeAlbumGridFrame,
    shares: &[f64],
) -> Vec<String> {
    if shares.len() != frames.len() {
        return vec![format!("{} shares for {} frames", shares.len(), frames.len())];
    }
    let mut problems = Vec::new();
    for (name, start) in before.cards_by_name() {
        let Some(end) = after.cards.get(name) else { continue };
        for (index, (frame, share)) in frames.iter().zip(shares).enumerate() {
            let Some(card) = frame.cards.get(name) else {
                problems.push(format!("frame {index}: {name} is not drawn"));
                continue;
            };
            let along = |from: f64, to: f64| from + (to - from) * share;
            let due = BridgeAlbumGridRect {
                left: along(start.rect.left, end.rect.left),
                top: along(start.rect.top, end.rect.top),
                width: along(start.rect.width, end.rect.width),
                height: along(start.rect.height, end.rect.height),
            };
            let off = card.rect.distance(due);
            if off > 3. {
                problems.push(format!(
                    "frame {index}: {name} stands {off} off its path at {share} of the way, at \
                     {:?} and not {due:?}",
                    card.rect
                ));
            }
        }
    }
    problems
}

/// The detail shows at more than one height between nothing and `full`: its row
/// opens or closes on the spring, not in one frame.
#[uniffi::export(name = "bridge_album_grid_detail_moves_its_height")]
pub fn detail_moves_its_height(frames: &[BridgeAlbumGridFrame], full: f64) -> Vec<String> {
    let between: BTreeSet<_> = frames
        .iter()
        .filter_map(|frame| frame.closing.or(frame.detail))
        .map(|detail| detail.height)
        .filter(|height| *height > 2. && *height < full - 2.)
        .map(|height| height.round() as i64)
        .collect();
    if between.len() > 1 {
        Vec::new()
    } else {
        vec![format!("the detail of height {full} passes only {between:?}")]
    }
}

/// The closing detail shrinks from `full` on the spring: it shows at more than
/// one height on the way (`detail_moves_its_height`), and no frame shows it
/// taller than the frame before. How many frames show it in between depends on
/// when the display draws.
#[uniffi::export(name = "bridge_album_grid_detail_shrinks")]
pub fn detail_shrinks(frames: &[BridgeAlbumGridFrame], full: f64) -> Vec<String> {
    let mut problems = detail_moves_its_height(frames, full);
    let closing = frames.iter().filter_map(|frame| Some(frame.closing?.height));
    let heights: Vec<_> = std::iter::once(full).chain(closing).collect();
    if heights.windows(2).any(|pair| pair[1] > pair[0] + 0.5) {
        problems.push(format!("the detail of height {full} grows as it closes: {heights:?}"));
    }
    problems
}

/// The row of cards under a detail follows its foot: no gap opens between them
/// and they never overlap, as the detail opens and closes. This holds for a
/// change that keeps each card in its row, not for one that moves cards between
/// rows, which pass under the detail.
#[uniffi::export(name = "bridge_album_grid_rows_follow_detail")]
pub fn rows_follow_detail(frames: &[BridgeAlbumGridFrame]) -> Vec<String> {
    let mut problems = Vec::new();
    for (index, frame) in frames.iter().enumerate() {
        for detail in [frame.detail, frame.closing].into_iter().flatten() {
            let foot = detail.bottom();
            // Past the view, the grid need not draw the row under the detail.
            if foot <= 0. || foot >= frame.view_height {
                continue;
            }
            let below = frame
                .cards
                .iter()
                .filter(|(_, card)| card.rect.top > detail.top)
                .min_by(|a, b| a.1.rect.top.total_cmp(&b.1.rect.top));
            let Some((name, card)) = below else { continue };
            // A closed detail leaves its card's row the gap between rows, and
            // an open one stands that far above the next, with the space
            // beside the rows over it.
            let gap = card.rect.top - foot;
            if gap < SIDE_INSET - 1. || gap > ALBUM_GRID_ROW_GAP + 1. {
                problems.push(format!("frame {index}: {name} stands {gap} under the detail"));
            }
        }
    }
    problems
}

/// The detail's slot stays on each frame: at the top left corner and width it
/// has `before` the change, with a height between that one and its height
/// `after` it, as far as the two round and the spring passes its end. A slot
/// that is open `after` the change shows the open detail alone on each frame,
/// and one that is closed `after` it the closing detail alone.
#[uniffi::export(name = "bridge_album_grid_detail_stays")]
pub fn detail_stays(
    frames: &[BridgeAlbumGridFrame],
    before: &BridgeAlbumGridFrame,
    after: &BridgeAlbumGridFrame,
) -> Vec<String> {
    let Some(start) = before.detail else {
        return vec!["no detail is open before the change".into()];
    };
    let end = after.detail.map_or(0., |detail| detail.height);
    let slack = 1. + passes_its_end(end - start.height);
    let (low, high) = (start.height.min(end) - slack, start.height.max(end) + slack);
    frames
        .iter()
        .enumerate()
        .filter_map(|(index, frame)| {
            let (slot, other) = match after.detail {
                Some(_) => (frame.detail, frame.closing),
                None => (frame.closing, frame.detail),
            };
            let (Some(detail), None) = (slot, other) else {
                return Some(format!(
                    "frame {index}: the open detail is {:?} and the closing one {:?}",
                    frame.detail, frame.closing
                ));
            };
            let moved =
                [detail.left - start.left, detail.top - start.top, detail.width - start.width];
            (moved.iter().any(|by| by.abs() > 1.) || detail.height < low || detail.height > high)
                .then(|| {
                    format!(
                        "frame {index}: the detail at {detail:?}, not {start:?} to height {end}"
                    )
                })
        })
        .collect()
}

/// How far the grid's spring goes past its end as it moves a height by `by`:
/// the share that a spring of its damping ratio overshoots by.
fn passes_its_end(by: f64) -> f64 {
    let (_, damping) = BridgeAlbumGridSpring::Grid.response_and_damping_ratio();
    let damping = f64::from(damping);
    by.abs() * (-PI * damping / (1. - damping * damping).sqrt()).exp()
}

/// Each card that only the change draws paints as opaque as it ends, and first
/// shows below where it ends, as the rows move up to it.
#[uniffi::export(name = "bridge_album_grid_arrivals_move_up")]
pub fn arrivals_move_up(
    frames: &[BridgeAlbumGridFrame],
    before: &BridgeAlbumGridFrame,
    after: &BridgeAlbumGridFrame,
) -> Vec<String> {
    let mut problems = Vec::new();
    let arriving =
        after.cards_by_name().into_iter().filter(|(name, _)| !before.cards.contains_key(*name));
    for (name, end) in arriving {
        let Some(start) = frames.iter().find_map(|frame| frame.cards.get(name)) else {
            problems.push(format!("no frame draws {name}, which arrives"));
            continue;
        };
        for (index, frame) in frames.iter().enumerate() {
            let Some(card) = frame.cards.get(name).filter(|card| frame.shows(card.rect)) else {
                continue;
            };
            if card.opacity != end.opacity {
                problems.push(format!("frame {index}: {name} arrives at {}", card.opacity));
            }
        }
        if start.rect.top - end.rect.top <= 2. {
            problems.push(format!("{name} first shows at {}", start.rect.top));
        }
    }
    problems
}

/// Each card whose middle is in view paints in every frame, as opaque as it
/// does at `rest` when `rest` draws it.
pub fn cards_paint(frames: &[BridgeAlbumGridFrame], rest: &BridgeAlbumGridFrame) -> Vec<String> {
    let mut problems = Vec::new();
    for (index, frame) in frames.iter().enumerate() {
        for (name, card) in frame.cards_by_name() {
            if !frame.shows_middle(card.rect) {
                continue;
            }
            let at_rest = rest.cards.get(name).map_or(card.opacity, |card| card.opacity);
            if card.opacity <= 0. || card.opacity != at_rest {
                problems.push(format!("frame {index}: {name} paints {}", card.opacity));
            }
        }
    }
    problems
}

/// The heading above the grid keeps its left edge in line with `card`: each
/// frame draws it as far right of the card's left edge as the frame `after`
/// the change does.
#[uniffi::export(name = "bridge_album_grid_heading_follows_card")]
pub fn heading_follows_card(
    frames: &[BridgeAlbumGridFrame],
    card: &str,
    after: &BridgeAlbumGridFrame,
) -> Vec<String> {
    let inset =
        |frame: &BridgeAlbumGridFrame| Some(frame.heading?.left - frame.cards.get(card)?.rect.left);
    let Some(rest) = inset(after) else {
        return vec![format!("the heading and {card} are not both drawn after the change")];
    };
    frames
        .iter()
        .enumerate()
        .filter_map(|(index, frame)| {
            let Some(inset) = inset(frame) else {
                return Some(format!("frame {index}: the heading and {card} are not both drawn"));
            };
            ((inset - rest).abs() > 1.).then(|| {
                format!("frame {index}: the heading is {inset} right of {card}, not {rest}")
            })
        })
        .collect()
}

/// No card moves as the motion comes to rest, judged on frames one display
/// frame apart: the last frame that shows a card short of its place has it
/// within two points of it, one that the spring has still to go and one that
/// rounding to pixels adds.
pub fn rest_moves_nothing(frames: &[BridgeAlbumGridFrame]) -> Vec<String> {
    let Some(rest) = frames.last() else {
        return vec!["the motion has no frames".into()];
    };
    let mut problems = Vec::new();
    for (name, end) in rest.cards_by_name() {
        let places = frames.iter().rev().filter_map(|frame| frame.cards.get(name));
        let Some(last) = { places }.find(|card| card.rect != end.rect) else { continue };
        let moved = last.rect.distance(end.rect);
        if moved > 2. {
            problems.push(format!("{name} moves {moved} as it comes to rest"));
        }
    }
    problems
}

/// A regroup lands in one frame: each frame shows the cards and the detail
/// that the grid showed `before` it, until one shows those it shows `after`
/// it, as each later frame then does.
#[uniffi::export(name = "bridge_album_grid_regroup_shows_one_grid")]
pub fn regroup_shows_one_grid(
    frames: &[BridgeAlbumGridFrame],
    before: &BridgeAlbumGridFrame,
    after: &BridgeAlbumGridFrame,
) -> Vec<String> {
    let shows = |frame: &BridgeAlbumGridFrame, grid: &BridgeAlbumGridFrame| {
        frame.cards.len() == grid.cards.len()
            && frame.cards.iter().all(|(name, card)| {
                grid.cards.get(name).is_some_and(|other| card.rect == other.rect)
            })
            && frame.detail == grid.detail
    };
    let mut landed = false;
    let mut problems = Vec::new();
    for (index, frame) in frames.iter().enumerate() {
        if shows(frame, after) {
            landed = true;
        } else if landed || !shows(frame, before) {
            let shown = if landed { "the new grid" } else { "the old grid nor the new" };
            problems.push(format!("frame {index} does not show {shown}"));
        }
    }
    problems
}
