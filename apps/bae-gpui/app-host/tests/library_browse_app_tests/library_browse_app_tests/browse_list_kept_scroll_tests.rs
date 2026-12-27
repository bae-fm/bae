//! A list keeps its scroll while it is out of view, and reports the rows it has in view.

use bae_gpui::MainWindow;
use bae_gpui_bae_kit::{
    theme::ThemeSpace, BridgeArtistSortField, BridgeArtistSummary, BridgeComposerSummary,
    BridgeError, BridgeErrorCategory, BridgeSortDirection,
};
use bae_gpui_library_kit::GpuiLibraryRow;
use bae_gpui_work_budgets::{retry_person_list, scroll_person_list};
use gpui::{px, Pixels, TestAppContext};

use crate::people_window::{artists, composers, picture, Listed, PeopleWindow, SIZE};

const PICTURE: &str = "fetch_library_image_bytes";

fn listed() -> Listed {
    Listed { artists: artists(200), composers: composers(200), ..Default::default() }
}

/// [`listed`] with `added` more artists above the ones it has.
fn grown(added: usize) -> Listed {
    let mut grown = listed();
    let newcomers = artists(added).into_iter().enumerate().map(|(at, mut newcomer)| {
        (newcomer.person_id, newcomer.name) = (format!("newcomer-{at}"), format!("New {at}"));
        newcomer
    });
    grown.artists.splice(0..0, newcomers);
    grown
}

/// [`listed`] without the artist at `at`.
fn shrunk(at: usize) -> Listed {
    let mut shrunk = listed();
    shrunk.artists.remove(at);
    shrunk
}

/// Answer the list's reads from `listed` from now on, the open ones included.
fn relist(window: &mut PeopleWindow, listed: Listed) {
    let listing = window.listing.clone();
    window.update(move |_| listing.change(listed.rows(), Vec::new()));
}

fn artists_offset(window: &PeopleWindow) -> Pixels {
    window.read(|cx| window.session.read(cx).artists_scroll().borrow().offset)
}

fn composers_offset(window: &PeopleWindow) -> Pixels {
    window.read(|cx| window.session.read(cx).composers_scroll().borrow().offset)
}

fn collapse(window: &PeopleWindow) -> f32 {
    window.collapse.borrow().progress()
}

/// Sort the artists by name from the last, without waiting for the rows.
fn reverse_artists(window: &mut PeopleWindow) {
    let session = window.session.clone();
    window.begin(|cx| {
        let slot = session.read(cx).artists().0.clone();
        slot.update(cx, |slot, cx| {
            slot.edit_sort(
                |sort| {
                    sort.set_direction(BridgeArtistSortField::Name, BridgeSortDirection::Descending)
                },
                |error, _| panic!("{error}"),
                cx,
            )
        })
        .expect("the default sort is by name");
    });
}

#[gpui::test]
async fn returns_at_the_kept_offset(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    window.counter.take();
    window.wheel(-30.);
    scroll_person_list().check(&window.counter.take()).unwrap_or_else(|error| panic!("{error}"));
    let kept = artists_offset(&window);
    assert!(kept > px(400.), "the list scrolled to {kept:?}");
    assert_eq!(collapse(&window), 1.);
    let shown = window.painted("Artist ");

    // The page the list left has no scroll of its own.
    window.hide();
    assert_eq!(collapse(&window), 0.);
    let reports = window.reports();

    window.show::<BridgeArtistSummary>();
    assert_eq!(window.painted("Artist "), shown);
    assert_eq!(artists_offset(&window), kept);
    assert_eq!(collapse(&window), 1.);
    // The rows in view are the ones it left, which it already asked for.
    assert_eq!(window.reports(), reports);
}

#[gpui::test]
async fn a_wheel_past_either_end_stands_at_that_end(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();

    window.wheel(30.);
    assert_eq!(artists_offset(&window), px(0.));

    window.wheel(-100_000.);
    assert_eq!(window.painted("Artist ").last().map(String::as_str), Some("Artist 199"));
    let end = artists_offset(&window);
    window.wheel(-30.);
    assert_eq!(artists_offset(&window), end);
}

#[gpui::test]
async fn a_scroll_beside_a_page_leaves_the_page_alone(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    let row = window.middle("Artist 002");
    window.click(row);
    // The picked row stays in view, where it keeps the keyboard's focus.
    let before = window.middle("Artist 002");
    window.counter.take();

    window.wheel(-1.);

    scroll_person_list()
        .allow_renders("PickedPage", 0, "nothing the page reads changed")
        .check(&window.counter.take())
        .unwrap_or_else(|error| panic!("{error}"));
    assert!(artists_offset(&window) > px(0.));
    assert!(window.middle("Artist 002").y < before.y, "the rows scrolled up");
    assert_eq!(window.painted("Page of"), ["Page of artist-2"]);
}

#[gpui::test]
async fn first_list_starts_at_the_top(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    window.wheel(-30.);
    assert_eq!(collapse(&window), 1.);

    window.show::<BridgeComposerSummary>();
    assert_eq!(window.painted("Composer ")[0], "Composer 000");
    assert_eq!(composers_offset(&window), px(0.));
    assert_eq!(collapse(&window), 0.);
}

#[gpui::test]
async fn each_mode_keeps_its_own_offset(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    window.wheel(-30.);
    let artists = artists_offset(&window);
    let shown = window.painted("Artist ");

    window.show::<BridgeComposerSummary>();
    window.wheel(-10.);
    let composers = composers_offset(&window);
    assert!(px(0.) < composers && composers < artists);

    window.show::<BridgeArtistSummary>();
    assert_eq!(window.painted("Artist "), shown);
    assert_eq!(artists_offset(&window), artists);
    assert_eq!(composers_offset(&window), composers);
}

#[gpui::test]
async fn the_report_covers_a_clipped_last_row(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    // The least height cuts the last row off below its name.
    window.input.resize(MainWindow::MIN_SIZE);
    window.show::<BridgeArtistSummary>();
    // The column ends the card's inset above the window's bottom.
    let bottom = f32::from(MainWindow::MIN_SIZE.height) - 40. - f32::from(ThemeSpace::SECTION);
    let (first, last) = *window.reports().last().expect("the list reported its rows");
    let top_of_last = f32::from(ThemeSpace::INLINE) + last as f32 * PeopleWindow::row_height();

    assert_eq!(first, 0);
    assert!(top_of_last < bottom, "the last reported row starts in view");
    assert!(top_of_last + PeopleWindow::row_height() > bottom, "and is cut off");
    assert_eq!(window.painted("Artist ").last(), Some(&format!("Artist {last:03}")));
}

#[gpui::test]
async fn before_the_answer_the_list_reports_the_rows_that_cover_it(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.line.hold("subscribe_list_count");
    window.line.hold("subscribe_list_view");
    window.mount::<BridgeArtistSummary>();
    window.wait_for_read();

    let height = f32::from(SIZE.height) - 40. - f32::from(ThemeSpace::SECTION);
    let rows = (height / PeopleWindow::row_height()).ceil() as usize;
    assert_eq!(window.reports(), [(0, rows)]);
    assert!(window.painted("Artist ").is_empty());

    window.line.release("subscribe_list_count");
    window.line.release("subscribe_list_view");
    window.settle();
    assert_eq!(window.painted("Artist ")[0], "Artist 000");
}

#[gpui::test]
async fn a_reversed_sort_keeps_the_rows_until_the_new_ones_arrive(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    window.wheel(-30.);
    let kept = artists_offset(&window);
    let shown = window.painted("Artist ");

    window.line.hold("subscribe_list_view");
    reverse_artists(&mut window);
    assert_eq!(window.painted("Artist "), shown, "the old rows stay while the new ones are read");

    window.line.release("subscribe_list_view");
    window.settle();
    let reversed = window.painted("Artist ");
    assert_eq!(artists_offset(&window), kept);
    assert_eq!(reversed.len(), shown.len());
    assert!(reversed[0] > reversed[1], "the rows are reversed: {reversed:?}");
}

#[gpui::test]
async fn a_reversed_sort_does_not_follow_the_top_row(cx: &mut TestAppContext) {
    // A list a little taller than the view, so that one window has every person in either
    // order.
    let height = f32::from(SIZE.height)
        - 40.
        - f32::from(ThemeSpace::SECTION)
        - f32::from(ThemeSpace::INLINE);
    let count = (height / PeopleWindow::row_height()).ceil() as usize;
    let listed = Listed { artists: artists(count), ..Default::default() };
    let mut window = PeopleWindow::open(listed, cx).await;
    window.show::<BridgeArtistSummary>();

    reverse_artists(&mut window);
    window.settle();

    assert_eq!(artists_offset(&window), px(0.));
    assert_eq!(window.painted("Artist ")[0], format!("Artist {:03}", count - 1));
}

#[gpui::test]
async fn a_row_that_arrives_above_leaves_the_top_row_in_place(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    window.wheel(-30.);
    let kept = artists_offset(&window);
    let shown = window.painted("Artist ");

    relist(&mut window, grown(1));

    assert_eq!(window.painted("Artist "), shown);
    assert_eq!(artists_offset(&window), kept + GpuiLibraryRow::height());
}

#[gpui::test]
async fn at_the_top_a_row_that_arrives_above_leaves_the_top_row_in_place(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    let shown = window.painted("Artist ");

    relist(&mut window, grown(1));

    assert_eq!(window.painted("Artist "), shown);
    assert_eq!(artists_offset(&window), GpuiLibraryRow::height());
}

#[gpui::test]
async fn a_row_that_leaves_above_leaves_the_top_row_in_place(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    window.wheel(-30.);
    let kept = artists_offset(&window);
    let shown = window.painted("Artist ");

    relist(&mut window, shrunk(3));

    assert_eq!(window.painted("Artist "), shown);
    assert_eq!(artists_offset(&window), kept - GpuiLibraryRow::height());
}

#[gpui::test]
async fn at_the_end_a_count_before_its_rows_keeps_the_top_row(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    window.wheel(-100_000.);
    let end = artists_offset(&window);
    let shown = window.painted("Artist ");

    window.line.hold("subscribe_list_view");
    let listing = window.listing.clone();
    window.begin(move |_| listing.change(shrunk(3).rows(), Vec::new()));
    assert!(window.line.hand_on("subscribe_list_count"), "the count owes no answer");
    window.wait_for_read();
    assert_eq!(window.painted("Artist "), shown);
    assert_eq!(artists_offset(&window), end);

    window.line.release("subscribe_list_view");
    window.settle();
    assert_eq!(window.painted("Artist "), shown);
    assert_eq!(artists_offset(&window), end - GpuiLibraryRow::height());
}

#[gpui::test]
async fn a_row_that_came_above_while_away_keeps_the_top_row(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    window.wheel(-30.);
    let kept = artists_offset(&window);
    let shown = window.painted("Artist ");
    window.hide();

    let listing = window.listing.clone();
    window.update(move |_| listing.change(grown(1).rows(), Vec::new()));
    window.show::<BridgeArtistSummary>();

    assert_eq!(window.painted("Artist "), shown);
    assert_eq!(artists_offset(&window), kept + GpuiLibraryRow::height());
}

#[gpui::test]
async fn a_count_after_its_rows_while_away_keeps_the_top_row(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    window.wheel(-30.);
    let kept = artists_offset(&window);
    let shown = window.painted("Artist ");
    window.hide();

    // A row comes above, and the list's rows answer before its count while no view lays out.
    window.line.hold("subscribe_list_count");
    let listing = window.listing.clone();
    window.begin(move |_| listing.change(grown(1).rows(), Vec::new()));
    assert!(window.line.hand_on("subscribe_list_view"), "the rows owe no answer");
    window.wait_for_read();
    window.line.release("subscribe_list_count");
    window.settle();
    let listing = window.listing.clone();
    window.update(move |_| listing.change(grown(2).rows(), Vec::new()));
    window.show::<BridgeArtistSummary>();

    assert_eq!(window.painted("Artist "), shown);
    assert_eq!(artists_offset(&window), kept + GpuiLibraryRow::height() * 2.);
}

#[gpui::test]
async fn at_the_end_rows_before_their_count_keep_the_top_row(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    window.wheel(-100_000.);
    let end = artists_offset(&window);
    let shown = window.painted("Artist ");
    assert_eq!(shown.last().map(String::as_str), Some("Artist 199"));

    window.line.hold("subscribe_list_count");
    let listing = window.listing.clone();
    window.begin(move |_| listing.change(grown(1).rows(), Vec::new()));
    assert!(window.line.hand_on("subscribe_list_view"), "the rows owe no answer");
    window.wait_for_read();
    assert_eq!(window.painted("Artist "), shown);
    assert_eq!(artists_offset(&window), end + GpuiLibraryRow::height());

    window.line.release("subscribe_list_count");
    window.settle();
    assert_eq!(window.painted("Artist "), shown);
    assert_eq!(artists_offset(&window), end + GpuiLibraryRow::height());
}

#[gpui::test]
async fn a_sync_that_adds_five_screens_above_leaves_the_top_row_in_place(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    window.show::<BridgeArtistSummary>();
    window.wheel(-30.);
    let kept = artists_offset(&window);
    let shown = window.painted("Artist ");
    let reports = window.reports();
    let (first, last) = *reports.last().expect("the list reported its rows");
    let added = 5 * (last - first + 1);

    let listing = window.listing.clone();
    window.update(move |_| listing.change(grown(added).rows(), Vec::new()));
    window.settle();

    assert_eq!(window.painted("Artist "), shown);
    assert_eq!(artists_offset(&window), kept + GpuiLibraryRow::height() * added as f32);
    // Each report since names the rows where they are now, so none moves the window back.
    let since = &window.reports()[reports.len()..];
    assert!(!since.is_empty());
    assert!(since.iter().all(|report| *report == (first + added, last + added)), "{since:?}");
}

#[gpui::test]
async fn measuring_a_row_reads_no_picture(cx: &mut TestAppContext) {
    let mut people = artists(200);
    for person in &mut people {
        person.image = Some(picture(&person.person_id));
    }
    let listed = Listed { artists: people.clone(), ..Default::default() };
    let mut window = PeopleWindow::open(listed, cx).await;
    window.answer_pictures(&people);
    // The list opens far from its first row, which it lays out to measure the rows.
    let session = window.session.clone();
    window.update(move |cx| {
        session.read(cx).artists_scroll().borrow_mut().offset = px(2000.);
    });
    window.show::<BridgeArtistSummary>();

    let (first, last) = *window.reports().last().expect("the list reported its rows");
    let pictures = window.calls(PICTURE);
    assert!(first > 0);
    assert_eq!(pictures.len(), last - first + 1, "one picture for each row in view");
    assert!(
        pictures.iter().all(|call| !call.contains("\"artist-0\"")),
        "the measured row asked for its picture: {pictures:?}"
    );
}

#[gpui::test]
async fn a_list_with_no_credits_says_so(cx: &mut TestAppContext) {
    let album = super::library_page_tiles_tests::album(1, None, None);
    let listed = Listed { albums: vec![album], ..Default::default() };
    let mut window = PeopleWindow::open(listed, cx).await;
    let session = window.session.clone();
    window.update(move |cx| session.update(cx, |session, cx| session.start(cx)));

    window.show::<BridgeArtistSummary>();
    assert_eq!(window.painted("No "), ["No artist credits in your library"]);

    window.show::<BridgeComposerSummary>();
    assert_eq!(window.painted("No "), ["No composer credits in your library"]);
}

#[gpui::test]
async fn a_failed_first_read_is_retried_in_its_place(cx: &mut TestAppContext) {
    let mut window = PeopleWindow::open(listed(), cx).await;
    let busy = BridgeError::diagnostic(BridgeErrorCategory::DatabaseBusy, "busy");
    window.listing.fail_lists(Some(busy));
    window.show::<BridgeArtistSummary>();
    assert_eq!(window.painted("Could not read"), ["Could not read your library"]);
    assert!(window.painted("Artist ").is_empty());

    window.listing.fail_lists(None);
    let reads = |window: &PeopleWindow| {
        (window.calls("subscribe_list_count").len(), window.calls("subscribe_list_view").len())
    };
    let (counts, views) = reads(&window);
    window.click_within("Retry", retry_person_list());
    assert_eq!(reads(&window), (counts + 1, views + 1));
    assert!(window.painted("Could not read").is_empty());
    assert_eq!(window.painted("Artist ")[0], "Artist 000");
}
