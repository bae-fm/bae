use super::*;
use crate::test_queries::AnswersOnce;
use bae_store::list_windows::{RowsBefore, SortValue};
use bae_store::live_results::{Delivered, LiveResults};

/// The key of the row at `position` of a list whose rows sort by their
/// position.
fn key(position: u64) -> OrderKey {
    OrderKey::new(vec![SortValue::Integer(position as i64)])
}

/// The keys of the rows from `start` up to `end`.
fn keys(start: u64, end: u64) -> Vec<OrderKey> {
    (start..end).map(key).collect()
}

/// A window from the list's top is opened at once; one further down needs
/// the key there, read once by offset.
#[test]
fn a_new_view_opens_its_window_a_screen_above_the_rows_on_screen() {
    assert_eq!(wanted(Visible::new(0, 9), None), Move::To(ListWindow::top(30)));
    assert_eq!(wanted(Visible::new(5, 14), None), Move::To(ListWindow::top(30)));
    assert_eq!(wanted(Visible::new(100, 109), None), Move::Jump { position: 90, limit: 30 });
}

/// The window stays while the rows on screen keep more than half a screen
/// from each edge the list goes on past, and starts again a screen above
/// them once they come nearer: from a row it holds, or else from the row
/// there, found by offset.
#[test]
fn the_window_moves_when_the_rows_on_screen_near_its_edge() {
    let window = ListWindow { from: Some(key(90)), limit: 30 };
    let held = keys(90, 120);
    let placed = || Some(Placed { window: &window, start: 90, keys: &held });
    // The rows on screen sit in the window's middle.
    assert_eq!(wanted(Visible::new(100, 109), placed()), Move::Stay);
    assert_eq!(wanted(Visible::new(95, 104), placed()), Move::Stay);
    // Within half a screen of the window's last row.
    assert_eq!(
        wanted(Visible::new(106, 115), placed()),
        Move::To(ListWindow { from: Some(key(96)), limit: 30 })
    );
    // Within half a screen of the window's first row: the window holds no
    // row a screen above them, so the view finds that row by offset.
    assert_eq!(wanted(Visible::new(93, 102), placed()), Move::Jump { position: 83, limit: 30 });
    // Rows far past the window: no row it holds is a screen above them.
    assert_eq!(wanted(Visible::new(500, 509), placed()), Move::Jump { position: 490, limit: 30 });
    // Near the top, the window starts at the list's top.
    assert_eq!(wanted(Visible::new(3, 12), placed()), Move::To(ListWindow::top(30)));
}

/// A window that holds fewer rows than its limit reaches the list's end, so
/// rows on screen near its end move nothing; one at the list's top moves
/// for no row near its top.
#[test]
fn the_window_stays_at_the_list_s_ends() {
    let window = ListWindow { from: Some(key(90)), limit: 30 };
    let held = keys(90, 112);
    let placed = Some(Placed { window: &window, start: 90, keys: &held });
    assert_eq!(wanted(Visible::new(102, 111), placed), Move::Stay);

    let top = ListWindow::top(30);
    let held = keys(0, 30);
    let placed = Some(Placed { window: &top, start: 0, keys: &held });
    assert_eq!(wanted(Visible::new(0, 9), placed), Move::Stay);
}

/// A screen that shows more rows than the window was sized for moves the
/// window to a larger one.
#[test]
fn a_larger_screen_grows_the_window() {
    let window = ListWindow::top(30);
    let held = keys(0, 30);
    let placed = Some(Placed { window: &window, start: 0, keys: &held });
    assert_eq!(wanted(Visible::new(0, 19), placed), Move::To(ListWindow::top(60)));
}

/// A value that gives way to a later one the screen has not taken leaves the
/// saves that waited for it waiting for the later one.
#[tokio::test]
async fn a_value_that_gives_way_keeps_its_saves_waiting_for_the_newer_one() {
    async fn delivered(save: &mut Delivered) -> bool {
        tokio::select! {
            biased;
            () = save.wait() => true,
            () = std::future::ready(()) => false,
        }
    }
    let changes = UndeliveredChanges::new(coven::task::HeardBugs::shared());
    let screen = changes.read(None);
    screen.hand_to_app_as("TestListSubscription");
    // Two answers of the view's reads, each on its way to the screen.
    let read = async |answer| {
        let mut results = LiveResults::new(
            AnswersOnce(Some(answer)),
            coven::task::HeardBugs::shared(),
            changes.clone(),
        );
        results.delivery().hand_to_app_as("TestRowsSubscription");
        let (_, part) = results.next_counted().await.expect("the query answers once").into_parts();
        (results, part)
    };
    let value = |row| {
        let before = RowsBefore { row, group: 0 };
        Ok(ListViewValue { before, rows: (), top_row_moved_to: None, moved: 0 })
    };
    let mut unsent = None;

    let (_older_read, older) = read(1).await;
    let mut save = changes.delivered("save");
    give_way(&mut unsent, value(1), older, &screen);
    let (_newer_read, newer) = read(2).await;
    give_way(&mut unsent, value(2), newer, &screen);
    assert!(!delivered(&mut save).await, "the screen has not taken the newer value");

    let (taken, part) = unsent.take().expect("the newer value waits to be sent").into_parts();
    assert_eq!(taken.map(|value| value.before.row).ok(), Some(2));
    drop(part);
    assert!(delivered(&mut save).await);
}
