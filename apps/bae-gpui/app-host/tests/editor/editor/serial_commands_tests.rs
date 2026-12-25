//! The waits for a queue of commands that write one thing.

use bae_gpui_app_host::stored_answer::answer_of;
use bae_gpui_components::EditingCommitCommands;
use bae_gpui_services::serial_commands::{CommitRequest, SerialCommands};
use gpui::{Empty, TestAppContext};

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
    assert!(matches!((first.get(), second.get()), (None, None)));

    release.try_send(()).unwrap();
    cx.run_until_parked();
    assert!(matches!((first.get(), second.get()), (Some(Ok(())), Some(Ok(())))));
    let after = CommitRequest::default();
    writes.join(&after);
    assert!(after.take().is_empty(), "a write is still unanswered");
}
