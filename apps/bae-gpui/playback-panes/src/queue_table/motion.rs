//! The motion of the table's rows: what each layout pass laid out, the springs
//! a change of the rows starts, and the rows drawn over the list meanwhile.

use std::{cell::RefCell, ops::Range, rc::Rc};

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_queue_motion, theme::ThemeSpace, BridgeError, BridgePlaybackContext, BridgeQueueLane,
    BridgeQueuePart, BridgeQueueReadEntry, BridgeQueueTable,
};
use bae_gpui_bae_kit_services::{ImageCore, LibraryCalls, LibrarySessionHandle};
use bae_gpui_bae_kit_views::next_frame::on_next_frame;
use bae_gpui_services::{outputs::OutputCalls, track_save::TrackSave};
use gpui::{
    div, px, App, Context, Entity, EntityId, IntoElement, ParentElement, Pixels, Styled, Window,
};

use super::{
    row_springs::{DrawnRows, Over, RowKey, RowSprings},
    GpuiQueuePlaceholderRow, GpuiQueueTable, QueueHeading, QueueRow, Shown, PITCH,
};
use crate::queue_entry_row::{entry_frame, QueueEntryRow};

/// How a row on screen looked, which a picture of it is drawn from.
#[derive(Clone)]
pub(super) enum RowLook<V> {
    Entry(V),
    Heading(QueueHeading),
    Placeholder,
    Failure(BridgeError),
}

type Look<H, C, E, I> = RowLook<Entity<QueueEntryRow<H, C, E, I>>>;

/// What the last layout pass laid out.
struct LaidOut<V> {
    table: BridgeQueueTable,
    /// The rows that were on screen.
    looks: Vec<(RowKey, RowLook<V>)>,
    /// What played, and the upcoming list that its tracks were read from.
    playing: Option<(BridgePlaybackContext, Option<EntityId>)>,
}

/// The table's rows on their way.
pub(super) struct QueueMotion<V> {
    /// Which the rows of the list read as they are placed.
    pub(super) springs: Rc<RefCell<RowSprings<RowLook<V>>>>,
    last: Option<LaidOut<V>>,
    /// The list's items that take no room, as of this layout pass.
    hidden: Vec<usize>,
    /// The heights the list last laid out Up next's heading, the context's
    /// heading and the failure with.
    heights: [Option<f64>; 3],
    /// The entry that a drop moved, which the next change draws over the list.
    lifted: Option<String>,
    /// Whether this layout pass changed the rows.
    changed: bool,
    /// Whether the motion's next frame is asked for.
    frame_asked: bool,
}

impl<V> Default for QueueMotion<V> {
    fn default() -> Self {
        Self {
            springs: Rc::default(),
            last: None,
            hidden: Vec::new(),
            heights: [None; 3],
            lifted: None,
            changed: false,
            frame_asked: false,
        }
    }
}

/// Where a heading's or the failure's height is kept in [`QueueMotion`].
fn height_slot(row: QueueRow) -> Option<usize> {
    match row {
        QueueRow::Header(BridgeQueueLane::Manual) => Some(0),
        QueueRow::Header(BridgeQueueLane::Context) => Some(1),
        QueueRow::Failure => Some(2),
        QueueRow::Item { .. } => None,
    }
}

fn points(pixels: Pixels) -> f64 {
    f64::from(f32::from(pixels))
}

impl<V> QueueMotion<V> {
    /// Have the next change draw the entry `entry_id` of `lane`, dropped from
    /// the list's item `item`, over the list, moving from that item.
    pub(super) fn drop_row(
        &mut self,
        lane: BridgeQueueLane,
        entry_id: &str,
        item: usize,
        start: usize,
    ) {
        self.lifted = Some(entry_id.to_owned());
        // A drag that scrolled its row far off screen leaves it out of the
        // rows read near the screen.
        let Some(last) = &mut self.last else { return };
        let place = u32::try_from(item.saturating_sub(start)).expect("a place in a lane");
        for part in &mut last.table.parts {
            let BridgeQueuePart::Entries { lane: of, count, read, .. } = part else { continue };
            if *of != lane || place >= *count || read.iter().any(|r| r.entry_id == entry_id) {
                continue;
            }
            let at = read.partition_point(|r| r.place < place);
            if read.get(at).is_none_or(|r| r.place != place) {
                read.insert(at, BridgeQueueReadEntry { place, entry_id: entry_id.to_owned() });
            }
        }
    }

    /// How many of the list's items before `item` take no room.
    fn hidden_before(&self, item: usize) -> usize {
        self.hidden.partition_point(|hidden| *hidden < item)
    }
}

impl<H: LibrarySessionHandle + LibraryCalls, C: OutputCalls, E: TrackSave, I: ImageCore>
    GpuiQueueTable<H, C, E, I>
{
    /// What the list's item `item` is, from one layout to the next; none for an
    /// item that draws nothing.
    pub(super) fn row_key(&self, item: usize, cx: &App) -> Option<RowKey> {
        Some(match self.rows.row(item)? {
            QueueRow::Header(lane) => RowKey::Heading(lane),
            QueueRow::Failure => RowKey::Failure,
            QueueRow::Item { lane, place } => match self.shown(lane, place, cx) {
                Shown::Entry(entry) => RowKey::Entry(entry.entry_id),
                Shown::Placeholder => {
                    let (start, _) = self.rows.lane(lane).expect("an item of a lane");
                    let hidden = self.motion.hidden_before(item) - self.motion.hidden_before(start);
                    RowKey::Unread(lane, super::bridge_place(place - hidden))
                }
                Shown::Nothing => return None,
            },
        })
    }

    /// The table as the list draws it now, in a view `view_height` tall.
    fn laid_out(&self, view_height: Pixels, cx: &App) -> BridgeQueueTable {
        let [manual, context, failure] = self.motion.heights;
        let mut parts = Vec::new();
        let entries = |lane, near: Range<usize>| {
            let (start, count) = self.rows.lane(lane).expect("a lane the table has");
            let before = self.motion.hidden_before(start);
            let room = |place| {
                let item = start + place;
                let hidden = self.motion.hidden_before(item);
                let takes_room = self.motion.hidden.get(hidden) != Some(&item);
                takes_room.then(|| place - (hidden - before))
            };
            let read = near
                .filter_map(|place| {
                    let at = room(place)?;
                    let Shown::Entry(entry) = self.shown(lane, place, cx) else { return None };
                    let place = super::bridge_place(at);
                    Some(BridgeQueueReadEntry { place, entry_id: entry.entry_id })
                })
                .collect();
            let hidden = self.motion.hidden_before(start + count) - before;
            BridgeQueuePart::Entries {
                lane,
                count: super::bridge_place(count - hidden),
                row_height: points(PITCH),
                read,
            }
        };
        // Both headings are the same component, so one measured stands for
        // the other until the list lays it out.
        if self.rows.manual_header {
            let height = manual.or(context).unwrap_or_default();
            parts.push(BridgeQueuePart::Heading { lane: BridgeQueueLane::Manual, height });
        }
        // Up next is read whole.
        parts.push(entries(BridgeQueueLane::Manual, 0..self.rows.manual));
        if let Some(rows) = self.rows.context {
            let height = context.or(manual).unwrap_or_default();
            parts.push(BridgeQueuePart::Heading { lane: BridgeQueueLane::Context, height });
            let (start, count) =
                self.rows.lane(BridgeQueueLane::Context).expect("the context lane shows");
            let screen = self.painted.len();
            let near = self.painted.start.saturating_sub(screen).saturating_sub(start).min(count)
                ..(self.painted.end + screen).saturating_sub(start).min(count);
            parts.push(entries(BridgeQueueLane::Context, near));
            if rows.failure {
                parts.push(BridgeQueuePart::Failure { height: failure.unwrap_or_default() });
            }
        }
        let mut table = BridgeQueueTable {
            offset: 0.,
            view_height: points(view_height),
            space_after: points(ThemeSpace::RELATED),
            parts,
        };
        let top = self.list.logical_scroll_top();
        let above = top.item_ix - self.motion.hidden_before(top.item_ix);
        let rows = table.rows();
        table.offset = rows.get(above).map_or_else(
            || rows.last().map_or(0., |row| row.top + row.height),
            |row| row.top + points(top.offset_in_item),
        );
        table
    }

    /// Before the list lays out its items in a view `view_height` tall: when
    /// the table has other rows than the last pass laid out, start them moving.
    pub(super) fn start_motion(
        &mut self,
        view_height: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.motion.changed = false;
        self.motion.hidden = if self.removing.is_empty() && self.held.is_empty() {
            Vec::new()
        } else {
            (0..self.rows.len()).filter(|item| self.draws_nothing(*item, cx)).collect()
        };
        let lifted = self.motion.lifted.take();
        if cx.reduce_motion() {
            self.motion.springs.borrow_mut().clear();
            return;
        }
        let after = self.laid_out(view_height, cx);
        let Some(last) = &self.motion.last else { return };
        if last.table.parts == after.parts {
            return;
        }
        let replaced = self.replaced(last, &after, cx);
        let mut springs = self.motion.springs.borrow_mut();
        springs.step(cx.background_executor().now(), window);
        if replaced {
            springs.clear();
        }
        let Some(motion) = bridge_queue_motion(last.table.clone(), after.clone(), replaced) else {
            return;
        };
        let look = |key: &RowKey| {
            last.looks.iter().find(|(of, _)| of == key).map(|(_, look)| look.clone())
        };
        let (before, now) = (DrawnRows::of(&last.table), DrawnRows::of(&after));
        springs.change(&motion, &before, &now, look, lifted.as_deref());
        let moving = !springs.is_empty();
        drop(springs);
        self.motion.changed = true;
        if moving {
            self.ask_frame(window, cx);
        }
    }

    /// Whether another list replaced what's playing from since `last`: another
    /// context or upcoming list, or none of the tracks read then.
    fn replaced(
        &self,
        last: &LaidOut<Entity<QueueEntryRow<H, C, E, I>>>,
        after: &BridgeQueueTable,
        cx: &App,
    ) -> bool {
        let (Some(before), Some(now)) = (&last.playing, self.playing(cx)) else { return false };
        let ids = |table: &BridgeQueueTable| -> Vec<String> {
            let read = table.parts.iter().filter_map(|part| match part {
                BridgeQueuePart::Entries { lane: BridgeQueueLane::Context, read, .. } => Some(read),
                _ => None,
            });
            read.flatten().map(|read| read.entry_id.clone()).collect()
        };
        let (old, new) = (ids(&last.table), ids(after));
        let none_stays =
            !old.is_empty() && !new.is_empty() && old.iter().all(|id| !new.contains(id));
        *before != now || none_stays
    }

    fn playing(&self, cx: &App) -> Option<(BridgePlaybackContext, Option<EntityId>)> {
        let store = self.store.read(cx);
        let list = store.upcoming_moves(cx).map(|(list, _)| list);
        Some((store.queue_context(cx)?.clone(), list))
    }

    /// After the list laid out its items: keep what it laid out, and give the
    /// rows drawn over it, each with how far down the view it goes.
    pub(super) fn keep_laid_out(
        &mut self,
        view_height: Pixels,
        width: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<(Pixels, gpui::AnyElement)> {
        let mut on_screen = Vec::new();
        let mut item = self.list.logical_scroll_top().item_ix;
        let foot = self.list.viewport_bounds().bottom();
        while let Some(bounds) = self.list.bounds_for_item(item).filter(|b| b.top() < foot) {
            if let Some(slot) = self.rows.row(item).and_then(height_slot) {
                let padding =
                    if item + 1 == self.rows.len() { ThemeSpace::RELATED } else { px(0.) };
                self.motion.heights[slot] = Some(points(bounds.size.height - padding));
            }
            on_screen.push(item);
            item += 1;
        }
        // How each row on screen looks.
        let looks: Vec<(RowKey, Look<H, C, E, I>)> = on_screen
            .into_iter()
            .filter_map(|item| {
                let key = self.row_key(item, cx)?;
                let look = match self.rows.row(item)? {
                    QueueRow::Header(lane) => RowLook::Heading(self.heading_shows(lane, cx)),
                    QueueRow::Failure => {
                        RowLook::Failure(self.store.read(cx).upcoming_failure(cx)?.clone())
                    }
                    QueueRow::Item { lane, place } => match self.shown(lane, place, cx) {
                        Shown::Entry(entry) => {
                            RowLook::Entry(self.views.get(&entry.entry_id)?.clone())
                        }
                        Shown::Placeholder => RowLook::Placeholder,
                        Shown::Nothing => return None,
                    },
                };
                Some((key, look))
            })
            .collect();
        let table = self.laid_out(view_height, cx);
        let drawn = DrawnRows::of(&table);
        if let Some(last) = self.motion.last.as_ref().filter(|_| !self.motion.changed) {
            let by = drawn.offset - last.table.drawn_offset();
            self.motion.springs.borrow_mut().scrolled(by);
        }
        let over = self.draw_over(&drawn, width, window, cx);
        let playing = self.playing(cx);
        self.motion.last = Some(LaidOut { table, looks, playing });
        over
    }

    /// The pictures of the rows drawn over the list, over the rows `drawn`.
    fn draw_over(
        &mut self,
        drawn: &DrawnRows,
        width: Pixels,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<(Pixels, gpui::AnyElement)> {
        let springs = self.motion.springs.clone();
        let springs = springs.borrow();
        springs
            .over(window)
            .filter_map(|(key, over, below, opacity)| {
                let (top, look) = match over {
                    Over::Kept(look) => (drawn.find(key)?.top - drawn.offset, look),
                    Over::Gone { top, look } => (*top, look),
                };
                let picture = self.picture(look, window, cx);
                let picture = div().w(width).opacity(opacity).child(picture);
                Some((px(top as f32) + below, picture.into_any_element()))
            })
            .collect()
    }

    /// A row drawn as `look` says.
    fn picture(
        &mut self,
        look: &Look<H, C, E, I>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        match look {
            RowLook::Entry(row) => row.update(cx, |row, cx| row.picture(window, cx)),
            RowLook::Heading(heading) => self.heading_element(heading, cx),
            RowLook::Placeholder => {
                let theme = self.actions.theme().read(cx).theme();
                let placeholder = GpuiQueuePlaceholderRow { theme }.element();
                entry_frame().child(placeholder).into_any_element()
            }
            RowLook::Failure(error) => self.failure_element(error, cx),
        }
    }

    /// Ask for the motion's next frame, once however many changes move rows.
    fn ask_frame(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if std::mem::replace(&mut self.motion.frame_asked, true) {
            return;
        }
        let table = cx.weak_entity();
        on_next_frame(window, cx, "Move the queue's rows", move |window, cx| {
            // A table that has gone has no rows to move.
            table.update_unless_released(cx, |table, cx| table.step_motion(window, cx));
        });
    }

    /// Move the rows to where they are at this frame, and draw only when one
    /// reaches another device pixel or another opacity.
    fn step_motion(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.motion.frame_asked = false;
        let mut springs = self.motion.springs.borrow_mut();
        if springs.step(cx.background_executor().now(), window) {
            cx.notify();
        }
        let moving = !springs.is_empty();
        drop(springs);
        if moving {
            self.ask_frame(window, cx);
        }
    }

    /// The table as the last layout pass gave it to the model, for a test that
    /// compares it with what the list drew.
    #[cfg(feature = "test-utils")]
    pub fn laid_out_table(&self) -> Option<&BridgeQueueTable> {
        self.motion.last.as_ref().map(|last| &last.table)
    }
}
