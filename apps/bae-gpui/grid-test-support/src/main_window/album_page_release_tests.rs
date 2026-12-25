//! The artist's name on an album's page in the main window and in its Details, each of which
//! opens the artist's page.

use std::sync::Arc;

use bae_gpui_app_host::{people_fixtures::add_person, FakeApp};
use bae_gpui_bae_kit::BridgeAlbumDetailRequest;
use bae_gpui_bae_kit_store::AlbumDetail;
use bae_gpui_fake_core::FakePeopleFixtures;
use bae_gpui_work_budgets::{open_artist_from_album, open_artist_from_details, WorkBudget};
use gpui::TestAppContext;

use super::app_stage::{answer_album_page, open, open_first_album, paints};
use crate::album_page::stage::{detailed, page};

/// The first album's page, as core's reads answer it.
fn first_album() -> AlbumDetail {
    page(1, &["release-1"], "release-1")
}

/// The main window on the first album's page, over a library with the page of its artist.
async fn on_the_album() -> FakeApp {
    let mut app = open(|library| {
        let mut people = FakePeopleFixtures::default();
        add_person(&mut people, "artist", "Mara Quill", Vec::new(), Vec::new());
        library.people = Arc::new(people);
        detailed(1)(library);
    })
    .await;
    open_first_album(&mut app, &first_album());
    app
}

/// Click `name`, the artist's, and check that the artist's page shows.
fn open_the_artist(app: &mut FakeApp, budget: WorkBudget, name: &'static str) {
    app.counted(budget, |app| {
        app.window.click(name);
        // The artist's page names the album on Back, so core reads the album again.
        let request = BridgeAlbumDetailRequest {
            album_id: "album-1".into(),
            chosen_release_id: None,
            track_id: None,
        };
        answer_album_page(app, &request, &first_album());
    });

    assert!(app.window.visual.debug_bounds("sheet").is_none());
    assert!(app.window.visual.debug_bounds("library-back").is_some(), "no Back");
    assert!(paints(app, "Mara Quill"));
    assert_eq!(app.host.line.arguments("subscribe_person_head.set_id"), [r#""artist""#]);
}

#[gpui::test]
async fn artist_in_details_opens_their_page(_cx: &mut TestAppContext) {
    let mut app = on_the_album().await;
    app.window.click("album-header-details");
    app.settle().unwrap();

    open_the_artist(&mut app, open_artist_from_details(), "details-tile-0-0-0-name");

    app.finish();
}

#[gpui::test]
async fn artist_on_the_page_opens_their_page(_cx: &mut TestAppContext) {
    let mut app = on_the_album().await;

    open_the_artist(&mut app, open_artist_from_album(), "album-header-artists-0");

    app.finish();
}
