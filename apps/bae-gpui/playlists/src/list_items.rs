//! Keeping a virtualized list's measured items in step with the rows read.

use gpui::ListState;

/// Splice `list`, whose items from `first` on are `old`, so that they are
/// `new`. Items the two share at their start and end keep their measures, so
/// the list keeps its scroll position.
pub(crate) fn splice_items(list: &ListState, first: usize, old: &[String], new: &[String]) {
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
