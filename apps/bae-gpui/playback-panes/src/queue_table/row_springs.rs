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
}

/// Where a row on its way is.
enum Place<L> {
    /// Among the table's rows, at `at`. `over` says how the row looks while the
    /// table draws it over the list, at its place there.
    Table { at: usize, over: Option<L> },
    /// Off the table: a copy of a row that left it, fading out `top` down the
    /// view.
    Gone { top: f64, look: L },
}

/// A row on its way: what it has yet to go to its place and to its opacity, as
/// of the last step.
struct Moving<L> {
    /// What the row is; a copy keeps what the row that left was.
    key: RowKey,
    /// How far below its place the row is.
    below: SpringState,
    /// How much more opaque than it ends the row is.
    fade: SpringState,
    /// The spring that the two go on.
    spring: BridgeSpring,
    place: Place<L>,
}

impl<L> Moving<L> {
    /// Whether this is the copy of a row that left the table, fading out.
    fn gone(&self) -> bool {
        matches!(self.place, Place::Gone { .. })
    }

    /// Whether this is the table's row at `at`.
    fn is_at(&self, at: usize) -> bool {
        matches!(self.place, Place::Table { at: of, .. } if of == at)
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

    /// Name each row of the table on its way as the row of `after` at its
    /// place, where `after` has the same rows: the app may have read a row's
    /// entry since, or no longer have it.
    pub(super) fn rename(&mut self, after: &DrawnRows) {
        for row in &mut self.rows {
            if let Place::Table { at, .. } = row.place {
                row.key = after.rows[at].key.clone();
            }
        }
    }

    /// Start the rows of a change from `before` to `after`, as `motion` says,
    /// on top of what each has yet to go. `look` says how a row of `before`
    /// looked, `lifted` names the dropped entry, which is drawn over the list,
    /// and `report_bug` takes a row that leaves the screen with no look.
    pub(super) fn change(
        &mut self,
        motion: &BridgeQueueMotion,
        before: &BridgeQueueTable,
        after: &BridgeQueueTable,
        look: impl Fn(&RowKey) -> Option<L>,
        lifted: Option<&str>,
        report_bug: &dyn Fn(AppBug),
    ) {
        let were = after.rows_before(before);
        let (before, after) = (DrawnRows::of(before), DrawnRows::of(after));
        for leaving in &motion.leaving {
            let was = leaving.index as usize;
            let key = &before.rows[was].key;
            let Some(look) = look(key) else {
                report_bug(AppBug::with_local_detail(
                    "A queue row that leaves the screen has no look kept",
                    format_args!("{key:?}"),
                ));
                continue;
            };
            let row = self.moving(was, key, motion.spring);
            row.below.position += (leaving.from - leaving.to) as f32;
            row.fade.position += (1. - leaving.opacity_to) as f32;
            row.place = if leaving.opacity_to == 0. {
                Place::Gone { top: leaving.to, look }
            } else {
                Place::Table { at: was, over: Some(look) }
            };
        }
        self.follow(&before, &after, &were);
        for start in &motion.starts {
            let at = start.index as usize;
            let row = self.moving(at, &after.rows[at].key, motion.spring);
            row.below.position += start.below as f32;
            row.fade.position += (start.opacity - 1.) as f32;
        }
        if let Some(entry_id) = lifted {
            let key = RowKey::Entry(entry_id.to_owned());
            // One that comes back while its copy fades had no row for the last
            // layout to keep a look of, and looks as the copy does.
            let copy = self.rows.iter().find_map(|row| match &row.place {
                Place::Gone { look, .. } if row.key == key => Some(look),
                _ => None,
            });
            if let Some(look) = look(&key).or_else(|| copy.cloned()) {
                let row = self.rows.iter_mut().find(|row| row.key == key && !row.gone());
                if let Some(Place::Table { over, .. }) = row.map(|row| &mut row.place) {
                    *over = Some(look);
                }
            }
        }
    }

    /// Take each row on its way from its place among the rows of `before` to
    /// its place among the rows of `after`, where `were` gives the row of
    /// `before` that each row of `after` was. A row that `after` has not goes,
    /// and one that was drawn over the list fades out from where it was.
    fn follow(&mut self, before: &DrawnRows, after: &DrawnRows, were: &[Option<usize>]) {
        let mut now = vec![None; before.rows.len()];
        for (at, was) in were.iter().enumerate() {
            if let Some(was) = *was {
                now[was] = Some(at);
            }
        }
        self.rows.retain_mut(|row| {
            let Place::Table { at, over } = &mut row.place else { return true };
            let was = *at;
            if let Some(to) = now[was] {
                *at = to;
                row.key = after.rows[to].key.clone();
                return true;
            }
            let Some(look) = over.take() else { return false };
            row.fade.position += 1.;
            row.place = Place::Gone { top: before.rows[was].top - before.offset, look };
            true
        });
    }

    /// The list draws the row `key`, the table's row at `at`. When a copy of the
    /// row still fades out, the row has come back: it takes the copy's springs
    /// and goes on from where and how opaque the copy shows. `top` answers how
    /// far down the view the list draws it. An unread row takes over no copy:
    /// its place names it, which tells no row that left from one that came.
    pub(super) fn drew(&mut self, key: &RowKey, at: usize, top: impl FnOnce() -> f64) {
        if matches!(key, RowKey::Unread(..)) {
            return;
        }
        let copy = self.rows.iter().enumerate().find_map(|(index, row)| match &row.place {
            Place::Gone { top, look } if row.key == *key => Some((index, *top, look.clone())),
            _ => None,
        });
        let Some((index, from, look)) = copy else { return };
        // A row that a change drew over the list, as a dropped one, stays there.
        let over = matches!(
            self.on_its_way(key),
            Some(Moving { place: Place::Table { over: Some(_), .. }, .. })
        );
        let mut back = self.rows.remove(index);
        back.place = Place::Table { at, over: over.then_some(look) };
        back.below.position += (from - top()) as f32;
        // A copy ends unseen, and a row ends opaque.
        back.fade.position -= 1.;
        // The row goes on from its copy alone, without the springs that a change
        // gave it before the list drew it.
        self.rows.retain(|row| row.key != *key && !row.is_at(at));
        self.rows.push(back);
    }

    /// The table scrolled `by` points with no change of its rows: the rows that
    /// left it scroll with it.
    pub(super) fn scrolled(&mut self, by: f64) {
        for row in &mut self.rows {
            if let Place::Gone { top, .. } = &mut row.place {
                *top -= by;
            }
        }
    }

    /// The table's row at `at`, which is `key`, on its way on `spring`, from
    /// where it shows.
    fn moving(&mut self, at: usize, key: &RowKey, spring: BridgeSpring) -> &mut Moving<L> {
        let index = match self.rows.iter().position(|row| row.is_at(at)) {
            Some(index) => index,
            None => {
                self.rows.push(Moving {
                    key: key.clone(),
                    below: SpringState::default(),
                    fade: SpringState::default(),
                    spring,
                    place: Place::Table { at, over: None },
                });
                self.rows.len() - 1
            }
        };
        let row = &mut self.rows[index];
        row.key = key.clone();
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
            Some(Moving { place: Place::Table { over: Some(_), .. }, .. }) => 0.,
            Some(row) => (1. + row.fade.position).clamp(0., 1.),
            None => 1.,
        }
    }

    /// The rows drawn over the list, where `drawn` has the table's rows: each
    /// with how far down the view its place is, how it looks, how far below that
    /// place it is and how opaque it is.
    pub(super) fn over(&self, drawn: &DrawnRows, window: &Window) -> Vec<(f64, &L, Pixels, f32)> {
        self.rows
            .iter()
            .filter_map(|row| {
                let (top, look, ends) = match &row.place {
                    Place::Table { at, over } => {
                        (drawn.rows[*at].top - drawn.offset, over.as_ref()?, 1.)
                    }
                    Place::Gone { top, look } => (*top, look, 0.),
                };
                let below = window.pixel_snap(px(row.below.position));
                Some((top, look, below, (ends + row.fade.position).clamp(0., 1.)))
            })
            .collect()
    }
}
