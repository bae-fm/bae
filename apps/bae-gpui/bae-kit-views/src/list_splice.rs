//! Keeping a virtualized list's measured items in step with the rows it shows.

use std::ops::Range;

use gpui::{ListOffset, ListState};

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
/// item on top stays on top, also when it is among those spliced.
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
        list.splice(replaced.clone(), added);
        if replaced.contains(&top.item_ix) && (in_order(new, old) || in_order(old, new)) {
            let item = &old[top.item_ix - first];
            if let Some(at) = new.iter().position(|new| new == item) {
                list.scroll_to(ListOffset { item_ix: first + at, ..top });
            }
        }
    }
}

/// Whether `whole` has each of `part`'s items, in `part`'s order.
pub(crate) fn in_order<T: PartialEq>(part: &[T], whole: &[T]) -> bool {
    let mut whole = whole.iter();
    part.iter().all(|item| whole.any(|other| other == item))
}
