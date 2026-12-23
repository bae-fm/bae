use gpui::TestAppContext;

use super::album_fixtures::{open, untitled};

/// What the pop-up of a release filed under an untitled album shows.
async fn shows(artist: Option<&str>, words: &str) {
    let mut fixture = open(untitled(artist)).await;
    let painted = fixture.window.input.painted_words();
    assert!(painted.iter().any(|painted| painted == words), "{painted:?}");
    fixture.window.finish();
}

#[gpui::test]
async fn untitled_album_has_label(_cx: &mut TestAppContext) {
    shows(None, "Untitled album").await;
}

#[gpui::test]
async fn untitled_album_includes_artist(_cx: &mut TestAppContext) {
    shows(Some("Artist Name"), "Untitled album · Artist Name").await;
}
