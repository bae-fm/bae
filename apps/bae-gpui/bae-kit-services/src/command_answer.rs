use std::future::Future;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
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
        owner.update_unless_released(cx, |owner, cx| receive(owner, answer, cx));
        drop(sent);
    })
}

/// Send `command` and hand its answer to `receive`, which runs whether or not the caller's view is
/// still open.
pub fn send_command<V: 'static>(
    count: &UnansweredCount,
    command: impl Future<Output = Result<V, BridgeError>> + 'static,
    cx: &App,
    receive: impl FnOnce(CommandAnswer<V>, &mut App) + 'static,
) {
    let mut sent = count.command();
    cx.spawn(async move |cx| {
        if let Some(answer) = answer_of(sent.run(command).await) {
            cx.update(|cx| receive(answer, cx));
        }
        drop(sent);
    })
    .detach();
}

/// Send `command` for a caller that draws nothing of its answer, and hand an error it answers with
/// to `report`, which runs whether or not the caller's view is still open.
pub fn report_command<V: 'static>(
    count: &UnansweredCount,
    command: impl Future<Output = Result<V, BridgeError>> + 'static,
    cx: &App,
    report: impl FnOnce(BridgeError, &mut App) + 'static,
) {
    send_command(count, command, cx, |answer, cx| {
        if let CommandAnswer::Failed(error) = answer {
            report(error, cx);
        }
    });
}

/// Send `delete`, which deletes what a page shows. Once it returns, `settle` hears on the page's
/// owner whether it succeeded, while that owner is still there, and then `answered` takes the
/// result. Both run in one turn, so that no frame draws between them.
pub(crate) fn send_page_delete<T: 'static, V: 'static>(
    count: &UnansweredCount,
    delete: impl Future<Output = Result<V, BridgeError>> + 'static,
    cx: &Context<T>,
    settle: impl FnOnce(&mut T, bool, &mut Context<T>) + 'static,
    answered: impl FnOnce(Result<V, BridgeError>, &mut App) + 'static,
) {
    let mut sent = count.command();
    cx.spawn(async move |owner, cx| {
        let result = sent.run(delete).await;
        cx.update(|cx| {
            let settled = owner.update(cx, |owner, cx| settle(owner, result.is_ok(), cx));
            if settled.is_err() {
                tracing::debug!("A page's owner closed before its delete answered");
            }
            answered(result, cx);
        });
        drop(sent);
    })
    .detach();
}

/// Run `find`, counted until it ends, for a caller that takes what it found from the task.
/// `report` takes a failure. The task answers none for a failure, and for a find that the closing
/// library ended.
pub fn counted_find<T: 'static, V: 'static>(
    count: &UnansweredCount,
    find: impl Future<Output = Result<Option<V>, BridgeError>> + 'static,
    cx: &Context<T>,
    report: impl FnOnce(&mut T, BridgeError, &mut Context<T>) + 'static,
) -> Task<Option<V>> {
    let mut sent = count.command();
    cx.spawn(async move |owner, cx| match answer_of(sent.run(find).await)? {
        CommandAnswer::Returned(found) => found,
        CommandAnswer::Failed(error) => {
            owner.update_unless_released(cx, |owner, cx| report(owner, error, cx));
            None
        }
    })
}

/// Answer what `found`, such as a [`counted_find`]'s task, answers, if `still_current` holds of the
/// owner then. The task answers none when `still_current` does not hold, or the owner is gone.
pub fn answer_while_current<T: 'static, V: 'static>(
    found: Task<Option<V>>,
    cx: &Context<T>,
    still_current: impl FnOnce(&T, &App) -> bool + 'static,
) -> Task<Option<V>> {
    cx.spawn(async move |owner, cx| {
        let found = found.await?;
        let current = owner.read_with(cx, still_current);
        matches!(current, Ok(true)).then_some(found)
    })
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
