use std::{cell::Cell, rc::Rc, thread};

use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::TestAppContext;

#[gpui::test]
fn change_off_the_main_thread_is_told_on_it_once_made(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let count = UnansweredCount::default();
    let answer = count.begin();
    let (revision, pending) = count.snapshot();
    assert_eq!(pending, 1);
    let result = Rc::new(Cell::new(None));
    let record = result.clone();
    let main = thread::current().id();
    cx.foreground_executor()
        .spawn(async move {
            let (_, value) = count.changed_since(revision).await;
            record.set(Some((thread::current().id(), value)));
        })
        .detach();
    cx.run_until_parked();
    assert_eq!(result.get(), None);
    thread::scope(|scope| {
        scope.spawn(move || drop(answer)).join().unwrap();
    });
    cx.run_until_parked();
    assert_eq!(result.get(), Some((main, 0)));
}
