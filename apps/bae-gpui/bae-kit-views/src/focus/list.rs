use std::{collections::HashMap, hash::Hash};

use gpui::{App, FocusHandle, Window};

/// The focus handles for a list's visible and recyclable rows, in visual order.
pub struct ListFocus<Id> {
    rows: Vec<(Id, FocusHandle)>,
    container: FocusHandle,
}

impl<Id: Eq + Hash + Clone> ListFocus<Id> {
    pub fn new(cx: &App) -> Self {
        Self { rows: Vec::new(), container: cx.focus_handle() }
    }

    pub fn container(&self) -> &FocusHandle {
        &self.container
    }

    /// Use the same index as the row that supplied this identity to `update`.
    pub fn row(&self, index: usize) -> &FocusHandle {
        &self.rows[index].1
    }

    /// Set the unique row identities in visual order before rendering. Ask the
    /// list to reveal the focused row at its new index or reveal the surviving
    /// neighbour.
    pub fn update(
        &mut self,
        ids: impl IntoIterator<Item = Id>,
        reveal: impl FnOnce(usize),
        window: &mut Window,
        cx: &mut App,
    ) {
        let previous = std::mem::take(&mut self.rows);
        let mut old_handles: HashMap<_, _> =
            previous.iter().map(|(id, handle)| (id.clone(), handle.clone())).collect();
        self.rows = ids
            .into_iter()
            .map(|id| {
                let handle =
                    old_handles.remove(&id).unwrap_or_else(|| cx.focus_handle().tab_stop(true));
                (id, handle)
            })
            .collect();

        let Some(focused) =
            previous.iter().position(|(_, handle)| handle.contains_focused(window, cx))
        else {
            return;
        };
        let positions: HashMap<_, _> =
            self.rows.iter().enumerate().map(|(index, (id, _))| (id, index)).collect();
        let target = previous[focused..]
            .iter()
            .chain(previous[..focused].iter().rev())
            .find_map(|(id, _)| positions.get(id).copied());

        if let Some(index) = target {
            reveal(index);
            if self.rows[index].0 != previous[focused].0 {
                window.focus(self.row(index), cx);
            }
        } else {
            window.focus(&self.container, cx);
        }
    }
}
