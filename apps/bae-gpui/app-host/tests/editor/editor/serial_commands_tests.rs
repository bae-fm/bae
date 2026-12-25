//! The waits for a queue of commands that write one thing.

use std::{cell::Cell, rc::Rc};

use bae_gpui_components::EditingCommitCommands;
use bae_gpui_services::{
    commit_fields::Stored,
    serial_commands::{CommitRequest, SerialCommands},
};
use gpui::{Empty, Task, TestAppContext};

/// Whether `wait` found each write stored, once it has ended.
fn answer_of(wait: Task<Stored>, cx: &mut TestAppContext) -> Rc<Cell<Option<bool>>> {
    let answer = Rc::new(Cell::new(None));
    let ended = answer.clone();
    cx.foreground_executor().spawn(async move { ended.set(Some(wait.await.is_ok())) }).detach();
    answer
}

#[gpui::test]
fn two_waits_for_an_empty_queue_end(cx: &mut TestAppContext) {
    let window = cx.add_window(|_, _| Empty);
    let commit = cx.update(EditingCommitCommands::new);
    let writes = SerialCommands::default();
    let (release, released) = async_channel::bounded::<()>(1);
    window
        .update(cx, |_, window, cx| {
            commit.follow(&writes, cx);
            let write = writes.push(
                move |_, cx| {
                    cx.spawn(async move |_| {
                        released.recv().await.expect("the test releases the write");
                        Ok(())
                    })
                },
                window,
                cx,
            );
            drop(write);
        })
        .unwrap();
    let first = cx.update(|cx| commit.commit_active_edits(cx));
    let second = cx.update(|cx| commit.commit_active_edits(cx));
    let (first, second) = (answer_of(first, cx), answer_of(second, cx));
    cx.run_until_parked();
    assert_eq!((first.get(), second.get()), (None, None));

    release.try_send(()).unwrap();
    cx.run_until_parked();
    assert_eq!((first.get(), second.get()), (Some(true), Some(true)));
    let after = CommitRequest::default();
    writes.join(&after);
    assert!(after.take().is_empty(), "a write is still unanswered");
}
