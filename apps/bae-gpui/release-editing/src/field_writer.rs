use std::rc::Rc;

use bae_gpui_bae_kit_services::ReleaseFormChange;
use bae_gpui_components::WriteQueue;
use futures_util::future::Shared;
use gpui::{App, Task, Window};

type Apply = dyn Fn(ReleaseFormChange, &mut Window, &mut App) -> Task<()>;

/// The changes the parts of a release editor send, which the host applies to its form. Each
/// leaves once the form has answered the one before it, and is made then, so it builds on the
/// form that the one before it returned. Clones share the order.
#[derive(Clone)]
pub struct ReleaseFieldWriter {
    apply: Rc<Apply>,
    writes: WriteQueue,
}

impl ReleaseFieldWriter {
    /// `apply` makes one change to the host's form, and answers once the parts show it.
    pub fn new(
        apply: impl Fn(ReleaseFormChange, &mut Window, &mut App) -> Task<()> + 'static,
    ) -> Self {
        Self { apply: Rc::new(apply), writes: WriteQueue::default() }
    }

    pub fn send(
        &self,
        change: impl FnOnce(&mut App) -> ReleaseFormChange + 'static,
        window: &Window,
        cx: &App,
    ) -> Shared<Task<()>> {
        let apply = self.apply.clone();
        self.writes.push(
            move |window, cx| {
                let change = change(cx);
                apply(change, window, cx)
            },
            window,
            cx,
        )
    }
}
