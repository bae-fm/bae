use std::{cell::RefCell, rc::Rc};

use bae_gpui_bae_kit::diagnostics::warn_unsent_write;
use bae_gpui_services::commit_fields::{FieldNotStored, Stored};
use futures_util::future::{FutureExt, Shared};
use gpui::{App, Task, Window};

/// Writes that leave one at a time, in the order they were asked for. Clones share the order.
#[derive(Clone, Default)]
pub struct WriteQueue {
    last: Rc<RefCell<Option<Shared<Task<Stored>>>>>,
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
        let previous = self.last.borrow_mut().take();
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
        *self.last.borrow_mut() = Some(task.clone());
        task
    }
}
