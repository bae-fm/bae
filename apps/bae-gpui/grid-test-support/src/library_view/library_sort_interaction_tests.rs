//! The sort row over the albums and the artists.

use bae_gpui_app_host::people_window::artists;
use bae_gpui_app_test_support::WindowStep;
use bae_gpui_bae_kit::{
    BridgeArtistSortField, BridgeArtistSummary, BridgeComposerSortField, BridgeSortDirection,
    BridgeSortField,
};
use bae_gpui_services::ui_store::LibraryBrowserMode::Artists;
use bae_gpui_work_budgets::{
    library_albums_sorted_from_menu, library_press, library_unshown_sort_saved,
};
use gpui::TestAppContext;

use super::stage::{albums_sorted, artists_sorted, Fixture, LibraryStage};

/// Three artists, whose album counts run against their names' order.
fn counted_artists() -> Vec<BridgeArtistSummary> {
    let mut artists = artists(3);
    for (artist, count) in artists.iter_mut().zip([5, 3, 1]) {
        artist.count_line.count = count;
    }
    artists
}

/// The title of the grid's top left card.
fn top_left(stage: &mut LibraryStage) -> String {
    stage.painted("Album ").first().cloned().unwrap_or_default()
}

/// Sort the albums by artist and then by each of `then`, the date added newest first.
fn sort_by_artist_then(stage: &mut LibraryStage, then: &[BridgeSortField]) {
    let session = stage.browse.session().clone();
    stage.update(|cx| {
        let slot = session.read(cx).albums().0.clone();
        slot.update(cx, |slot, cx| {
            slot.edit_sort(
                |sort| {
                    sort.replace(BridgeSortField::DateAdded, BridgeSortField::Artist)?;
                    then.iter().for_each(|&field| sort.add(field));
                    sort.set_direction(BridgeSortField::DateAdded, BridgeSortDirection::Descending)
                },
                |error, _| panic!("{error}"),
                cx,
            )
        })
        .expect("the albums are sorted by date added");
    });
}

#[gpui::test]
async fn field_menu_sorts_by_artist(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    stage.click_named("Date added");

    stage.within(library_albums_sorted_from_menu(), |stage| {
        stage.click_named("Artist");
    });

    stage.named("Artist");
    assert!(!stage.paints("Date added"), "{:?}", stage.words());
    stage.expect_browse(&albums_sorted([(
        BridgeSortField::Artist,
        BridgeSortDirection::Descending,
    )]));
    // The direction stays descending, so Singer's four albums come first.
    let first: Vec<String> = stage.painted("Album 0").into_iter().take(4).collect();
    assert_eq!(first, ["Album 01", "Album 02", "Album 03", "Album 04"]);
    stage.close();
}

#[gpui::test]
async fn remove_drops_the_criterion(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    sort_by_artist_then(&mut stage, &[BridgeSortField::DateAdded]);
    assert_eq!(top_left(&mut stage), "Album 04");

    stage.within(library_press("Remove a sort criterion", 11), |stage| {
        // The first pill's, of the artist.
        let painted = stage.window.painted_elements();
        let at = painted
            .iter()
            .find(|(_, name, _)| name == "Remove sort criterion")
            .expect("two pills can be removed")
            .2
            .center();
        stage.window.visual.simulate_click(at, gpui::Modifiers::none());
        stage.settle();
    });

    // By date added alone, newest first, and the one pill left offers no removal.
    assert_eq!(top_left(&mut stage), "Album 40");
    assert!(!stage.paints("Artist"), "{:?}", stage.words());
    stage.named("Date added");
    let painted = stage.window.painted_elements();
    assert!(painted.iter().all(|(_, name, _)| name != "Remove sort criterion"), "{painted:?}");
    stage.expect_browse(&albums_sorted([(
        BridgeSortField::DateAdded,
        BridgeSortDirection::Descending,
    )]));
    stage.close();
}

/// A person removes a second pill while the first removal is still being saved.
#[gpui::test]
async fn a_second_removal_during_a_save_keeps_the_first(cx: &mut TestAppContext) {
    let mut stage = LibraryStage::open(Fixture::default(), cx).await;
    sort_by_artist_then(&mut stage, &[BridgeSortField::Title, BridgeSortField::DateAdded]);

    stage.within(library_press("Remove two sort criteria", 11), |stage| {
        // The artist's pill and the title's, both pressed before the first save returns.
        stage.window.visual.update(|window, cx| {
            for nth in 0..2 {
                WindowStep::ClickNth("Remove sort criterion", nth).perform(window, cx);
            }
        });
        stage.settle();
    });

    assert!(!stage.paints("Artist") && !stage.paints("Title"), "{:?}", stage.words());
    assert_eq!(top_left(&mut stage), "Album 40");
    stage.close();
}

async fn artists_stage(cx: &mut TestAppContext) -> LibraryStage {
    let fixture = Fixture { artists: counted_artists(), ..Fixture::default() };
    let mut stage = LibraryStage::open(fixture, cx).await;
    stage.show_mode(Artists);
    stage
}

#[gpui::test]
async fn direction_reverses_the_artists(cx: &mut TestAppContext) {
    let mut stage = artists_stage(cx).await;
    assert_eq!(stage.painted("Artist 0"), ["Artist 000", "Artist 001", "Artist 002"]);

    stage.within(library_press("Reverse the artists' sort", 3), |stage| {
        stage.click_named("Ascending");
    });

    assert_eq!(stage.painted("Artist 0"), ["Artist 002", "Artist 001", "Artist 000"]);
    stage.expect_browse(&artists_sorted(
        BridgeArtistSortField::Name,
        BridgeSortDirection::Descending,
    ));
    stage.close();
}

#[gpui::test]
async fn field_menu_sorts_artists_by_count(cx: &mut TestAppContext) {
    let mut stage = artists_stage(cx).await;
    stage.click_named("Name");

    stage.within(library_press("Sort the artists by album count", 3), |stage| {
        stage.click_named("Albums");
    });

    assert_eq!(stage.painted("Artist 0"), ["Artist 002", "Artist 001", "Artist 000"]);
    stage.expect_browse(&artists_sorted(
        BridgeArtistSortField::AlbumCount,
        BridgeSortDirection::Ascending,
    ));
    stage.close();
}

/// The composers' sort is saved while the artists show, so only the heading has something to
/// read again.
#[gpui::test]
async fn a_save_of_the_composers_sort_leaves_the_artists_undrawn(cx: &mut TestAppContext) {
    let mut stage = artists_stage(cx).await;
    let session = stage.browse.session().clone();
    let budget = library_unshown_sort_saved()
        .allow_renders(
            "bae_gpui_library_browse::library_people::GpuiLibraryPeople",
            0,
            "the artists' order stays",
        )
        .allow_renders(
            "bae_gpui_library_browse::browse_list::BrowseList",
            0,
            "the artists' rows stay",
        );

    stage.within(budget, |stage| {
        stage.update(|cx| {
            let slot = session.read(cx).composers().0.clone();
            slot.update(cx, |slot, cx| {
                slot.edit_sort(
                    |sort| {
                        sort.set_direction(
                            BridgeComposerSortField::Name,
                            BridgeSortDirection::Descending,
                        )
                    },
                    |error, _| panic!("{error}"),
                    cx,
                )
            })
            .expect("the composers are sorted by name");
        });
    });

    assert_eq!(stage.painted("Artist 0"), ["Artist 000", "Artist 001", "Artist 002"]);
    stage.close();
}
