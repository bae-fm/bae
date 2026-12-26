//! The artist list read through its view, over a library of artists named in
//! order: the window around the rows on screen, with the position of its
//! first row, one live read.

use std::future::Future;

use crate::lists::{
    ListReads, ListRows, ListViewHandle, ListWindowValue, LiveListWindow, ViewRows,
};
use crate::reads::artist_list::{artist_key_at, subscribe_artist_window};
use bae_app_base::CancellationToken;
use bae_bridge_shared::lists::values::ViewedWindow;
use bae_bridge_shared::lists::view::{BridgeRowsOnScreen, ListView, ListViewValue};
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::{delete_release, test_records};
use bae_store::live_query::CancellableLiveQuery;
use bae_store::live_query::LiveQueryError;
use bae_store::test_fixtures::temp_db;
use bae_store::Store;
use bae_util::test_channels::HANG_GUARD;

fn artist(at: usize) -> String {
    format!("6b2d4f60-8a1c-4e3b-9d5f-7a9c1e3b5d{at:02}")
}

/// The release of the artist at `at`, the only one they have.
fn release_of(at: usize) -> String {
    format!("6b2d4f60-8a1c-4e3b-9d5f-7a9c1e3b7d{at:02}")
}

/// The rows from position `first` to position `last` of a screen that keeps no
/// top row.
fn on_screen(first: u64, last: u64) -> BridgeRowsOnScreen {
    BridgeRowsOnScreen { first, last, keeps_top_row: false }
}

/// [`on_screen`] for a screen that keeps its top row.
fn kept(first: u64, last: u64) -> BridgeRowsOnScreen {
    BridgeRowsOnScreen { first, last, keeps_top_row: true }
}

/// One hundred artists, "Artist Name 000" to "Artist Name 099", each
/// with an album and its release.
async fn hundred_people() -> (Store, bae_util::test_files::TestFolder) {
    people(100).await
}

/// `count` artists, named and filled as [`hundred_people`]'s are.
async fn people(count: usize) -> (Store, bae_util::test_files::TestFolder) {
    let (db, dir) = temp_db(bae_app_base::SCHEMA).await;
    let mut library = RecordsFixture::new();
    for at in 0..count {
        let album = format!("6b2d4f60-8a1c-4e3b-9d5f-7a9c1e3b6d{at:02}");
        let release = release_of(at);
        library = library
            .artist(&artist(at), &format!("Artist Name {at:03}"))
            .album(&album, &format!("Album {at:03}"), None, &[&artist(at)])
            .release(&album, &release);
    }
    library.write(&test_records(&db)).await;
    (db, dir)
}

fn live<Request, Projection>(
    query: coven::ReconfigurableLiveQuery<Request, Projection, bae_store::DbError>,
    closing: &CancellationToken,
    db: &Store,
) -> CancellableLiveQuery<Request, Projection, bae_store::DbError>
where
    Request: Clone + PartialEq + Send + Sync + 'static,
    Projection: Clone + PartialEq + Send + 'static,
{
    CancellableLiveQuery::new(
        query,
        closing.child_token(),
        coven::task::HeardBugs::shared(),
        db.undelivered_changes(),
    )
}

/// The artist list's reads under its default sort, which cancelling
/// `closing` cancels, as closing the library cancels its reads.
fn reads(db: &Store, closing: &CancellationToken) -> ListReads {
    grouped_reads(db, closing, |_| 0)
}

/// [`reads`] with a window read that says the group of the window's key starts
/// at `group_of(row)`, where `row` is the position of the window's first row.
fn grouped_reads(db: &Store, closing: &CancellationToken, group_of: fn(u64) -> u64) -> ListReads {
    let (for_window, for_key) = (db.clone(), db.clone());
    let window_closing = closing.clone();
    ListReads {
        window: Box::new(move |window, _marks| {
            ViewedWindow::Unmarked(LiveListWindow::new(
                live(
                    subscribe_artist_window(&for_window, &[], window),
                    &window_closing,
                    &for_window,
                ),
                move |_, read| {
                    let mut value = ListWindowValue::of(read, |rows| {
                        ViewRows::unmarked(ListRows::Artists { rows })
                    });
                    value.before.group = group_of(value.before.row);
                    Some(value)
                },
            ))
        }),
        key_at: Box::new(move |position| {
            let db = for_key.clone();
            Box::pin(async move {
                artist_key_at(&db, &[], position).await.map_err(LiveQueryError::Query)
            })
        }),
    }
}

/// The names of a value's rows.
fn names(value: &ListViewValue<ViewRows>) -> Vec<String> {
    let ListRows::Artists { rows } = &value.rows.rows else {
        panic!("the artist list's window holds artists");
    };
    rows.iter().map(|row| row.name.clone()).collect()
}

fn named(range: std::ops::Range<usize>) -> Vec<String> {
    range.map(|at| format!("Artist Name {at:03}")).collect()
}

/// The view's next value whose first row is at `start`.
async fn value_at(view: &ListViewHandle, start: u64) -> ListViewValue<ViewRows> {
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let value = view.next().await.expect("the list's reads stay open");
            if value.before.row == start {
                return value;
            }
        }
    })
    .await
    .expect("the view delivers the window at its start")
}

/// `library` with an artist named `name`, with an album and its release,
/// each id ending in `tail`.
fn with_person(library: RecordsFixture, tail: &str, name: &str) -> RecordsFixture {
    let artist = format!("6b2d4f60-8a1c-4e3b-9d5f-7a9c1e3b5e{tail}");
    let album = format!("6b2d4f60-8a1c-4e3b-9d5f-7a9c1e3b6e{tail}");
    let release = format!("6b2d4f60-8a1c-4e3b-9d5f-7a9c1e3b7e{tail}");
    library
        .artist(&artist, name)
        .album(&album, "Album Title", None, &[&artist])
        .release(&album, &release)
}

/// Write one artist as [`with_person`] adds it.
async fn write_person(db: &Store, tail: &str, name: &str) {
    with_person(RecordsFixture::new(), tail, name).write(&test_records(db)).await;
}

/// One write that adds an artist above the window and one inside it moves
/// the window's rows and their start together: the view's next value has
/// both.
#[tokio::test]
async fn rows_written_above_and_inside_the_window_arrive_with_their_start() {
    let (db, _dir) = hundred_people().await;
    let (view, run) = ListView::open(
        reads(&db, &CancellationToken::new()),
        on_screen(50, 59),
        CancellationToken::new(),
        db.undelivered_changes(),
    );
    #[expect(
        clippy::disallowed_methods,
        reason = "the test joins the view's task, so a panic in it fails the test"
    )]
    let task = tokio::spawn(run);
    let first = tokio::time::timeout(HANG_GUARD, view.next()).await.unwrap().unwrap();
    assert_eq!((first.before.row, names(&first)), (40, named(40..70)));

    let library = with_person(RecordsFixture::new(), "fd", "Artist Name 000a");
    with_person(library, "fc", "Artist Name 045a").write(&test_records(&db)).await;

    let next = tokio::time::timeout(HANG_GUARD, view.next()).await.unwrap().unwrap();
    let mut expected = named(40..46);
    expected.push("Artist Name 045a".to_string());
    expected.extend(named(46..69));
    assert_eq!((next.before.row, names(&next)), (41, expected));

    view.cancel();
    drop(view);
    tokio::time::timeout(HANG_GUARD, task)
        .await
        .expect("the view's task ends with its handle")
        .expect("the view's task does not panic");
}

/// The view opens its window a screen above the rows on screen, found by
/// offset; an artist written above the window moves its rows down one
/// place and leaves them as they were; rows on screen near the window's
/// end move it once, to a screen above them; and rows on screen one
/// further leave it where it is.
#[tokio::test]
async fn the_view_keeps_its_window_around_the_rows_on_screen() {
    let (db, _dir) = hundred_people().await;
    let (view, run) = ListView::open(
        reads(&db, &CancellationToken::new()),
        on_screen(50, 59),
        CancellationToken::new(),
        db.undelivered_changes(),
    );
    #[expect(
        clippy::disallowed_methods,
        reason = "the test joins the view's task, so a panic in it fails the test"
    )]
    let task = tokio::spawn(run);

    let first = tokio::time::timeout(HANG_GUARD, view.next()).await.unwrap().unwrap();
    assert_eq!(first.before.row, 40);
    assert_eq!(names(&first), named(40..70));

    // "Artist Name 000a" sorts between the first two artists.
    write_person(&db, "ff", "Artist Name 000a").await;
    let shifted = value_at(&view, 41).await;
    assert_eq!(names(&shifted), named(40..70));

    // The window holds positions 41 to 70; rows 80 to 89 come within half
    // a screen of its end, so it starts again a screen above them, at
    // the row it holds at 70, artist 69.
    view.set_visible(on_screen(80, 89));
    let moved = value_at(&view, 70).await;
    assert_eq!(names(&moved), named(69..99));
    // One row further keeps the window where it is: the view takes the
    // rows on screen before the next answer of its window, and the
    // window's next value, after an artist written inside it, still
    // starts at 70.
    view.set_visible(on_screen(81, 90));
    write_person(&db, "fe", "Artist Name 075a").await;
    let written = "Artist Name 075a".to_string();
    let stayed = tokio::time::timeout(HANG_GUARD, async {
        loop {
            let value = view.next().await.expect("the list's reads stay open");
            assert_eq!(value.before.row, 70, "the window stays where it is");
            if names(&value).contains(&written) {
                return value;
            }
        }
    })
    .await
    .expect("the window delivers the artist written inside it");
    let mut expected = named(69..76);
    expected.push("Artist Name 075a".to_string());
    expected.extend(named(76..98));
    assert_eq!(names(&stayed), expected);

    view.cancel();
    assert!(matches!(view.next().await, Err(LiveQueryError::Cancelled)));
    drop(view);
    tokio::time::timeout(HANG_GUARD, task)
        .await
        .expect("the view's task ends with its handle")
        .expect("the view's task does not panic");
}

/// Each value says where the group of the window's key starts, as the
/// window's read answered it with the position of the first row.
#[tokio::test]
async fn a_value_has_its_windows_group_start() {
    let (db, _dir) = people(12).await;
    let (view, run) = ListView::open(
        grouped_reads(&db, &CancellationToken::new(), |row| row - row % 3),
        on_screen(6, 7),
        CancellationToken::new(),
        db.undelivered_changes(),
    );
    #[expect(
        clippy::disallowed_methods,
        reason = "the test joins the view's task, so a panic in it fails the test"
    )]
    let task = tokio::spawn(run);

    let first = value_at(&view, 4).await;
    assert_eq!(first.before.group, 3);
    // An artist written above the window moves its first row down one place.
    write_person(&db, "ff", "Artist Name 000a").await;
    let shifted = value_at(&view, 5).await;
    assert_eq!(shifted.before.group, 3);

    view.set_visible(on_screen(0, 1));
    let top = value_at(&view, 0).await;
    assert_eq!(top.before.group, 0);

    view.cancel();
    drop(view);
    tokio::time::timeout(HANG_GUARD, task)
        .await
        .expect("the view's task ends with its handle")
        .expect("the view's task does not panic");
}

/// A screen that comes to show one row more, one row further down, wants
/// a larger window that starts at the same row: the view delivers the larger
/// window at that row's position, and goes on moving it as the screen
/// scrolls.
#[tokio::test]
async fn a_larger_window_from_the_same_row_keeps_its_position() {
    let (db, _dir) = hundred_people().await;
    let (view, run) = ListView::open(
        reads(&db, &CancellationToken::new()),
        on_screen(50, 59),
        CancellationToken::new(),
        db.undelivered_changes(),
    );
    #[expect(
        clippy::disallowed_methods,
        reason = "the test joins the view's task, so a panic in it fails the test"
    )]
    let task = tokio::spawn(run);
    let first = value_at(&view, 40).await;
    assert_eq!(names(&first), named(40..70));

    // A screen of eleven rows from row 51 wants 33 rows from row 40.
    view.set_visible(on_screen(51, 61));
    let grown = value_at(&view, 40).await;
    assert_eq!(names(&grown), named(40..73));

    view.set_visible(on_screen(90, 99));
    let end = value_at(&view, 80).await;
    assert_eq!(names(&end), named(80..100));

    view.cancel();
    drop(view);
    tokio::time::timeout(HANG_GUARD, task)
        .await
        .expect("the view's task ends with its handle")
        .expect("the view's task does not panic");
}

/// Cancelling the view's reads, as closing the library does, ends the
/// view while the screen still holds its handle and takes no value: a
/// cancelled read answers at once, so a view that went on asking it would
/// keep its runtime thread busy and never end. The runtime has a second
/// thread, so the test's timeout fires even while the view's thread is
/// busy.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cancelling_the_reads_ends_the_view() {
    let (db, _dir) = hundred_people().await;
    let closing = CancellationToken::new();
    let (view, run) = ListView::open(
        reads(&db, &closing),
        on_screen(0, 9),
        CancellationToken::new(),
        db.undelivered_changes(),
    );
    #[expect(
        clippy::disallowed_methods,
        reason = "the test joins the view's task, so a panic in it fails the test"
    )]
    let task = tokio::spawn(run);
    let first = tokio::time::timeout(HANG_GUARD, view.next()).await.unwrap().unwrap();
    assert_eq!(names(&first), named(0..30));

    closing.cancel();
    tokio::time::timeout(HANG_GUARD, task)
        .await
        .expect("the view's task ends once its reads are cancelled")
        .expect("the view's task does not panic");
    assert!(matches!(view.next().await, Err(LiveQueryError::Cancelled)));
}

/// Run the view's task here until a value waits for its handle. The
/// task yields only once it waits on its reads again, so it has asked
/// them again since it sent the value.
async fn run_until_a_value_waits(
    mut run: std::pin::Pin<&mut impl Future<Output = ()>>,
    view: &ListViewHandle,
) {
    let waits = std::future::poll_fn(|context| {
        assert!(run.as_mut().poll(context).is_pending(), "the view goes on");
        if !view.value_waits() {
            std::task::Poll::Pending
        } else {
            std::task::Poll::Ready(())
        }
    });
    tokio::time::timeout(HANG_GUARD, waits).await.expect("the view sends a value");
}

/// A value counts in its store's count until the screen has it and asks
/// for the next one: while it waits for the handle's `next`, after the
/// view has gone back to its reads, and after `next` has returned it.
#[tokio::test]
async fn a_value_counts_until_the_screen_asks_for_the_next_one() {
    let (db, _dir) = people(2).await;
    let undelivered = db.undelivered_changes();
    let (view, run) = ListView::open(
        reads(&db, &CancellationToken::new()),
        on_screen(0, 9),
        CancellationToken::new(),
        db.undelivered_changes(),
    );
    let mut run = std::pin::pin!(run);
    run_until_a_value_waits(run.as_mut(), &view).await;
    assert_eq!(undelivered.count(), 1, "the value waits for the screen");

    let first = tokio::time::timeout(HANG_GUARD, view.next()).await.unwrap().unwrap();
    assert_eq!(names(&first), named(0..2));
    assert_eq!(undelivered.count(), 1, "the screen has not asked again");

    tokio::select! {
        biased;
        _ = view.next() => panic!("nothing wrote, so no value comes"),
        () = std::future::ready(()) => {}
    }
    assert_eq!(undelivered.count(), 0, "the screen asked for the next value");

    write_person(&db, "ff", "Artist Name 000a").await;
    run_until_a_value_waits(run.as_mut(), &view).await;
    view.cancel();
    assert_eq!(undelivered.count(), 0, "a cancelled view's screen takes nothing more");
    drop(view);
    tokio::time::timeout(HANG_GUARD, run).await.expect("the view's task ends with its handle");
}

/// The rows on screen count as core's work from the screen's report until the
/// view has placed its window for them, so that core does not read quiet while
/// a new window is still to be asked for.
#[tokio::test]
async fn a_report_of_the_rows_on_screen_counts_until_the_view_places_its_window() {
    let (db, _dir) = people(2).await;
    let undelivered = db.undelivered_changes();
    let (view, run) = ListView::open(
        reads(&db, &CancellationToken::new()),
        on_screen(0, 9),
        CancellationToken::new(),
        db.undelivered_changes(),
    );
    let mut run = std::pin::pin!(run);
    run_until_a_value_waits(run.as_mut(), &view).await;
    assert_eq!(undelivered.core_works(), 0, "the value waits for the screen");

    view.set_visible(on_screen(0, 1));
    assert_eq!(undelivered.core_works(), 1, "the view has yet to read the rows");
    // One turn of the view's task takes the report and places the window,
    // which the rows leave where it is.
    let turned = std::future::poll_fn(|context| {
        assert!(run.as_mut().poll(context).is_pending(), "the view goes on");
        if undelivered.core_works() == 0 {
            std::task::Poll::Ready(())
        } else {
            std::task::Poll::Pending
        }
    });
    tokio::time::timeout(HANG_GUARD, turned).await.expect("the view takes the report");
    view.cancel();
    drop(view);
    tokio::time::timeout(HANG_GUARD, run).await.expect("the view's task ends with its handle");
}

/// A view of the hundred artists with its task running, once the screen that
/// shows `rows` has taken its first value.
async fn opened(
    db: &Store,
    rows: BridgeRowsOnScreen,
) -> (ListViewHandle, tokio::task::JoinHandle<()>) {
    let (view, run) = ListView::open(
        reads(db, &CancellationToken::new()),
        rows,
        CancellationToken::new(),
        db.undelivered_changes(),
    );
    #[expect(
        clippy::disallowed_methods,
        reason = "the test joins the view's task, so a panic in it fails the test"
    )]
    let task = tokio::spawn(run);
    next_value(&view).await;
    (view, task)
}

async fn next_value(view: &ListViewHandle) -> ListViewValue<ViewRows> {
    tokio::time::timeout(HANG_GUARD, view.next())
        .await
        .expect("the view sends a value")
        .expect("the list's reads stay open")
}

async fn closed(view: ListViewHandle, task: tokio::task::JoinHandle<()>) {
    view.cancel();
    drop(view);
    tokio::time::timeout(HANG_GUARD, task)
        .await
        .expect("the view's task ends with its handle")
        .expect("the view's task does not panic");
}

/// The names "`prefix`00" and up, `count` of them.
fn added(prefix: &str, count: usize) -> Vec<String> {
    (0..count).map(|at| format!("{prefix}{at:02}")).collect()
}

/// A library with an artist for each of `names`.
fn with_people(names: &[String]) -> RecordsFixture {
    names.iter().enumerate().fold(RecordsFixture::new(), |library, (at, name)| {
        with_person(library, &format!("{at:02x}"), name)
    })
}

/// Write an artist for each of `names` in one write.
async fn write_people(db: &Store, names: &[String]) {
    with_people(names).write(&test_records(db)).await;
}

#[tokio::test]
async fn rows_added_far_above_keep_the_top_row_in_the_window() {
    let (db, _dir) = hundred_people().await;
    let (view, task) = opened(&db, kept(50, 59)).await;

    write_people(&db, &added("Artist Name 000a", 25)).await;

    let next = next_value(&view).await;
    assert_eq!((next.before.row, names(&next)), (65, named(40..70)));
    assert_eq!(next.top_row_moved_by, 25);
    // A later value leaves the row where it is.
    write_person(&db, "fe", "Artist Name 060a").await;
    assert_eq!(next_value(&view).await.top_row_moved_by, 0);
    closed(view, task).await;
}

#[tokio::test]
async fn rows_removed_far_above_keep_the_top_row_in_the_window() {
    let (db, _dir) = hundred_people().await;
    let (view, task) = opened(&db, kept(50, 59)).await;

    for at in 0..25 {
        delete_release(&test_records(&db), &release_of(at)).await;
    }

    let next = value_at(&view, 15).await;
    assert_eq!(names(&next), named(40..70));
    closed(view, task).await;
}

#[tokio::test]
async fn rows_added_just_above_the_top_row_keep_it_in_the_window() {
    let (db, _dir) = hundred_people().await;
    let (view, task) = opened(&db, kept(50, 59)).await;

    let new = added("Artist Name 045a", 30);
    write_people(&db, &new).await;

    // Artist 50 is at position 80, ten rows into the window.
    let next = next_value(&view).await;
    let mut expected = new[24..].to_vec();
    expected.extend(named(46..70));
    assert_eq!((next.before.row, names(&next)), (70, expected));
    closed(view, task).await;
}

#[tokio::test]
async fn rows_added_above_a_kept_first_row_keep_it_in_the_window() {
    let (db, _dir) = hundred_people().await;
    let (view, task) = opened(&db, kept(0, 9)).await;

    let new = added("Aaa Name ", 40);
    write_people(&db, &new).await;

    let next = next_value(&view).await;
    let mut expected = new[30..].to_vec();
    expected.extend(named(0..20));
    assert_eq!((next.before.row, names(&next)), (30, expected));
    closed(view, task).await;
}

#[tokio::test]
async fn a_list_that_stays_at_its_top_shows_the_rows_added_there() {
    let (db, _dir) = hundred_people().await;
    let (view, task) = opened(&db, on_screen(0, 9)).await;

    let new = added("Aaa Name ", 40);
    write_people(&db, &new).await;

    let next = next_value(&view).await;
    assert_eq!((next.before.row, names(&next)), (0, new[..30].to_vec()));
    closed(view, task).await;
}

#[tokio::test]
async fn a_top_row_that_goes_leaves_the_window_at_its_position() {
    let (db, _dir) = hundred_people().await;
    let (view, task) = opened(&db, kept(50, 59)).await;

    let new = added("Artist Name 000a", 25);
    test_records(&db).replace_release_for_test(&release_of(50), with_people(&new).rows()).await;

    // Positions 40 to 69 of the list: artists 15 to 44.
    let next = next_value(&view).await;
    assert_eq!((next.before.row, names(&next)), (40, named(15..45)));
    closed(view, task).await;
}

#[tokio::test]
async fn a_report_of_an_older_value_follows_the_rows_it_names() {
    let (db, _dir) = hundred_people().await;
    let (view, run) = ListView::open(
        reads(&db, &CancellationToken::new()),
        kept(50, 59),
        CancellationToken::new(),
        db.undelivered_changes(),
    );
    let mut run = std::pin::pin!(run);
    run_until_a_value_waits(run.as_mut(), &view).await;
    next_value(&view).await;

    write_people(&db, &added("Artist Name 000a", 25)).await;
    run_until_a_value_waits(run.as_mut(), &view).await;
    // The screen scrolls one row down before it takes the value.
    view.set_visible(kept(51, 60));
    let top = "Artist Name 051".to_string();
    let taken = next_value(&view).await;
    assert!(names(&taken).contains(&top));
    assert_eq!(taken.top_row_moved_by, 25);

    let written = "Artist Name 060a".to_string();
    write_person(&db, "fe", &written).await;
    let values = async {
        loop {
            let value = next_value(&view).await;
            assert!(names(&value).contains(&top), "the window keeps the top row");
            if names(&value).contains(&written) {
                break;
            }
        }
    };
    tokio::select! {
        biased;
        () = run.as_mut() => panic!("the view goes on"),
        () = values => {}
    }
    view.cancel();
    drop(view);
    tokio::time::timeout(HANG_GUARD, run).await.expect("the view's task ends with its handle");
}
