//! The places of the queue's lanes, read and changed in each order a lane has:
//! the highest place, an entry's place, and moving an entry within its lane,
//! which shifts the places between where it left and where it lands, and a
//! context lane's cursor with them.

use super::queue::{queue_row_on, row_key, QueueCursors};
use super::*;
use crate::{QueueEntryId, QueueGap, QueueLane};
use bae_store::{statement_optional, statement_row, ReadStatements, WriteStatements};

/// An order a lane's rows have places in: Up Next's one order, or one of the
/// context lane's two.
#[derive(Debug, Clone, Copy)]
pub(super) enum LaneOrder {
    UpNext,
    Ordered,
    Shuffled,
}

impl LaneOrder {
    /// The order `lane`'s rows read in: Up Next's, or the context lane's
    /// shuffled one when `shuffled` says so and its own otherwise.
    pub(super) fn of(lane: QueueLane, shuffled: bool) -> Self {
        match (lane, shuffled) {
            (QueueLane::Manual, _) => Self::UpNext,
            (QueueLane::Context, false) => Self::Ordered,
            (QueueLane::Context, true) => Self::Shuffled,
        }
    }

    /// The highest place in the order, `None` when its lane is empty.
    pub(super) fn top_on(self, sql: &impl ReadStatements) -> Result<Option<i64>, DbError> {
        Ok(match self {
            Self::UpNext => statement_row(sql, &UpNextTopParams {})?.top,
            Self::Ordered => statement_row(sql, &OrderedTopParams {})?.top,
            Self::Shuffled => statement_row(sql, &ShuffledTopParams {})?.top,
        })
    }

    /// The highest place in an order that must contain entries.
    pub(super) fn required_top_on(self, sql: &impl ReadStatements) -> Result<i64, DbError> {
        self.top_on(sql)?.ok_or_else(|| {
            DbError::bug(
                "read the top of a populated queue lane",
                format!("the {self:?} queue order has no positions"),
            )
        })
    }

    /// The row `entry`'s place in the order and its track; none when the lane
    /// holds no such row.
    pub(super) fn entry_on(
        self,
        sql: &impl ReadStatements,
        entry: i64,
    ) -> Result<Option<(i64, String)>, DbError> {
        Ok(match self {
            Self::UpNext => statement_optional(sql, &UpNextEntryPlaceParams { entry })?
                .map(|row| (row.place, row.track_id)),
            Self::Ordered => statement_optional(sql, &OrderedEntryPlaceParams { entry })?
                .map(|row| (row.place, row.track_id)),
            Self::Shuffled => statement_optional(sql, &ShuffledEntryPlaceParams { entry })?
                .map(|row| (row.place, row.track_id)),
        })
    }

    /// The entry's place in the order while its row is among those the screens
    /// show: none for an entry the lane does not hold, and in a context order
    /// for one that playback has reached.
    fn shown_place_on(self, sql: &impl ReadStatements, entry: i64) -> Result<Option<i64>, DbError> {
        Ok(match self {
            Self::UpNext => self.entry_on(sql, entry)?.map(|(place, _)| place),
            Self::Ordered => {
                statement_optional(sql, &UpcomingPlaceOrderedParams { entry })?.map(|row| row.place)
            }
            Self::Shuffled => statement_optional(sql, &UpcomingPlaceShuffledParams { entry })?
                .map(|row| row.place),
        })
    }

    /// The first entry other than `moved` among the rows the screens show at
    /// places past `place`.
    fn shown_past_on(
        self,
        sql: &impl ReadStatements,
        place: i64,
        moved: i64,
    ) -> Result<Option<i64>, DbError> {
        Ok(match self {
            Self::UpNext => {
                statement_optional(sql, &UpNextPastParams { place, moved })?.map(|row| row.entry)
            }
            Self::Ordered => statement_optional(sql, &UpcomingPastOrderedParams { place, moved })?
                .map(|row| row.entry),
            Self::Shuffled => {
                statement_optional(sql, &UpcomingPastShuffledParams { place, moved })?
                    .map(|row| row.entry)
            }
        })
    }

    /// How many rows the screens show before the one at `place`.
    fn shown_before_on(self, sql: &impl ReadStatements, place: i64) -> Result<u64, DbError> {
        Ok(match self {
            Self::UpNext => statement_row(sql, &UpNextBeforeParams { place })?.rows,
            Self::Ordered => statement_row(sql, &UpcomingBeforeOrderedParams { place })?.rows,
            Self::Shuffled => statement_row(sql, &UpcomingBeforeShuffledParams { place })?.rows,
        })
    }

    /// The playing row's place in the order, read in `sql`; Up Next has no
    /// playing row. A context lane read here holds entries, so it has one.
    fn cursor_on(self, sql: &impl ReadStatements) -> Result<Option<i64>, DbError> {
        let place: fn(&QueueCursors) -> i64 = match self {
            Self::UpNext => return Ok(None),
            Self::Ordered => |cursors| cursors.ordered,
            Self::Shuffled => |cursors| cursors.shuffled,
        };
        let cursors = queue_row_on(sql)?.cursors.ok_or_else(|| {
            DbError::unreadable("the cursors of a context lane holding an entry", "NULL")
        })?;
        Ok(Some(place(&cursors)))
    }

    /// Move the rows at places `low..=high` up by `lift`.
    fn lift_on(
        self,
        sql: &WriteContext<'_>,
        lift: i64,
        low: i64,
        high: i64,
    ) -> Result<(), DbError> {
        match self {
            Self::UpNext => sql.run(&LiftUpNextParams { lift, low, high })?,
            Self::Ordered => sql.run(&LiftOrderedParams { lift, low, high })?,
            Self::Shuffled => sql.run(&LiftShuffledParams { lift, low, high })?,
        };
        Ok(())
    }

    /// Move the rows at places from `from` up down by `lift`, and then by
    /// `delta`.
    fn lower_on(
        self,
        sql: &WriteContext<'_>,
        lift: i64,
        delta: i64,
        from: i64,
    ) -> Result<(), DbError> {
        match self {
            Self::UpNext => sql.run(&LowerUpNextParams { lift, delta, from })?,
            Self::Ordered => sql.run(&LowerOrderedParams { lift, delta, from })?,
            Self::Shuffled => sql.run(&LowerShuffledParams { lift, delta, from })?,
        };
        Ok(())
    }

    /// Put the row `entry` at `place`.
    fn park_on(self, sql: &WriteContext<'_>, entry: i64, place: i64) -> Result<(), DbError> {
        match self {
            Self::UpNext => sql.run(&PlaceInUpNextParams { entry, place })?,
            Self::Ordered => sql.run(&PlaceInOrderedParams { entry, place })?,
            Self::Shuffled => sql.run(&PlaceInShuffledParams { entry, place })?,
        };
        Ok(())
    }

    /// Put the order's cursor at `place`; Up Next has no cursor to put.
    fn move_cursor_on(self, sql: &WriteContext<'_>, place: i64) -> Result<(), DbError> {
        match self {
            Self::UpNext => {}
            Self::Ordered => {
                sql.run(&SetOrderedCursorParams { place })?;
            }
            Self::Shuffled => {
                sql.run(&SetShuffledCursorParams { place })?;
            }
        }
        Ok(())
    }
}

coven::write!(
    LiftUpNext(lift: i64, low: i64, high: i64),
    r#"
    UPDATE playback_manual SET position = position + :lift
    WHERE position BETWEEN :low AND :high
"#
);

coven::write!(
    LiftOrdered(lift: i64, low: i64, high: i64),
    r#"
    UPDATE playback_context SET ordered = ordered + :lift
    WHERE ordered BETWEEN :low AND :high
"#
);

coven::write!(
    LiftShuffled(lift: i64, low: i64, high: i64),
    r#"
    UPDATE playback_context SET shuffled = shuffled + :lift
    WHERE shuffled BETWEEN :low AND :high
"#
);

coven::write!(
    LowerUpNext(lift: i64, delta: i64, from: i64),
    r#"
    UPDATE playback_manual SET position = position - :lift + :delta
    WHERE position >= :from
"#
);

coven::write!(
    LowerOrdered(lift: i64, delta: i64, from: i64),
    r#"
    UPDATE playback_context SET ordered = ordered - :lift + :delta
    WHERE ordered >= :from
"#
);

coven::write!(
    LowerShuffled(lift: i64, delta: i64, from: i64),
    r#"
    UPDATE playback_context SET shuffled = shuffled - :lift + :delta
    WHERE shuffled >= :from
"#
);

coven::write!(
    PlaceInUpNext(entry: i64, place: i64),
    r#"UPDATE playback_manual SET position = :place WHERE entry = :entry"#
);

coven::write!(
    PlaceInOrdered(entry: i64, place: i64),
    r#"UPDATE playback_context SET ordered = :place WHERE entry = :entry"#
);

coven::write!(
    PlaceInShuffled(entry: i64, place: i64),
    r#"UPDATE playback_context SET shuffled = :place WHERE entry = :entry"#
);

coven::write!(SetOrderedCursor(place: i64), r#"UPDATE playback_queue SET ordered_cursor = :place"#);

coven::write!(
    SetShuffledCursor(place: i64),
    r#"UPDATE playback_queue SET shuffled_cursor = :place"#
);

// The highest place in each order, NULL when its lane is empty.
coven::read!(
    UpNextTop { top: Option<i64> },
    r#"SELECT max(manual.position) AS top FROM playback_manual AS manual"#
);

coven::read!(
    OrderedTop { top: Option<i64> },
    r#"SELECT max(lane.ordered) AS top FROM playback_context AS lane"#
);

coven::read!(
    ShuffledTop { top: Option<i64> },
    r#"SELECT max(lane.shuffled) AS top FROM playback_context AS lane"#
);

// The row `entry`'s place in each order, and its track.
coven::read!(
    UpNextEntryPlace(entry: i64),
    r#"
    SELECT manual.position AS place, manual.track_id
    FROM playback_manual AS manual
    WHERE manual.entry = :entry
"#
);

coven::read!(
    OrderedEntryPlace(entry: i64),
    r#"
    SELECT lane.ordered AS place, lane.track_id
    FROM playback_context AS lane
    WHERE lane.entry = :entry
"#
);

coven::read!(
    ShuffledEntryPlace(entry: i64),
    r#"
    SELECT lane.shuffled AS place, lane.track_id
    FROM playback_context AS lane
    WHERE lane.entry = :entry
"#
);

// The place of the row `entry` among those the screens show of what's playing
// from, in each order.
coven::read!(
    UpcomingPlaceOrdered(entry: i64),
    r#"
    SELECT upcoming.place
    FROM @crate::tables::queue_upcoming::UpcomingOrdered AS upcoming
    WHERE upcoming.entry = :entry
"#
);

coven::read!(
    UpcomingPlaceShuffled(entry: i64),
    r#"
    SELECT upcoming.place
    FROM @crate::tables::queue_upcoming::UpcomingShuffled AS upcoming
    WHERE upcoming.entry = :entry
"#
);

// The first entry past `:place` among the rows the screens show of each order,
// with the row `:moved` left out.
coven::read!(
    UpNextPast(place: i64, moved: i64),
    r#"
    SELECT manual.entry
    FROM playback_manual AS manual
    WHERE manual.position > :place AND manual.entry <> :moved
    ORDER BY manual.position
    LIMIT 1
"#
);

coven::read!(
    UpcomingPastOrdered(place: i64, moved: i64),
    r#"
    SELECT upcoming.entry
    FROM @crate::tables::queue_upcoming::UpcomingOrdered AS upcoming
    WHERE upcoming.place > :place AND upcoming.entry <> :moved
    ORDER BY upcoming.place
    LIMIT 1
"#
);

coven::read!(
    UpcomingPastShuffled(place: i64, moved: i64),
    r#"
    SELECT upcoming.entry
    FROM @crate::tables::queue_upcoming::UpcomingShuffled AS upcoming
    WHERE upcoming.place > :place AND upcoming.entry <> :moved
    ORDER BY upcoming.place
    LIMIT 1
"#
);

// How many rows the screens show before the one at `:place`, in each order.
coven::read!(
    UpNextBefore(place: i64) { rows: u64 },
    r#"SELECT count(*) AS rows FROM playback_manual AS manual WHERE manual.position < :place"#
);

coven::read!(
    UpcomingBeforeOrdered(place: i64) { rows: u64 },
    r#"
    SELECT count(*) AS rows
    FROM @crate::tables::queue_upcoming::UpcomingOrdered AS upcoming
    WHERE upcoming.place < :place
"#
);

coven::read!(
    UpcomingBeforeShuffled(place: i64) { rows: u64 },
    r#"
    SELECT count(*) AS rows
    FROM @crate::tables::queue_upcoming::UpcomingShuffled AS upcoming
    WHERE upcoming.place < :place
"#
);

/// Move the rows at places `low..=high` of `order` by `delta`. Places are
/// unique in a lane at every statement, so the rows first go above every place
/// the lane holds, then come down to where they belong. The caller has left
/// the places they come down to free.
pub(super) fn shift_on(
    sql: &WriteContext<'_>,
    order: LaneOrder,
    low: i64,
    high: i64,
    delta: i64,
) -> Result<(), DbError> {
    if low > high {
        return Ok(());
    }
    let top = order.required_top_on(sql)?;
    let lift = top - low + delta.abs() + 1;
    order.lift_on(sql, lift, low, high)?;
    order.lower_on(sql, lift, delta, low + lift)
}

/// Move the entry `id` to `gap` among its lane's rows as the screens show
/// them: before the entry below the gap; when that one is not among those rows,
/// after the entry above the gap; and when neither is, first, which is where
/// the gap is once playback has taken the entries around it. The answer is the
/// place the entry had among those rows before the move, and none when nothing
/// moved: the entry has left its lane, playback has reached it, or the gap
/// names the entry itself. A gap that names an entry of the other lane is the
/// caller's bug.
pub(super) fn reorder_on(
    sql: &WriteContext<'_>,
    id: QueueEntryId,
    gap: QueueGap,
) -> Result<Option<u64>, DbError> {
    let (lane, entry) = row_key(&id);
    let shuffled = queue_row_on(sql)?.shuffled;
    let order = LaneOrder::of(lane, shuffled);
    // Playback can take or reach a row while the person drags it.
    let Some(from) = order.shown_place_on(sql, entry)? else {
        tracing::info!("reorder: the entry {id} is no longer queued, so it moves nothing");
        return Ok(None);
    };
    let beside = |other: Option<&QueueEntryId>| -> Result<Option<i64>, DbError> {
        let Some(other) = other else { return Ok(None) };
        let (other_lane, beside) = row_key(other);
        if other_lane != lane {
            return Err(DbError::bug(
                "reorder a queue entry",
                format!("the gap for {id} names {other}, an entry of the other lane"),
            ));
        }
        Ok(Some(beside))
    };
    let (above, below) = gap.entries();
    let (above, below) = (beside(above)?, beside(below)?);
    if above == Some(entry) || below == Some(entry) {
        tracing::debug!("reorder: the gap names the entry {id} itself, so it stays");
        return Ok(None);
    }
    let before = match below {
        Some(below) if order.shown_place_on(sql, below)?.is_some() => Some(below),
        _ => {
            let above = match above {
                Some(above) => order.shown_place_on(sql, above)?,
                None => None,
            };
            // Every place is past `i64::MIN`, so without an entry above the
            // gap this is the first of the rows.
            order.shown_past_on(sql, above.unwrap_or(i64::MIN), entry)?
        }
    };
    let answer = order.shown_before_on(sql, from)?;
    match lane {
        QueueLane::Manual => move_entry_on(sql, LaneOrder::UpNext, entry, before)?,
        QueueLane::Context => {
            // The row moves in its own order, and also in the shuffled one
            // while shuffle is on, so a move made while shuffled is still
            // there when shuffle is off.
            move_entry_on(sql, LaneOrder::Ordered, entry, before)?;
            if shuffled {
                move_entry_on(sql, LaneOrder::Shuffled, entry, before)?;
            }
        }
    }
    Ok(Some(answer))
}

/// Move the entry to just before `before`, or to the end of its lane without
/// one, in the order `order`. The entry is not the playing one. A context
/// order's cursor moves so it stays on the same track or between the same two.
fn move_entry_on(
    sql: &WriteContext<'_>,
    order: LaneOrder,
    entry: i64,
    before: Option<i64>,
) -> Result<(), DbError> {
    let place_of = |entry: i64| -> Result<i64, DbError> {
        let (place, _) = order
            .entry_on(sql, entry)?
            .ok_or_else(|| DbError::unreadable("the place of a queue entry being moved", entry))?;
        Ok(place)
    };
    let from = place_of(entry)?;
    let to = before.map(place_of).transpose()?;
    let top = order.required_top_on(sql)?;
    let park = |place: i64| order.park_on(sql, entry, place);
    // Where the entry lands, and how a cursor between the two places moves.
    // The rows between the two places shift by one, as `(low, high, delta)`.
    let shifted: Option<(i64, i64, i64)> = match to {
        None => {
            park(top + 1)?;
            None
        }
        Some(to) if to == from => None,
        Some(to) if to < from => {
            park(top + 1)?;
            shift_on(sql, order, to, from - 1, 1)?;
            park(to)?;
            Some((to, from - 1, 1))
        }
        Some(to) => {
            park(top + 1)?;
            shift_on(sql, order, from + 1, to - 1, -1)?;
            park(to - 1)?;
            Some((from + 1, to - 1, -1))
        }
    };
    if let (Some((low, high, delta)), Some(cursor)) = (shifted, order.cursor_on(sql)?) {
        if (low..=high).contains(&cursor) {
            order.move_cursor_on(sql, cursor + delta)?;
        }
    }
    Ok(())
}
