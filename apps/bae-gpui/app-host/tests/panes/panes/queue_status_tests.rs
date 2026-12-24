//! What the queue says under the track's card while it does not know what is
//! queued.

use bae_gpui_work_budgets::answered_input;
use gpui::{Modifiers, TestAppContext};

use super::queue_window::{entries, QueueWindow};

const EMPTY: &str = "No tracks in the queue";
const FAILED: &str = "Could not read your library";

#[gpui::test]
async fn a_queue_core_has_not_described_is_not_called_empty(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::unread(None, |_| {}).await;
    queue.plays("Current song");
    let words = queue.words();
    assert!(!words.contains(&EMPTY.into()), "{words:?}");
    queue.status(Vec::new(), false);
    let words = queue.words();
    assert!(words.contains(&EMPTY.into()), "{words:?}");
    queue.finish();
}

#[gpui::test]
async fn a_queue_core_cannot_read_says_so_until_it_reads(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::unread(None, |_| {}).await;
    queue.fail_status_read();
    let words = queue.words();
    assert!(words.contains(&FAILED.into()), "{words:?}");
    assert!(!words.contains(&EMPTY.into()), "{words:?}");
    queue.status(entries(&["a"]), false);
    assert_eq!(queue.titles(), ["Track a"]);
    let words = queue.words();
    assert!(!words.contains(&FAILED.into()), "{words:?}");
    queue.finish();
}

#[gpui::test]
async fn details_opens_why_the_queue_could_not_be_read(_cx: &mut TestAppContext) {
    let mut queue = QueueWindow::unread(None, |_| {}).await;
    queue.fail_status_read();
    let at = queue.button("Details").expect("the failure offers Details");
    queue.counted(
        answered_input("queue_status_failure_details", 0),
        |window| window.visual.simulate_click(at, Modifiers::none()),
        |_, _| {},
    );
    let words = queue.words();
    let shown =
        words.iter().any(|words| words.replace('\u{a0}', " ").contains("Test read failure"));
    assert!(shown, "{words:?}");
    queue.press("OK");
    queue.finish();
}
