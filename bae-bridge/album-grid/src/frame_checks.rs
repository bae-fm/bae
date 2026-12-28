//! The rules the grid's motions keep for its own parts, as checks of the frames
//! they show. Each check returns what breaks its rule, one line for each
//! problem.

use std::f64::consts::PI;

use bae_bridge_motion::{
    frame_checks::{one_share_for_each_frame, PATH_SLACK},
    BridgeRect, BridgeSpring,
};

use crate::{layout::SIDE_INSET, BridgeAlbumGridFrame, ALBUM_GRID_ROW_GAP};

/// No frame draws two cards over each other. This holds for a change that
/// keeps each card in its row, not for one that moves cards between rows.
#[uniffi::export(name = "bridge_album_grid_cards_in_own_rows")]
pub fn cards_in_own_rows(frames: &[BridgeAlbumGridFrame]) -> Vec<String> {
    let mut problems = Vec::new();
    for (index, frame) in frames.iter().enumerate() {
        let cards = frame.view.items_by_name();
        for (at, (name, card)) in cards.iter().enumerate() {
            // Two cards can touch where rounding puts them.
            let rect = card.rect;
            let inner = BridgeRect {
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

/// The opening detail grows to `full` on the spring: each frame shows it as
/// tall as the spring has it then, `full` times that frame's share in `shares`,
/// however many frames the display draws on the way. A frame with no detail
/// shows it at no height.
#[uniffi::export(name = "bridge_album_grid_detail_grows")]
pub fn detail_grows(frames: &[BridgeAlbumGridFrame], full: f64, shares: &[f64]) -> Vec<String> {
    let details = frames.iter().map(|frame| frame.detail);
    heights_on_spring(details, shares, |share| full * share)
}

/// The closing detail shrinks from `full` on the spring, as `detail_grows`
/// judges an opening one. A frame shows it as the closing detail, or as the
/// open one before the change that closes it.
#[uniffi::export(name = "bridge_album_grid_detail_shrinks")]
pub fn detail_shrinks(frames: &[BridgeAlbumGridFrame], full: f64, shares: &[f64]) -> Vec<String> {
    let details = frames.iter().map(|frame| frame.closing.or(frame.detail));
    heights_on_spring(details, shares, |share| full * (1. - share))
}

/// Each frame's detail is as tall as `due` gives at the frame's share. No
/// height is below nothing, where a spring that passes its end would put a
/// closing one.
fn heights_on_spring(
    details: impl ExactSizeIterator<Item = Option<BridgeRect>>,
    shares: &[f64],
    due: impl Fn(f64) -> f64,
) -> Vec<String> {
    if let Some(problem) = one_share_for_each_frame(shares, details.len()) {
        return vec![problem];
    }
    if shares.is_empty() {
        return vec!["no frame shows the detail's change".into()];
    }
    details
        .zip(shares)
        .enumerate()
        .filter_map(|(index, (detail, &share))| {
            let height = detail.map_or(0., |detail| detail.height);
            let due = due(share).max(0.);
            ((height - due).abs() > PATH_SLACK).then(|| {
                format!(
                    "frame {index}: the detail is {height} tall at {share} of the way, not {due}"
                )
            })
        })
        .collect()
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
            if foot <= 0. || foot >= frame.view.view_height {
                continue;
            }
            let below = frame
                .view
                .items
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
    let (_, damping) = BridgeSpring::Rows.response_and_damping_ratio();
    let damping = f64::from(damping);
    by.abs() * (-PI * damping / (1. - damping * damping).sqrt()).exp()
}

/// Each card that only a detail's close draws paints as opaque as it ends, and
/// moves up to where it ends with the rows: each frame has it as far below that
/// place as the rows have still to move at the frame's share in `shares`, and
/// draws it when that is in view. The rows move as far as the content shrinks
/// and the scroll changes.
#[uniffi::export(name = "bridge_album_grid_arrivals_move_up")]
pub fn arrivals_move_up(
    frames: &[BridgeAlbumGridFrame],
    before: &BridgeAlbumGridFrame,
    after: &BridgeAlbumGridFrame,
    shares: &[f64],
) -> Vec<String> {
    if let Some(problem) = one_share_for_each_frame(shares, frames.len()) {
        return vec![problem];
    }
    let rise = before.view.content_height - after.view.content_height + after.view.offset
        - before.view.offset;
    let mut problems = Vec::new();
    let arriving = after
        .view
        .items_by_name()
        .into_iter()
        .filter(|(name, _)| !before.view.items.contains_key(*name));
    for (name, end) in arriving {
        if !frames.iter().any(|frame| frame.view.items.contains_key(name)) {
            problems.push(format!("no frame draws {name}, which arrives"));
            continue;
        }
        for (index, (frame, share)) in frames.iter().zip(shares).enumerate() {
            let due = BridgeRect { top: end.rect.top + rise * (1. - share), ..end.rect };
            let Some(card) = frame.view.items.get(name) else {
                // A card that reaches no farther into the view than the slack
                // may be out of it.
                let height = due.height - 2. * PATH_SLACK;
                if frame.view.shows(BridgeRect { top: due.top + PATH_SLACK, height, ..due }) {
                    problems.push(format!(
                        "frame {index}: {name} is not drawn at {share} of the way, due at {due:?}"
                    ));
                }
                continue;
            };
            if frame.view.shows(card.rect) && card.opacity != end.opacity {
                problems.push(format!("frame {index}: {name} arrives at {}", card.opacity));
            }
            if card.rect.distance(due) > PATH_SLACK {
                problems.push(format!(
                    "frame {index}: {name} is at {:?} at {share} of the way, not {due:?}",
                    card.rect
                ));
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
    let inset = |frame: &BridgeAlbumGridFrame| {
        Some(frame.heading?.left - frame.view.items.get(card)?.rect.left)
    };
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
        frame.view.items.len() == grid.view.items.len()
            && frame.view.items.iter().all(|(name, card)| {
                grid.view.items.get(name).is_some_and(|other| card.rect == other.rect)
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
