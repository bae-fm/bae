use std::rc::Rc;

use bae_gpui_bae_kit_services::ReleaseFormChange;
use bae_gpui_components::EditingCommitCommands;
use bae_gpui_services::{commit_fields::Stored, serial_commands::SerialCommands};
use futures_util::future::Shared;
use gpui::{App, Context, Task, Window};

type Apply = dyn Fn(ReleaseFormChange, &mut Window, &mut App) -> Task<Stored>;

/// The changes the parts of a release editor send, which the host applies to its form. Each
/// leaves once the form has answered the one before it, and is made then, so it builds on the
/// form that the one before it returned. Clones share the order.
#[derive(Clone)]
pub struct ReleaseFieldWriter {
    apply: Rc<Apply>,
    writes: SerialCommands,
}

impl ReleaseFieldWriter {
    /// `apply` makes one change to the host's form, and answers once the parts show it or the
    /// form has refused it.
    pub fn new(
        apply: impl Fn(ReleaseFormChange, &mut Window, &mut App) -> Task<Stored> + 'static,
    ) -> Self {
        Self::over(SerialCommands::default(), apply)
    }

    /// A writer whose changes go through `writes`, each in turn with what else is sent there.
    pub(crate) fn over(
        writes: SerialCommands,
        apply: impl Fn(ReleaseFormChange, &mut Window, &mut App) -> Task<Stored> + 'static,
    ) -> Self {
        Self { apply: Rc::new(apply), writes }
    }

    /// Has each commit request of `commands` also wait until the form has answered each change,
    /// the ones sent while the request waits included, for the requests that arrive while the
    /// view that follows lives.
    pub(crate) fn follow<T: 'static>(&self, commands: &EditingCommitCommands, cx: &mut Context<T>) {
        commands.follow(&self.writes, cx);
    }

    pub fn send(
        &self,
        change: impl FnOnce(&mut App) -> ReleaseFormChange + 'static,
        window: &Window,
        cx: &App,
    ) -> Shared<Task<Stored>> {
        let apply = self.apply.clone();
        self.writes.push(move |window, cx| apply(change(cx), window, cx), window, cx)
    }

    /// Runs a command on the form once the changes sent before it have answered, and sends the
    /// ones after it once it has.
    pub(crate) fn run(
        &self,
        step: impl FnOnce(&mut Window, &mut App) -> Task<Stored> + 'static,
        window: &Window,
        cx: &App,
    ) -> Shared<Task<Stored>> {
        self.writes.push(step, window, cx)
    }

    /// Sends `change` as `send` does, unless the form refuses one of the changes sent before it
    /// that it has not answered yet: then `change` is not made.
    pub(crate) fn send_if_stored(&self, change: ReleaseFormChange, window: &Window, cx: &App) {
        let apply = self.apply.clone();
        let step = move |window: &mut Window, cx: &mut App| apply(change, window, cx);
        drop(self.writes.push_if_stored(step, window, cx));
    }
}
