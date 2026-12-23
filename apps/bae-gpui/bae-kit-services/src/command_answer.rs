use std::future::Future;

use bae_gpui_bae_kit::BridgeError;
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{App, Context, Task};

pub enum CommandAnswer<V> {
    Returned(V),
    Failed(BridgeError),
}

pub fn answer_command<T: 'static, V: 'static>(
    count: &UnansweredCount,
    command: impl Future<Output = Result<V, BridgeError>> + 'static,
    cx: &Context<T>,
    receive: impl FnOnce(&mut T, CommandAnswer<V>, &mut Context<T>) + 'static,
) -> Task<()> {
    let mut sent = count.command();
    cx.spawn(async move |owner, cx| {
        let Some(answer) = answer_of(sent.run(command).await) else { return };
        drop(owner.update(cx, |owner, cx| receive(owner, answer, cx)));
        drop(sent);
    })
}

/// Send `command` for a caller that draws nothing of its answer, and hand an error it answers with
/// to `report`, which runs whether or not the caller's view is still open.
pub fn report_command<V: 'static>(
    count: &UnansweredCount,
    command: impl Future<Output = Result<V, BridgeError>> + 'static,
    cx: &App,
    report: impl FnOnce(BridgeError, &mut App) + 'static,
) {
    let mut sent = count.command();
    cx.spawn(async move |cx| {
        if let Some(CommandAnswer::Failed(error)) = answer_of(sent.run(command).await) {
            cx.update(|cx| report(error, cx));
        }
        drop(sent);
    })
    .detach();
}

/// What a command's result answers; none once the closing library ended the command.
fn answer_of<V>(result: Result<V, BridgeError>) -> Option<CommandAnswer<V>> {
    match result {
        Ok(value) => Some(CommandAnswer::Returned(value)),
        Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => None,
        Err(error) => Some(CommandAnswer::Failed(error)),
    }
}

pub enum SectionLoad<V> {
    Loading,
    Loaded(V),
    Failed(BridgeError),
}
