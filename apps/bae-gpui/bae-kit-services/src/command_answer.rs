use std::future::Future;

use bae_gpui_bae_kit::{bridge_words::DisplayError, BridgeError};
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::{Context, Task};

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
        let answer = match sent.run(command).await {
            Ok(value) => CommandAnswer::Returned(value),
            Err(BridgeError::Cancelled | BridgeError::ShuttingDown) => return,
            Err(error) => CommandAnswer::Failed(error),
        };
        drop(owner.update(cx, |owner, cx| receive(owner, answer, cx)));
        drop(sent);
    })
}

pub enum SectionLoad<V> {
    Loading,
    Loaded(V),
    Failed(DisplayError),
}
