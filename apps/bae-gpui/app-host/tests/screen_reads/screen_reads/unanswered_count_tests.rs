use std::thread;

use bae_gpui_app_host::answer::answer_of;
use bae_gpui_bae_kit_store::UnansweredCount;
use gpui::TestAppContext;

#[gpui::test]
fn change_off_the_main_thread_is_told_on_it_once_made(cx: &mut TestAppContext) {
    cx.executor().allow_parking();
    let count = UnansweredCount::default();
    let answer = count.begin();
    let (revision, pending) = count.snapshot();
    assert_eq!(pending, 1);
    let main = thread::current().id();
    let result = answer_of(
        async move {
            let (_, value) = count.changed_since(revision).await;
            (thread::current().id(), value)
        },
        cx,
    );
    cx.run_until_parked();
    assert_eq!(result.get(), None);
    thread::scope(|scope| {
        scope.spawn(move || drop(answer)).join().unwrap();
    });
    cx.run_until_parked();
    assert_eq!(result.get(), Some((main, 0)));
}
