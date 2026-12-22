use std::collections::BTreeSet;

use gpui::Modifiers;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SelectionGesture {
    Replace,
    Toggle,
    Extend,
}

impl From<Modifiers> for SelectionGesture {
    fn from(modifiers: Modifiers) -> Self {
        if modifiers.control {
            Self::Toggle
        } else if modifiers.shift {
            Self::Extend
        } else {
            Self::Replace
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub struct SelectionRun {
    pub from: Vec<u8>,
    pub to: Vec<u8>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum SelectionEdit {
    Only(BTreeSet<Vec<u8>>),
    Adjust { add: BTreeSet<Vec<u8>>, remove: BTreeSet<Vec<u8>>, range: Option<SelectionRun> },
}

#[derive(Debug, PartialEq, Eq)]
pub enum SelectionAnswer {
    Rejected,
    Unchanged,
    Change { edit: SelectionEdit, anchor: Option<Vec<u8>> },
}

/// Converts the list's position-based gesture into an edit of the kept candidate keys.
pub struct ImportListSelectionRequest<'a> {
    pub proposed: &'a BTreeSet<usize>,
    pub current: &'a BTreeSet<usize>,
    pub gesture: SelectionGesture,
    pub target: Option<usize>,
    pub anchor: Option<&'a [u8]>,
}

impl ImportListSelectionRequest<'_> {
    pub fn answer(self, key: impl Fn(usize) -> Option<Vec<u8>>) -> SelectionAnswer {
        let proposed: BTreeSet<_> = self.proposed.iter().copied().filter_map(&key).collect();
        if !self.proposed.is_empty() && proposed.is_empty() {
            return SelectionAnswer::Rejected;
        }
        let anchor = self.anchor.map(<[u8]>::to_vec);
        if self.gesture == SelectionGesture::Replace {
            let anchor = self.target.and_then(&key).or_else(|| {
                if proposed.len() == 1 {
                    proposed.first().cloned()
                } else {
                    anchor
                }
            });
            return SelectionAnswer::Change { edit: SelectionEdit::Only(proposed), anchor };
        }

        let current: BTreeSet<_> = self.current.iter().copied().filter_map(&key).collect();
        let remove = current.difference(&proposed).cloned().collect();
        if self.gesture == SelectionGesture::Toggle {
            let add = proposed.difference(&current).cloned().collect();
            let anchor = self.target.and_then(key).or(anchor);
            return adjust(add, remove, None, anchor);
        }

        let mut added = self.proposed.difference(self.current);
        let Some(&first) = added.next() else {
            return adjust(BTreeSet::new(), remove, None, anchor);
        };
        let last = added.last().copied().unwrap_or(first);
        let end = self.target.unwrap_or_else(|| {
            if self.current.last().is_none_or(|current_end| last > *current_end) {
                last
            } else {
                first
            }
        });
        let Some(to) = key(end).filter(|_| self.proposed.contains(&end)) else {
            return SelectionAnswer::Rejected;
        };
        let start = if end.checked_add(1).is_some_and(|next| self.proposed.contains(&next)) {
            contiguous_edge(end, self.proposed.range(end..).copied())
        } else {
            contiguous_edge(end, self.proposed.range(..=end).rev().copied())
        };
        let from = key(start).or_else(|| anchor.clone()).or_else(|| {
            if start <= end {
                (start..=end).find_map(&key)
            } else {
                (end..=start).rev().find_map(&key)
            }
        });
        let Some(from) = from else { return SelectionAnswer::Rejected };
        let anchor = anchor.or_else(|| Some(from.clone()));
        adjust(proposed, BTreeSet::new(), Some(SelectionRun { from, to }), anchor)
    }
}

fn contiguous_edge(end: usize, run: impl Iterator<Item = usize>) -> usize {
    let mut edge = end;
    for next in run.skip(1) {
        if edge.abs_diff(next) != 1 {
            break;
        }
        edge = next;
    }
    edge
}

fn adjust(
    add: BTreeSet<Vec<u8>>,
    remove: BTreeSet<Vec<u8>>,
    range: Option<SelectionRun>,
    anchor: Option<Vec<u8>>,
) -> SelectionAnswer {
    if add.is_empty() && remove.is_empty() && range.is_none() {
        SelectionAnswer::Unchanged
    } else {
        SelectionAnswer::Change { edit: SelectionEdit::Adjust { add, remove, range }, anchor }
    }
}
