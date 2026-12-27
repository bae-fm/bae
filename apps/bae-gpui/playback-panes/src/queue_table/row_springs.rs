//! The springs that move the queue's rows from where the bridge says each one
//! starts, and fade the rows that leave and come.

use std::time::Instant;

use bae_gpui_bae_kit::{
    diagnostics::AppBug, BridgeQueueLane, BridgeQueueMotion, BridgeQueueRow, BridgeQueueTable,
    BridgeSpring,
};
use bae_gpui_components::{spring_config, spring_rests, OPACITY_REST, POINTS_REST};
use gpui::{px, Pixels, SpringState, Window};

/// What a row of the table is, from one layout to the next.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum RowKey {
    Heading(BridgeQueueLane),
    Entry(String),
    /// A row whose entry has not arrived, by its place among its lane's rows
    /// that take room.
    Unread(BridgeQueueLane, u32),
    Failure,
}

/// A row of a laid-out table: what it is, and how far down the table's content
/// it starts.
pub(super) struct PlacedRow {
    pub(super) key: RowKey,
    pub(super) top: f64,
}

/// A laid-out table's rows from its top down, and how far it is scrolled.
pub(super) struct DrawnRows {
    pub(super) rows: Vec<PlacedRow>,
    pub(super) offset: f64,
}

impl DrawnRows {
    pub(super) fn of(table: &BridgeQueueTable) -> Self {
        let rows = table.rows().into_iter().map(|placed| {
            let key = match placed.row {
                BridgeQueueRow::Heading(lane) => RowKey::Heading(lane),
                BridgeQueueRow::Failure => RowKey::Failure,
                BridgeQueueRow::Entry { entry_id: Some(entry_id), .. } => RowKey::Entry(entry_id),
                BridgeQueueRow::Entry { lane, place, entry_id: None } => {
                    RowKey::Unread(lane, place)
                }
            };
            PlacedRow { key, top: placed.top }
        });
        Self { rows: rows.collect(), offset: table.drawn_offset() }
    }

    /// The row `key`, if the table has it.
    pub(super) fn find(&self, key: &RowKey) -> Option<&PlacedRow> {
        self.rows.iter().find(|row| row.key == *key)
    }
}

/// A row that the table draws over the list, which looks as `look` says.
pub(super) enum Over<L> {
    /// A row of the table, drawn at its place there.
    Kept(L),
    /// A row that left the table, fading out `top` down the view.
    Gone { top: f64, look: L },
}

/// A row on its way: what it has yet to go to its place and to its opacity, as
/// of the last step.
struct Moving<L> {
    key: RowKey,
    /// How far below its place the row is.
    below: SpringState,
    /// How much more opaque than it ends the row is.
    fade: SpringState,
    /// The spring that the two go on.
    spring: BridgeSpring,
    over: Option<Over<L>>,
}

impl<L> Moving<L> {
    /// Whether this is the copy of a row that left the table, fading out.
    fn gone(&self) -> bool {
        matches!(self.over, Some(Over::Gone { .. }))
    }
}

/// The rows on their way, each on its own spring state.
pub(super) struct RowSprings<L> {
    rows: Vec<Moving<L>>,
    /// The time of the states.
    sampled: Option<Instant>,
}

impl<L> Default for RowSprings<L> {
    fn default() -> Self {
        Self { rows: Vec::new(), sampled: None }
    }
}

impl<L: Clone> RowSprings<L> {
    pub(super) fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    pub(super) fn clear(&mut self) {
        self.rows.clear();
    }

    /// Bring the states to `now` and let the rows at rest go. Whether a row
    /// shows on another device pixel of `window` or at another opacity than
    /// before the step, or has gone.
    pub(super) fn step(&mut self, now: Instant, window: &Window) -> bool {
        let Some(sampled) = self.sampled.replace(now) else { return false };
        let elapsed = (now - sampled).as_secs_f32();
        let shows = |row: &Moving<L>| {
            let opacity = (row.fade.position * 255.).round();
            (window.pixel_snap(px(row.below.position)), opacity)
        };
        let mut changed = false;
        self.rows.retain_mut(|row| {
            let before = shows(row);
            let spring = spring_config(row.spring);
            row.below = spring.step(row.below, 0., elapsed);
            row.fade = spring.step(row.fade, 0., elapsed);
            let rests =
                spring_rests(row.below, POINTS_REST) && spring_rests(row.fade, OPACITY_REST);
            changed |= rests || shows(row) != before;
            !rests
        });
        changed
    }

    /// Name each row on its way whose entry was unread as the row of `after`
    /// that it is, where `were` gives the row of `before` that each row of
    /// `after` was: an unread row is named by its place, which a change moves,
    /// and by its entry's id once that arrives.
    pub(super) fn rekey(&mut self, before: &DrawnRows, after: &DrawnRows, were: &[Option<usize>]) {
        for row in &mut self.rows {
            // A copy fading out keeps the name of the row that left.
            if row.gone() || !matches!(row.key, RowKey::Unread(..)) {
                continue;
            }
            let Some(was) = before.rows.iter().position(|of| of.key == row.key) else { continue };
            let Some(now) = were.iter().position(|of| *of == Some(was)) else { continue };
            row.key = after.rows[now].key.clone();
        }
    }

    /// Start the rows of a change from `before` to `after`, as `motion` says,
    /// on top of what each has yet to go. `look` says how a row of `before`
    /// looked, `lifted` names the dropped entry, which is drawn over the list,
    /// and `report_bug` takes a row that leaves the screen with no look.
    pub(super) fn change(
        &mut self,
        motion: &BridgeQueueMotion,
        before: &DrawnRows,
        after: &DrawnRows,
        look: impl Fn(&RowKey) -> Option<L>,
        lifted: Option<&str>,
        report_bug: &dyn Fn(AppBug),
    ) {
        for start in &motion.starts {
            let row = self.moving(&after.rows[start.index as usize].key, motion.spring);
            row.below.position += start.below as f32;
            row.fade.position += (start.opacity - 1.) as f32;
        }
        for leaving in &motion.leaving {
            let key = &before.rows[leaving.index as usize].key;
            let Some(look) = look(key) else {
                report_bug(AppBug::with_local_detail(
                    "A queue row that leaves the screen has no look kept",
                    format_args!("{key:?}"),
                ));
                continue;
            };
            let row = self.moving(key, motion.spring);
            row.below.position += (leaving.from - leaving.to) as f32;
            row.fade.position += (1. - leaving.opacity_to) as f32;
            row.over = Some(if leaving.opacity_to == 0. {
                Over::Gone { top: leaving.to, look }
            } else {
                Over::Kept(look)
            });
        }
        // A row that was drawn over the list and left the table off screen fades
        // out from where it was.
        self.rows.retain_mut(|row| {
            if row.gone() || after.find(&row.key).is_some() {
                return true;
            }
            match (row.over.take(), before.find(&row.key)) {
                (Some(Over::Kept(look)), Some(was)) => {
                    row.fade.position += 1.;
                    row.over = Some(Over::Gone { top: was.top - before.offset, look });
                    true
                }
                _ => false,
            }
        });
        if let Some(entry_id) = lifted {
            let key = RowKey::Entry(entry_id.to_owned());
            if let Some(row) = self.rows.iter_mut().find(|row| row.key == key) {
                if let Some(look) = look(&key) {
                    row.over = Some(Over::Kept(look));
                }
            }
        }
    }

    /// The list draws the row `key`. When a copy of the row still fades out,
    /// the row has come back: it takes the copy's springs and goes on from
    /// where and how opaque the copy shows. `top` answers how far down the view
    /// the list draws it. An unread row takes over no copy: its place names it,
    /// which tells no row that left from one that came.
    pub(super) fn drew(&mut self, key: &RowKey, top: impl FnOnce() -> f64) {
        if matches!(key, RowKey::Unread(..)) {
            return;
        }
        let copy = self.rows.iter().enumerate().find_map(|(at, row)| match row.over {
            Some(Over::Gone { top, .. }) if row.key == *key => Some((at, top)),
            _ => None,
        });
        let Some((at, from)) = copy else { return };
        let mut back = self.rows.remove(at);
        back.over = None;
        back.below.position += (from - top()) as f32;
        // A copy ends unseen, and a row ends opaque.
        back.fade.position -= 1.;
        // The row goes on from its copy alone, without the springs that a change
        // gave it before the list drew it.
        self.rows.retain(|row| row.key != *key);
        self.rows.push(back);
    }

    /// The table scrolled `by` points with no change of its rows: the rows that
    /// left it scroll with it.
    pub(super) fn scrolled(&mut self, by: f64) {
        for row in &mut self.rows {
            if let Some(Over::Gone { top, .. }) = &mut row.over {
                *top -= by;
            }
        }
    }

    /// The row `key` of the table on its way on `spring`, from where it shows.
    fn moving(&mut self, key: &RowKey, spring: BridgeSpring) -> &mut Moving<L> {
        let at = match self.rows.iter().position(|row| row.key == *key && !row.gone()) {
            Some(at) => at,
            None => {
                self.rows.push(Moving {
                    key: key.clone(),
                    below: SpringState::default(),
                    fade: SpringState::default(),
                    spring,
                    over: None,
                });
                self.rows.len() - 1
            }
        };
        let row = &mut self.rows[at];
        row.spring = spring;
        row
    }

    /// The row `key` of the table, if it is on its way.
    fn on_its_way(&self, key: &RowKey) -> Option<&Moving<L>> {
        self.rows.iter().find(|row| row.key == *key && !row.gone())
    }

    /// How far below its place the row `key` is drawn, in whole device pixels.
    pub(super) fn below(&self, key: &RowKey, window: &Window) -> Pixels {
        let row = self.on_its_way(key);
        row.map_or(px(0.), |row| window.pixel_snap(px(row.below.position)))
    }

    /// How opaque the list draws its row `key`: not at all while the table draws
    /// it over the list.
    pub(super) fn opacity(&self, key: &RowKey) -> f32 {
        match self.on_its_way(key) {
            Some(row) if row.over.is_some() => 0.,
            Some(row) => (1. + row.fade.position).clamp(0., 1.),
            None => 1.,
        }
    }

    /// The rows drawn over the list, each with how far below its place it is and
    /// how opaque it is.
    pub(super) fn over(
        &self,
        window: &Window,
    ) -> impl Iterator<Item = (&RowKey, &Over<L>, Pixels, f32)> + use<'_, L> {
        let snapped: Vec<_> = self
            .rows
            .iter()
            .filter_map(|row| {
                let over = row.over.as_ref()?;
                let ends = match over {
                    Over::Kept(_) => 1.,
                    Over::Gone { .. } => 0.,
                };
                let below = window.pixel_snap(px(row.below.position));
                Some((&row.key, over, below, (ends + row.fade.position).clamp(0., 1.)))
            })
            .collect();
        snapped.into_iter()
    }
}
