//! What the release editor leaves on an album's page in the main window.

use std::{
    sync::{Arc, Mutex},
    time::Duration,
};

use bae_gpui_app_host::{
    credit_fixtures::{catalogs_find, field_of, library_finds, typed},
    editor_fixtures::{change_album_people, saved},
    release_gallery::RELEASE,
};
use bae_gpui_bae_kit::{
    BridgeAlbumDetailRequest, BridgeCreditLine, BridgeCreditedName, BridgePersonAssignment,
    BridgePersonLink,
};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_fake_core::{FakeLibrary, FakeReleaseEdit, ReleaseEditPart};
use bae_gpui_work_budgets::WorkBudget;
use gpui::TestAppContext;

use super::app_stage::{answer_album_page, open, open_release_editor, press, says, settle};
use crate::album_page::stage::page;

/// A saved release with no tracks, which its editor opens on.
fn opens_on(library: &mut FakeLibrary) {
    *library.release_edit.lock().unwrap() = Some((RELEASE.into(), saved(Vec::new())));
}

#[gpui::test]
async fn closes_edit_release(_cx: &mut TestAppContext) {
    let mut app = open(opens_on).await;
    open_release_editor(&mut app);

    app.interaction(WorkBudget::discrete("Close the editor"), |window| {
        window.click("release-edit-close")
    });

    assert!(app.window.visual.debug_bounds("release-edit-close").is_none());
    press(&mut app, "album-header-options", settle);
    assert!(says(&mut app, "Edit…"));
    app.finish();
}

#[gpui::test]
async fn saves_release_artist(_cx: &mut TestAppContext) {
    let added = "Guest Four";
    let credited = ["Guest One", "Guest Two", "Guest Three"];
    let saved_artists: Arc<Mutex<Vec<String>>> = Arc::default();
    let given = saved_artists.clone();
    let mut app = open(move |library| {
        // No track rows, so that the release's artist field is the one artist field.
        let mut form = saved(Vec::new());
        form.album_artists = field_of(&credited.map(typed));
        *library.release_edit.lock().unwrap() = Some((RELEASE.into(), form));
        library.release_edit_change = Arc::new(|before, edit| {
            let FakeReleaseEdit::Change(change) = edit else {
                panic!("the field sends a change of the form, not {edit:?}");
            };
            let mut after = before.clone();
            change_album_people(&mut after, change);
            after.changed_parts = [ReleaseEditPart::AlbumArtists].into();
            after.changed = true;
            Ok(after)
        });
        library.release_edit_save = Some(Arc::new(move |form, _| {
            let credits = form.album_artists.iter().flat_map(|field| &field.credits);
            let names = credits.map(|credit| match &credit.credited.artist {
                BridgePersonAssignment::Credit { credit } => credit.name.clone(),
                BridgePersonAssignment::Picked { artist, .. } => artist.name.clone(),
            });
            *given.lock().unwrap() = names.collect();
            Ok(("album-1".into(), form.clone()))
        }));
        let people = Arc::get_mut(&mut library.people).expect("no session reads the people");
        library_finds(people, added, &[]);
        catalogs_find(people, added, &[], None);
    })
    .await;
    open_release_editor(&mut app);
    press(&mut app, "album-artist-field", settle);
    for character in added.chars() {
        app.window.type_text(&character.to_string());
    }
    app.cx.executor().advance_clock(Duration::from_millis(500));
    app.settle().unwrap();
    press(&mut app, "pick-list-add", settle);

    let budget = WorkBudget::discrete("Save")
        .allow_draws(4, "GPUI draws the press, the release and each answer");
    app.interaction(budget, |window| window.click("release-editor-identify-save"));
    let saved_artists = saved_artists.lock().unwrap().clone();
    assert_eq!(saved_artists, ["Guest One", "Guest Two", "Guest Three", added]);

    // Core reads the page again, with the credits the save gave it.
    let mut read = page(1, &[RELEASE], RELEASE);
    let names = saved_artists.iter().map(|name| BridgeCreditedName {
        name: name.clone(),
        join: None,
        link: Some(BridgePersonLink::Artist { id: name.clone() }),
    });
    read.head.album.artist_line = BridgeCreditLine { names: names.collect() };
    let request = BridgeAlbumDetailRequest {
        album_id: "album-1".into(),
        chosen_release_id: None,
        track_id: None,
    };
    answer_album_page(&mut app, &request, &read);

    let painted = app.window.painted_elements().into_iter();
    let links = painted.filter(|(role, ..)| *role == Role::Link).map(|(_, name, _)| name);
    let links: Vec<_> = links.collect();
    for name in &saved_artists {
        assert!(links.contains(name), "{links:?}");
    }
    app.finish();
}
