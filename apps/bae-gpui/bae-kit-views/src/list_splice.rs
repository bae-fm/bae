//! Keeping a virtualized list's measured items in step with the rows it shows.

use gpui::ListState;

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
