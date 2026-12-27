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
    div, px, size, App, AvailableSpace, Context, Entity, IntoElement, ParentElement, Pixels, Size,
    Styled, Window,
};

use super::{
    row_springs::{DrawnRows, Over, RowKey, RowSprings},
    GpuiQueueTable, QueueHeading, QueueRow, Shown, PITCH,
};
use crate::queue_entry_row::QueueEntryRow;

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
    /// What played.
    playing: Option<BridgePlaybackContext>,
    /// The entries that the moves then out had dragged.
    held: Vec<String>,
}

/// The table's rows on their way.
pub(super) struct QueueMotion<V> {
    /// Which the rows of the list read as they are placed.
    pub(super) springs: Rc<RefCell<RowSprings<RowLook<V>>>>,
    last: Option<LaidOut<V>>,
    /// The list's items that take no room, as of this layout pass.
    hidden: Vec<usize>,
    /// The height of each of [`MEASURED`] that the table has, as the list lays
    /// it out.
    heights: [Option<f64>; 3],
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
            changed: false,
            frame_asked: false,
        }
    }
}

/// The rows whose heights depend on what they show, in the order
/// [`QueueMotion`] keeps their heights.
const MEASURED: [QueueRow; 3] = [
    QueueRow::Header(BridgeQueueLane::Manual),
    QueueRow::Header(BridgeQueueLane::Context),
    QueueRow::Failure,
];

/// Where a row's height is kept in [`QueueMotion`]; none for an entry's row,
/// which is [`PITCH`] tall, to the device pixel.
fn height_slot(row: QueueRow) -> Option<usize> {
    MEASURED.iter().position(|measured| *measured == row)
}

fn points(pixels: Pixels) -> f64 {
    f64::from(f32::from(pixels))
}

impl<V> QueueMotion<V> {
    /// Have the last layout read the dragged entry `entry_id` of `lane` at the
    /// list's item `item`: a drag that scrolled its row far off screen leaves it
    /// out of the rows read near the screen.
    pub(super) fn read_dragged_row(
        &mut self,
        lane: BridgeQueueLane,
        entry_id: &str,
        item: usize,
        start: usize,
    ) {
        let last = self.last.as_mut().expect("an entry is dragged from a table that has laid out");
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

    /// Measure at `width` each of [`MEASURED`] that the table has and the list
    /// has not laid out.
    fn measure_heights(&mut self, width: Pixels, window: &mut Window, cx: &mut Context<Self>) {
        let context = self.rows.context;
        let has = [
            self.rows.manual_header,
            context.is_some(),
            context.is_some_and(|context| context.failure),
        ];
        for ((slot, row), has) in MEASURED.into_iter().enumerate().zip(has) {
            if !has {
                self.motion.heights[slot] = None;
                continue;
            }
            if self.motion.heights[slot].is_some() {
                continue;
            }
            let mut element = match row {
                QueueRow::Header(lane) => self.heading_element(&self.heading_shows(lane, cx), cx),
                QueueRow::Failure => self.failure(cx),
                QueueRow::Item { .. } => unreachable!("an entry's row is not measured"),
            };
            let available = size(AvailableSpace::Definite(width), AvailableSpace::MinContent);
            let height = element.layout_as_root(available, window, cx).height;
            self.motion.heights[slot] = Some(points(height));
        }
    }

    /// The table as the list draws it now, in a view `view_height` tall.
    fn laid_out(&self, view_height: Pixels, window: &Window, cx: &App) -> BridgeQueueTable {
        let height = |row| {
            let slot = height_slot(row).expect("a heading or the failure");
            self.motion.heights[slot].expect("each heading and failure of the table is measured")
        };
        let top = self.list.logical_scroll_top();
        // GPUI draws a height as a whole number of device pixels.
        let pitch = window.pixel_snap(PITCH);
        // No more rows than this are on screen at once.
        let screen = (view_height / pitch).ceil() as usize + MEASURED.len();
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
                row_height: points(pitch),
                read,
            }
        };
        if self.rows.manual_header {
            let height = height(QueueRow::Header(BridgeQueueLane::Manual));
            parts.push(BridgeQueuePart::Heading { lane: BridgeQueueLane::Manual, height });
        }
        // Up next is read whole.
        parts.push(entries(BridgeQueueLane::Manual, 0..self.rows.manual));
        if let Some(rows) = self.rows.context {
            let heading = height(QueueRow::Header(BridgeQueueLane::Context));
            parts
                .push(BridgeQueuePart::Heading { lane: BridgeQueueLane::Context, height: heading });
            let (start, count) =
                self.rows.lane(BridgeQueueLane::Context).expect("the context lane shows");
            // The rows near the screen: a screen above it and one below.
            let near = top.item_ix.saturating_sub(screen + start).min(count)
                ..(top.item_ix + 2 * screen).saturating_sub(start).min(count);
            parts.push(entries(BridgeQueueLane::Context, near));
            if rows.failure {
                parts.push(BridgeQueuePart::Failure { height: height(QueueRow::Failure) });
            }
        }
        let mut table = BridgeQueueTable {
            offset: 0.,
            view_height: points(view_height),
            space_after: points(window.pixel_snap(ThemeSpace::RELATED)),
            parts,
        };
        let above = top.item_ix - self.motion.hidden_before(top.item_ix);
        let rows = table.rows();
        table.offset = rows.get(above).map_or_else(
            || rows.last().map_or(0., |row| row.top + row.height),
            |row| row.top + points(top.offset_in_item),
        );
        table
    }

    /// Before the list lays out its items in a view of `view` size: when the
    /// table has other rows than the last pass laid out, start them moving.
    /// `drawn_before` says whether the last frame drew the table.
    pub(super) fn start_motion(
        &mut self,
        view: Size<Pixels>,
        drawn_before: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.motion.changed = false;
        self.motion.hidden = if self.removing.is_empty() && self.held.is_empty() {
            Vec::new()
        } else {
            (0..self.rows.len()).filter(|item| self.draws_nothing(*item, cx)).collect()
        };
        // A table that the last frame did not draw, such as one whose queue had
        // emptied, has no rows on screen to move from.
        if !drawn_before {
            self.motion.last = None;
        }
        if !drawn_before || cx.reduce_motion() {
            self.motion.springs.borrow_mut().clear();
        }
        if cx.reduce_motion() {
            return;
        }
        self.measure_heights(view.width, window, cx);
        let after = self.laid_out(view.height, window, cx);
        let Some(last) = &self.motion.last else { return };
        if last.table.parts == after.parts {
            return;
        }
        let replaced = self.replaced(last, &after, cx);
        // The entry that a drop since the last layout moved.
        let lifted = self
            .held
            .iter()
            .map(|held| held.dragged.as_str())
            .find(|dragged| !last.held.iter().any(|held| held == dragged));
        let mut springs = self.motion.springs.borrow_mut();
        springs.step(cx.background_executor().now(), window);
        if replaced {
            springs.clear();
        }
        let (before, now) = (DrawnRows::of(&last.table), DrawnRows::of(&after));
        springs.rekey(&before, &now, &after.rows_before(&last.table));
        let Some(mut motion) = bridge_queue_motion(last.table.clone(), after.clone(), replaced)
        else {
            return;
        };
        // The model and the list round their sums of heights apart, so the model
        // can have a row leave from the foot that the list starts there and draws
        // none of. A row that the list draws starts a device pixel or more above.
        let foot = last.table.view_height - 0.5 / f64::from(window.scale_factor());
        motion.leaving.retain(|leaving| leaving.from < foot);
        let look = |key: &RowKey| {
            last.looks.iter().find(|(of, _)| of == key).map(|(_, look)| look.clone())
        };
        springs.change(&motion, &before, &now, look, lifted, &*self.report_bug);
        let moving = !springs.is_empty();
        drop(springs);
        self.motion.changed = true;
        if moving {
            self.ask_frame(window, cx);
        }
    }

    /// Whether another list replaced what's playing from since `last`: another
    /// context, or none of the tracks read then.
    fn replaced(
        &self,
        last: &LaidOut<Entity<QueueEntryRow<H, C, E, I>>>,
        after: &BridgeQueueTable,
        cx: &App,
    ) -> bool {
        let now = self.store.read(cx).queue_context(cx);
        let (Some(before), Some(now)) = (&last.playing, now) else { return false };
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
        before != now || none_stays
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
                let last = item + 1 == self.rows.len();
                let padding = if last { window.pixel_snap(ThemeSpace::RELATED) } else { px(0.) };
                self.motion.heights[slot] = Some(points(bounds.size.height - padding));
            }
            on_screen.push(item);
            item += 1;
        }
        self.measure_heights(width, window, cx);
        // How each row on screen looks.
        let looks: Vec<(RowKey, Look<H, C, E, I>)> = on_screen
            .into_iter()
            .filter_map(|item| {
                // An item that draws nothing has no look.
                let key = self.row_key(item, cx)?;
                let look = match self.rows.row(item).expect("the list's item is a row") {
                    QueueRow::Header(lane) => RowLook::Heading(self.heading_shows(lane, cx)),
                    QueueRow::Failure => {
                        let failure = self.store.read(cx).upcoming_failure(cx);
                        RowLook::Failure(
                            failure.expect("the failure row shows while the read failed").clone(),
                        )
                    }
                    QueueRow::Item { lane, place } => match self.shown(lane, place, cx) {
                        Shown::Entry(entry) => {
                            let view = self.views.get(&entry.entry_id);
                            RowLook::Entry(view.expect("the list drew the entry's row").clone())
                        }
                        Shown::Placeholder => RowLook::Placeholder,
                        Shown::Nothing => unreachable!("a row that draws nothing has no key"),
                    },
                };
                Some((key, look))
            })
            .collect();
        let table = self.laid_out(view_height, window, cx);
        let drawn = DrawnRows::of(&table);
        if let Some(last) = self.motion.last.as_ref().filter(|_| !self.motion.changed) {
            let by = drawn.offset - last.table.drawn_offset();
            self.motion.springs.borrow_mut().scrolled(by);
        }
        let over = self.draw_over(&drawn, width, window, cx);
        let playing = self.store.read(cx).queue_context(cx).cloned();
        let held = self.held.iter().map(|held| held.dragged.clone()).collect();
        self.motion.last = Some(LaidOut { table, looks, playing, held });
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
            RowLook::Placeholder => self.placeholder_element(cx),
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

    /// Forget how the last layout pass's rows on screen looked, for a test of a
    /// row that leaves the screen with no look kept.
    #[cfg(feature = "test-utils")]
    pub fn forget_looks(&mut self) {
        self.motion.last.as_mut().expect("the table has laid out").looks.clear();
    }
}
