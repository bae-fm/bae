//! Keeping a virtualized list's measured items in step with the rows it shows.

use std::ops::Range;

use gpui::ListState;

/// Make the run of `list`'s items at `run` `count` long, adding and dropping at its end, so that
/// the list keeps the item on top.
pub fn resize_run(list: &ListState, run: Range<usize>, count: usize) {
    if count > run.len() {
        list.splice(run.end..run.end, count - run.len());
    } else if count < run.len() {
        list.splice(run.start + count..run.end, 0);
    }
}

/// Splice `list`, whose items from `first` on are `old`, so that they are
/// `new`. Items the two share at their start and end keep their measures, so
/// the list keeps its scroll position.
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
        list.splice(replaced, added);
    }
}
