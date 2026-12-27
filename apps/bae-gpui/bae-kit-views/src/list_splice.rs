//! Keeping a virtualized list's measured items in step with the rows it shows.

use std::ops::Range;

use gpui::{ListOffset, ListState, Pixels};

/// Make the run of `list`'s items at `run` `count` long, adding and dropping at its end, so that
/// the list keeps the item on top. When the item on top is one of those dropped, the list puts the
/// run's new last item on top, not the item after the run.
pub fn resize_run(list: &ListState, run: Range<usize>, count: usize) {
    if count > run.len() {
        list.splice(run.end..run.end, count - run.len());
    } else if count < run.len() {
        let dropped = run.start + count..run.end;
        let top = list.logical_scroll_top();
        list.splice(dropped.clone(), 0);
        if count > 0 && dropped.contains(&top.item_ix) {
            list.scroll_to(ListOffset { item_ix: dropped.start - 1, ..top });
        }
    }
}

/// Splice `list`, whose items from `first` on are `old`, so that they are
/// `new`. Items the two share at their start and end keep their measures, so
/// the list keeps its scroll position. When items only left or only came, the
/// item on top stays on top, also when it is among those spliced. When items
/// only left and the item on top is one of them, the list stays at its offset.
pub fn splice_changed<T: PartialEq>(list: &ListState, first: usize, old: &[T], new: &[T]) {
    let start = old.iter().zip(new).take_while(|(old, new)| old == new).count();
    let end = old[start..]
        .iter()
        .rev()
        .zip(new[start..].iter().rev())
        .take_while(|(old, new)| old == new)
        .count();
    let replaced = first + start..first + old.len() - end;
    let added = new.len() - start - end;
    if !replaced.is_empty() || added > 0 {
        let top = list.logical_scroll_top();
        let was_at = offset(list);
        list.splice(replaced.clone(), added);
        if replaced.contains(&top.item_ix) && (in_order(new, old) || in_order(old, new)) {
            let item = &old[top.item_ix - first];
            match new.iter().position(|new| new == item) {
                Some(at) => list.scroll_to(ListOffset { item_ix: first + at, ..top }),
                // Items only left, since `new` lacks one of `old`'s.
                None => scroll_to_offset(list, was_at),
            }
        }
    }
}

/// How far down its items `list` stands, as far as it has measured those above its top.
fn offset(list: &ListState) -> Pixels {
    -list.scroll_px_offset_for_scrollbar().y
}

/// Scroll `list`, whose top is at or above `to`, down to `to`, and name as its top item the one
/// that `to` is in, as far as the items have been measured.
fn scroll_to_offset(list: &ListState, to: Pixels) {
    let mut top = list.logical_scroll_top();
    top.offset_in_item += to - offset(list);
    while let Some(item) =
        list.bounds_for_item(top.item_ix).filter(|item| item.size.height <= top.offset_in_item)
    {
        top = ListOffset {
            item_ix: top.item_ix + 1,
            offset_in_item: top.offset_in_item - item.size.height,
        };
    }
    list.scroll_to(top);
}

/// Whether `whole` has each of `part`'s items, in `part`'s order.
fn in_order<T: PartialEq>(part: &[T], whole: &[T]) -> bool {
    let mut whole = whole.iter();
    part.iter().all(|item| whole.any(|other| other == item))
}
