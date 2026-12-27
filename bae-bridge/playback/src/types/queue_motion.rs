//! Where the desktop queue's rows start when they change.

use std::collections::HashMap;

use bae_bridge_motion::BridgeSpring;
use bae_bridge_shared::BridgeError;

use super::BridgeQueueLane;

/// The queue's table as it is laid out.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeQueueTable {
    /// How far the table is scrolled.
    pub offset: f64,
    pub view_height: f64,
    /// The space after the last row.
    pub space_after: f64,
    /// The table's parts from the top down.
    pub parts: Vec<BridgeQueuePart>,
}

/// A part of the queue's table: a heading, the failure row, Up next's entries,
/// or the upcoming entries of what's playing from.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeQueuePart {
    Heading {
        lane: BridgeQueueLane,
        height: f64,
    },
    Failure {
        height: f64,
    },
    UpNext {
        /// How many rows Up next has.
        count: u32,
        row_height: f64,
        /// The entries that the app has read near the screen.
        read: Vec<BridgeQueueReadEntry>,
    },
    Upcoming {
        /// The play that filled what's playing from, as the upcoming list's
        /// window names it; none until a window answers.
        play: Option<i64>,
        /// How many upcoming rows there are.
        count: u32,
        row_height: f64,
        /// The entries that the app has read near the screen.
        read: Vec<BridgeQueueReadEntry>,
    },
}

/// An entry of a lane that the app has read.
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Record)]
pub struct BridgeQueueReadEntry {
    /// Its row among the lane's, counted from the lane's first.
    pub place: u32,
    pub entry_id: String,
}

/// How a change of the table's rows moves them.
#[derive(Debug, Clone, PartialEq, uniffi::Record)]
pub struct BridgeQueueMotion {
    /// The spring the rows move on.
    pub spring: BridgeSpring,
    /// The rows on screen after the change that do not start in their places.
    pub starts: Vec<BridgeQueueRowStart>,
    /// The rows on screen before the change that are off screen or gone after
    /// it.
    pub leaving: Vec<BridgeQueueLeavingRow>,
}

/// Where a row on screen after a change starts.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct BridgeQueueRowStart {
    /// The row among the table's rows after the change.
    pub index: u32,
    /// How far below its place the row starts; negative above it.
    pub below: f64,
    /// How opaque the row starts.
    pub opacity: f64,
}

/// A row that leaves the screen in a change.
#[derive(Debug, Clone, Copy, PartialEq, uniffi::Record)]
pub struct BridgeQueueLeavingRow {
    /// The row among the table's rows before the change.
    pub index: u32,
    /// How far down the view the row starts.
    pub from: f64,
    /// How far down the view the row goes.
    pub to: f64,
    /// How opaque the row ends; it starts fully opaque.
    pub opacity_to: f64,
}

/// What a change of the queue's table does to its rows.
#[derive(Debug, Clone, PartialEq, uniffi::Enum)]
pub enum BridgeQueueChange {
    /// The rows are the same, in the same order.
    SameRows,
    /// The rows show at their places at once.
    AtOnce,
    /// The rows move.
    Moves { motion: BridgeQueueMotion },
}

/// What the change from `before` to `after` does, the table as it was laid out
/// before the change and after it. The rows show at once when another play
/// filled what's playing from, and when the table had no rows yet, as while it
/// loads. A table that shows no upcoming row has no play, so a change from or
/// to it moves the rows: the lane's last upcoming track playing, or Previous or
/// a repeat bringing tracks back, keeps the play.
///
/// A row in both tables starts where it stood on screen. A heading is the same
/// row while its lane is, and an entry while its entry id is. An entry that the
/// app had not read moves as far as the nearest entry of its lane found in both
/// tables, or keeps its place number with none, and is new when the old table
/// read another entry there or had no such place. A row that left fades out in
/// its place, and a new one fades in at its place.
#[uniffi::export]
pub fn bridge_queue_motion(before: BridgeQueueTable, after: BridgeQueueTable) -> BridgeQueueChange {
    let another_play =
        matches!((play(&before.parts), play(&after.parts)), (Some(was), Some(is)) if was != is);
    if another_play {
        return BridgeQueueChange::AtOnce;
    }
    if same_rows(&before.parts, &after.parts) {
        return BridgeQueueChange::SameRows;
    }
    let (old, new) = (Rows::new(&before), Rows::new(&after));
    if old.rows.is_empty() {
        return BridgeQueueChange::AtOnce;
    }
    // The row before the change of each row after it, and the other way.
    let from = old.matches(&new);
    let to = old.places_after(&from);
    let starts = (0..new.rows.len())
        .filter(|&at| new.on_screen(at))
        .filter_map(|at| {
            let (below, opacity) = match from[at] {
                Some(was) => (old.screen_top(was) - new.screen_top(at), 1.),
                None => (0., 0.),
            };
            (below != 0. || opacity != 1.).then(|| BridgeQueueRowStart {
                index: index(at),
                below,
                opacity,
            })
        })
        .collect();
    let leaving = (0..old.rows.len())
        .filter(|&was| old.on_screen(was))
        .filter_map(|was| {
            let from = old.screen_top(was);
            let (to, opacity_to) = match to[was] {
                Some(at) if new.on_screen(at) => return None,
                Some(at) => (new.screen_top(at), 1.),
                None => (from, 0.),
            };
            Some(BridgeQueueLeavingRow { index: index(was), from, to, opacity_to })
        })
        .collect();
    let motion = BridgeQueueMotion { spring: BridgeSpring::Rows, starts, leaving };
    BridgeQueueChange::Moves { motion }
}

/// Where each row of `rows`, an index among the rows of `before`, is among the
/// rows of `after`, none for a row that `after` has not. An app that keeps what
/// some rows have yet to move asks for those alone, and so reads no list of a
/// whole library's rows. Fails when `before` has no row at an index of `rows`,
/// which is the app's bug.
#[uniffi::export]
pub fn bridge_queue_rows_after(
    before: BridgeQueueTable,
    after: BridgeQueueTable,
    rows: Vec<u32>,
) -> Result<Vec<Option<u32>>, BridgeError> {
    let old = Rows::new(&before);
    let to = old.places_after(&old.matches(&Rows::new(&after)));
    rows.into_iter()
        .map(|row| match to.get(row as usize) {
            Some(at) => Ok(at.map(index)),
            None => Err(BridgeError::internal(format!(
                "row {row} is past the end of the queue's table of {} rows",
                to.len()
            ))),
        })
        .collect()
}

/// The play of the upcoming part of `parts`, none with no such part.
fn play(parts: &[BridgeQueuePart]) -> Option<i64> {
    parts.iter().find_map(|part| match part {
        BridgeQueuePart::Upcoming { play, .. } => *play,
        _ => None,
    })
}

/// Whether the two tables' parts have the same rows in the same order, where an
/// entry that one of them had not read counts as the same.
fn same_rows(before: &[BridgeQueuePart], after: &[BridgeQueuePart]) -> bool {
    use BridgeQueuePart::{Failure, Heading, UpNext, Upcoming};
    before.len() == after.len()
        && before.iter().zip(after).all(|parts| match parts {
            (Heading { lane, .. }, Heading { lane: other, .. }) => lane == other,
            (Failure { .. }, Failure { .. }) => true,
            (UpNext { count, read, .. }, UpNext { count: others, read: now, .. })
            | (Upcoming { count, read, .. }, Upcoming { count: others, read: now, .. }) => {
                count == others
                    && read.iter().all(|read| {
                        now.iter()
                            .all(|now| now.place != read.place || now.entry_id == read.entry_id)
                    })
            }
            _ => false,
        })
}

fn index(row: usize) -> u32 {
    u32::try_from(row).expect("a place among the queue's rows fits a u32")
}

/// A row of a laid-out table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BridgeQueueRow {
    Heading(BridgeQueueLane),
    Failure,
    /// The row at `place` among its lane's, with its entry's id while the app
    /// has read it.
    Entry {
        lane: BridgeQueueLane,
        place: u32,
        entry_id: Option<String>,
    },
}

/// A row of a laid-out table, and where the table's content has it.
#[derive(Debug, Clone, PartialEq)]
pub struct BridgeQueuePlacedRow {
    pub row: BridgeQueueRow,
    /// How far down the content the row starts.
    pub top: f64,
    pub height: f64,
}

/// The table's rows, as the model reads them and the GPUI app draws them.
impl BridgeQueueTable {
    /// The table's rows from its top down.
    pub fn rows(&self) -> Vec<BridgeQueuePlacedRow> {
        let mut rows = Vec::new();
        let mut top = 0.;
        let mut place_row = |row, height| {
            rows.push(BridgeQueuePlacedRow { row, top, height });
            top += height;
        };
        for part in &self.parts {
            let (lane, count, row_height, read) = match part {
                BridgeQueuePart::Heading { lane, height } => {
                    place_row(BridgeQueueRow::Heading(*lane), *height);
                    continue;
                }
                BridgeQueuePart::Failure { height } => {
                    place_row(BridgeQueueRow::Failure, *height);
                    continue;
                }
                BridgeQueuePart::UpNext { count, row_height, read } => {
                    (BridgeQueueLane::Manual, *count, *row_height, read)
                }
                BridgeQueuePart::Upcoming { count, row_height, read, .. } => {
                    (BridgeQueueLane::Context, *count, *row_height, read)
                }
            };
            let read: HashMap<u32, &String> =
                read.iter().map(|read| (read.place, &read.entry_id)).collect();
            for place in 0..count {
                let entry_id = read.get(&place).map(|id| (*id).clone());
                place_row(BridgeQueueRow::Entry { lane, place, entry_id }, row_height);
            }
        }
        rows
    }

    /// How tall the table's content is: its rows and the space after them.
    pub fn content_height(&self) -> f64 {
        let rows = self.parts.iter().map(|part| match part {
            BridgeQueuePart::Heading { height, .. } | BridgeQueuePart::Failure { height } => {
                *height
            }
            BridgeQueuePart::UpNext { count, row_height, .. }
            | BridgeQueuePart::Upcoming { count, row_height, .. } => f64::from(*count) * row_height,
        });
        rows.sum::<f64>() + self.space_after
    }

    /// The row of `before` that each row of this table was, none for a new
    /// one.
    pub fn rows_before(&self, before: &BridgeQueueTable) -> Vec<Option<usize>> {
        Rows::new(before).matches(&Rows::new(self))
    }

    /// How far the table is scrolled once its offset stops at its content's
    /// end, as the table does when it draws.
    pub fn drawn_offset(&self) -> f64 {
        self.offset.min((self.content_height() - self.view_height).max(0.))
    }
}

/// How much of a row, in points, a view has to show for the row to be on screen.
/// Sums of heights round, so a row at an edge of the view can show by a float's
/// rounding, and no screen's pixel is as short as this.
const LEAST_SHOWN: f64 = 0.01;

/// A table's rows from its top down, with where the view is over them.
struct Rows {
    rows: Vec<BridgeQueuePlacedRow>,
    offset: f64,
    view_height: f64,
}

impl Rows {
    fn new(table: &BridgeQueueTable) -> Self {
        Self { rows: table.rows(), offset: table.drawn_offset(), view_height: table.view_height }
    }

    fn screen_top(&self, row: usize) -> f64 {
        self.rows[row].top - self.offset
    }

    fn on_screen(&self, row: usize) -> bool {
        let top = self.screen_top(row);
        top < self.view_height - LEAST_SHOWN && top + self.rows[row].height > LEAST_SHOWN
    }

    /// Where each row of `self` is among the rows after a change, none for a
    /// row that they have not. `from` is what `matches` gave for them.
    fn places_after(&self, from: &[Option<usize>]) -> Vec<Option<usize>> {
        let mut to = vec![None; self.rows.len()];
        for (at, was) in from.iter().enumerate() {
            if let Some(was) = was {
                to[*was] = Some(at);
            }
        }
        to
    }

    /// The row of `self` that each row of `after` was, none for a new one.
    fn matches(&self, after: &Rows) -> Vec<Option<usize>> {
        let mut headings = HashMap::new();
        let mut failure = None;
        let mut entries = HashMap::new();
        let mut places: HashMap<BridgeQueueLane, Vec<usize>> = HashMap::new();
        for (at, placed) in self.rows.iter().enumerate() {
            match &placed.row {
                &BridgeQueueRow::Heading(lane) => {
                    headings.insert(lane, at);
                }
                BridgeQueueRow::Failure => failure = Some(at),
                BridgeQueueRow::Entry { lane, place, entry_id } => {
                    let (lane, place) = (*lane, *place);
                    if let Some(entry_id) = entry_id {
                        entries.insert(entry_id.as_str(), (at, place));
                    }
                    places.entry(lane).or_default().push(at);
                }
            }
        }
        // How many places up each lane's entries in both tables came, by their
        // places after the change, in order.
        let mut shifts: HashMap<BridgeQueueLane, Vec<(u32, i64)>> = HashMap::new();
        for placed in &after.rows {
            let BridgeQueueRow::Entry { lane, place, entry_id: Some(entry_id) } = &placed.row
            else {
                continue;
            };
            let (lane, place) = (*lane, *place);
            let Some(&(_, was)) = entries.get(entry_id.as_str()) else { continue };
            shifts.entry(lane).or_default().push((place, i64::from(was) - i64::from(place)));
        }
        after
            .rows
            .iter()
            .map(|placed| match &placed.row {
                &BridgeQueueRow::Heading(lane) => headings.get(&lane).copied(),
                BridgeQueueRow::Failure => failure,
                BridgeQueueRow::Entry { lane, place, entry_id } => {
                    let (lane, place) = (*lane, *place);
                    if let Some(&(was, _)) = entry_id.as_deref().and_then(|id| entries.get(id)) {
                        return Some(was);
                    }
                    let shift = nearest_shift(shifts.get(&lane), place);
                    let old = usize::try_from(i64::from(place) + shift).ok()?;
                    let was = *places.get(&lane)?.get(old)?;
                    let another = matches!(
                        self.rows[was].row,
                        BridgeQueueRow::Entry { entry_id: Some(_), .. }
                    );
                    (!another).then_some(was)
                }
            })
            .collect()
    }
}

/// The shift of the entry nearest to `place` among `shifts`, the earlier one of
/// two as near; none with no entry.
fn nearest_shift(shifts: Option<&Vec<(u32, i64)>>, place: u32) -> i64 {
    let Some(shifts) = shifts else { return 0 };
    let at = shifts.partition_point(|(of, _)| *of < place);
    let near = [at.checked_sub(1).and_then(|at| shifts.get(at)), shifts.get(at)];
    let nearest = near.into_iter().flatten().min_by_key(|(of, _)| of.abs_diff(place));
    nearest.map_or(0, |(_, shift)| *shift)
}

#[cfg(test)]
#[path = "queue_motion_tests.rs"]
mod tests;
