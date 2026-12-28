//! A work's page in the Library: the links that leave it for an album, and the ones that open it
//! from an album.

use bae_gpui_app_host::people_fixtures::work_pages;
use bae_gpui_app_host::release_details_fixtures::details;
use bae_gpui_bae_kit::{
    BridgeCreditsSection, BridgeDetailsWork, BridgeTrackCredits, BridgeWorkPage, BridgeWorksHeading,
};
use bae_gpui_fake_core::{FakeAnswers, FakePeopleFixtures};
use bae_gpui_services::ui_store::LibraryBrowserMode;
use bae_gpui_work_budgets::library_press;
use gpui::TestAppContext;

use super::stage::{Credits, Fixture, LibraryStage};

/// The work of [`work_pages`].
const WORK: &str = "work-0";

fn fixture() -> Fixture {
    let people = FakePeopleFixtures { works: Some(work_pages()), ..Default::default() };
    Fixture { people, ..Fixture::default() }
}

/// The page of the work, opened in place.
async fn work_page(cx: &mut TestAppContext) -> LibraryStage {
    let mut stage = LibraryStage::open(fixture(), cx).await;
    let ui = stage.browse.ui.clone();
    stage.update(|cx| ui.update(cx, |ui, cx| ui.open_work(WORK.into(), cx)));
    stage
}

fn shows_albums(stage: &mut LibraryStage) -> bool {
    let ui = stage.browse.ui.clone();
    stage.window.visual.update(|_, cx| {
        let ui = ui.read(cx);
        ui.library_pages().is_empty() && ui.library_browser_mode() == LibraryBrowserMode::Albums
    })
}

#[gpui::test]
async fn release_on_the_works_page_opens_its_album(cx: &mut TestAppContext) {
    let mut stage = work_page(cx).await;

    stage.within(library_press("Open a release on a work's page", 10), |stage| {
        stage.click_opening("release:release-1");
        stage.answer_album_page(1);
    });

    assert!(shows_albums(&mut stage));
    assert!(stage.paints("Album 1 Track 1-01"), "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
async fn double_click_on_a_recording_opens_its_album_at_the_track(cx: &mut TestAppContext) {
    let mut stage = work_page(cx).await;

    stage.within(library_press("Open a recording's album at the track", 13), |stage| {
        stage.double_click_opening("page-track-track-1");
        stage.answer_album_page(1);
    });

    assert!(shows_albums(&mut stage));
    assert!(stage.shows("album-track-track-1"), "{:?}", stage.words());
    stage.close();
}

/// An album's page over the album grid, whose release's details and whose first track's credits
/// name the work.
async fn album_naming_the_work(cx: &mut TestAppContext) -> LibraryStage {
    let work = BridgeDetailsWork {
        work_id: WORK.into(),
        title: "Low Tide Suite".into(),
        depth: 0,
        page: BridgeWorkPage::Held { work_id: WORK.into() },
        composers: None,
        tracks: None,
    };
    let credits = BridgeTrackCredits {
        track_id: "track-40-1-1".into(),
        title: "Album 40 Track 1-01".into(),
        position_text: "1".into(),
        sections: vec![BridgeCreditsSection::Works {
            heading: BridgeWorksHeading::Work,
            works: vec![work.clone()],
        }],
    };
    let mut track_credits = Credits::default();
    track_credits.set("track-40-1-1".into(), vec![Ok(Some(credits))]);
    let mut release = details("Album 40", "Juno Vale");
    release.album_id = "album-40".into();
    release.credit_sections = vec![BridgeCreditsSection::Works {
        heading: BridgeWorksHeading::Work,
        works: vec![work.clone()],
    }];
    let mut release_details = FakeAnswers::default();
    release_details.set("release-of-album-40".to_owned(), vec![Ok(Some(release))]);
    let fixture = Fixture { credits: track_credits, release_details, ..self::fixture() };
    let mut stage = LibraryStage::open(fixture, cx).await;
    stage.click_opening("album-card-album-40-");
    stage.answer_album_page(40);
    stage
}

#[gpui::test]
async fn work_in_details_opens_its_page(cx: &mut TestAppContext) {
    let mut stage = album_naming_the_work(cx).await;
    stage.click("album-header-details");
    assert!(stage.shows("sheet"), "{:?}", stage.words());

    stage.within(library_press("Open a work from Details", 3), |stage| {
        stage.click_named_opening("Low Tide Suite");
        stage.owe_back_title(40);
        stage.settle();
    });

    assert!(!stage.shows("sheet"), "{:?}", stage.words());
    assert!(stage.shows("library-back"));
    assert!(stage.paints("Work Title"), "{:?}", stage.words());
    assert!(stage.paints("Track Title 1"), "{:?}", stage.words());
    assert_eq!(stage.calls("subscribe_work_head.set_id"), [format!("{WORK:?}")]);
    stage.close();
}

#[gpui::test]
async fn work_in_credits_opens_its_page(cx: &mut TestAppContext) {
    let mut stage = album_naming_the_work(cx).await;
    stage.right_click("album-track-track-40-1-1");
    // Play, Play next, Add to queue, a divider, Credits.
    stage.click("menu-line-4");

    stage.within(library_press("Open a work from a track's credits", 3), |stage| {
        stage.click_named_opening("Low Tide Suite");
        stage.owe_back_title(40);
        stage.settle();
    });

    assert!(stage.shows("library-back"));
    assert!(stage.paints("Work Title"), "{:?}", stage.words());
    assert!(stage.paints("Track Title 1"), "{:?}", stage.words());
    assert_eq!(stage.calls("subscribe_work_head.set_id"), [format!("{WORK:?}")]);
    stage.close();
}
