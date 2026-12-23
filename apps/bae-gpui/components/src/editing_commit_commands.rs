use std::{cell::RefCell, rc::Rc};

use gpui::{App, Entity, Task, WeakEntity, Window};

use crate::CommittedTextField;

/// Commits and unfocuses the fields of one form, before its host saves or replaces the values
/// they show. Clones share the fields.
#[derive(Clone, Default)]
pub struct EditingCommitCommands {
    fields: Rc<RefCell<Vec<WeakEntity<CommittedTextField>>>>,
}

impl EditingCommitCommands {
    pub fn include(&self, field: &Entity<CommittedTextField>) {
        let mut fields = self.fields.borrow_mut();
        fields.retain(|field| field.upgrade().is_some());
        fields.push(field.downgrade());
    }

    /// Sends the text of the field with the focus, and answers once the fields' writes have.
    pub fn commit_active_edits(&self, window: &mut Window, cx: &mut App) -> Task<()> {
        let fields: Vec<_> = self.fields.borrow().iter().filter_map(WeakEntity::upgrade).collect();
        let writes: Vec<_> = fields
            .into_iter()
            .map(|field| field.update(cx, |field, cx| field.drain(window, cx)))
            .collect();
        cx.spawn(async move |_| {
            for write in writes {
                write.await;
            }
        })
    }
}
