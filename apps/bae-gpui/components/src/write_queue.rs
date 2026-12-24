use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::diagnostics::warn_unsent_write;
use bae_gpui_services::commit_fields::{FieldNotStored, Stored};
use futures_util::future::{FutureExt, Shared};
use gpui::{App, Context, Task, Window};

use crate::EditingCommitCommands;

/// Writes that leave one at a time, in the order they were asked for. Clones share the order.
#[derive(Clone, Default)]
pub struct WriteQueue {
    /// The writes that had not answered when the latest one was asked for, and that one, in
    /// their order.
    writes: Rc<RefCell<Vec<Shared<Task<Stored>>>>>,
}

impl WriteQueue {
    /// Starts `write` once the writes before it have answered, and returns its own answer. The
    /// write goes on when the caller drops the answer.
    pub fn push(
        &self,
        write: impl FnOnce(&mut Window, &mut App) -> Task<Stored> + 'static,
        window: &Window,
        cx: &App,
    ) -> Shared<Task<Stored>> {
        self.writes.borrow_mut().retain(|write| write.peek().is_none());
        let previous = self.writes.borrow().last().cloned();
        let task = window
            .spawn(cx, async move |cx| {
                if let Some(previous) = previous {
                    // Its own caller hears whether it was stored.
                    let (Ok(()) | Err(FieldNotStored)) = previous.await;
                }
                match cx.update(write) {
                    Ok(write) => write.await,
                    Err(error) => {
                        warn_unsent_write(&error);
                        Err(FieldNotStored)
                    }
                }
            })
            .shared();
        cx.spawn({
            let task = task.clone();
            async move |_| task.await
        })
        .detach();
        self.writes.borrow_mut().push(task.clone());
        task
    }

    /// Has each request of `commands` also wait for the writes that have not answered when the
    /// request arrives, for as long as the view that follows lives.
    pub fn follow<T: 'static>(&self, commands: &EditingCommitCommands, cx: &mut Context<T>) {
        let queue = self.clone();
        cx.subscribe(commands.requests(), move |_, _, request, cx| {
            let writes = queue.writes.borrow();
            for write in writes.iter().filter(|write| write.peek().is_none()).cloned() {
                request.add(cx.spawn(async move |_, _| write.await));
            }
        })
        .detach();
    }
}
