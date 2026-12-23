use bae_gpui_bae_kit::{BridgeCreditLine, BridgeCreditedName};
use gpui::TestAppContext;

use crate::grid_fixture::{album, grouping_budget, Albums, GridFixture};

/// The credit line that names `artists`.
fn credits(artists: &[&str]) -> BridgeCreditLine {
    let name =
        |artist: &&str| BridgeCreditedName { name: (*artist).into(), join: None, link: None };
    BridgeCreditLine { names: artists.iter().map(name).collect() }
}

/// Each card of an artist's group reads its title, the album's other artists
/// and its year, and the group's heading alone names the group's artist.
#[gpui::test]
async fn grouped_card_credits(_cx: &mut TestAppContext) {
    let mut duet = album(1, "Mara Quill");
    duet.album.artist_line = credits(&["Mara Quill", "Ivo Tern"]);
    duet.display_artist_line = Some(credits(&["Ivo Tern"]));
    let mut solo = album(2, "Mara Quill");
    solo.display_artist_line = None;
    let albums = vec![duet, solo];
    let mut fixture = GridFixture::open(Albums {
        flat: albums.clone(),
        groups: vec![("Mara Quill".into(), albums)],
    })
    .await;
    fixture.within(grouping_budget(), |fixture| fixture.group_by_artist(true));
    let names =
        |read: Vec<(String, String)>| read.into_iter().map(|(_, name)| name).collect::<Vec<_>>();
    assert_eq!(
        names(fixture.card_reads("album-card-album-1-Mara Quill")),
        ["Album 1", "Ivo Tern", "1990", "Album options"]
    );
    assert_eq!(
        names(fixture.card_reads("album-card-album-2-Mara Quill")),
        ["Album 2", "1990", "Album options"]
    );
    let tree = fixture.window.tree();
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
    let headings = nodes
        .values()
        .filter(|node| node["aria"]["role"] == "Button" && node["aria"]["label"] == "Mara Quill");
    assert_eq!(headings.count(), 1, "{tree}");
    fixture.finish();
}
