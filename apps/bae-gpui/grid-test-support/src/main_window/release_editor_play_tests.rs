//! A track's *Play* button in the release editor, in the main window.

use bae_gpui_app_host::{
    editor_fixtures::opening,
    folder_fixtures::{one_side, track_row},
    release_gallery::RELEASE,
};
use bae_gpui_bae_kit::{BridgePlaybackValueState, BridgeReleaseEditHead, BridgeTrackAudition};
use bae_gpui_fake_core::FakeLibrary;
use bae_gpui_work_budgets::{play_track_in_editor, playing_track_changes};
use gpui::TestAppContext;

use super::app_stage::{current_track, open, open_release_editor, paints};

/// A release of one track that the library plays, which its editor opens on.
fn one_library_track(library: &mut FakeLibrary) {
    let mut row = track_row(1);
    row.audition = BridgeTrackAudition::LibraryTrack;
    let mut form = opening();
    form.head = Some(BridgeReleaseEditHead {
        cover: None,
        source_audio: None,
        records: None,
        discogs_page: None,
    });
    form.tracks = Some(one_side(vec![row]));
    *library.release_edit.lock().unwrap() = Some((RELEASE.into(), form));
}

#[gpui::test]
async fn plays_track_in_editor(_cx: &mut TestAppContext) {
    let mut app = open(one_library_track).await;
    open_release_editor(&mut app);

    app.interaction(play_track_in_editor(), |window| window.click("track-audition-track-1"));

    let played = format!("{RELEASE}, Some(\"track-1\"), false");
    assert_eq!(app.host.line.arguments("play_release"), [played]);
    let library = app.host.libraries[0].clone();
    app.counted(playing_track_changes(), |_| {
        let track = current_track("track-1", "Played Track");
        library.publish_playback(BridgePlaybackValueState::Playing { track });
    });
    assert!(paints(&mut app, "Played Track"));
    assert!(app.window.visual.debug_bounds("release-edit-close").is_some());
    assert!(app.host.line.arguments("release_edit.change").is_empty());
    app.finish();
}
