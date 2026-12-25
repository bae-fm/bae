use gpui::TestAppContext;

use crate::grid_fixture::{album, credits, grouping_budget, Albums, GridFixture};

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
    let painted = fixture.window.painted_texts();
    let painted_box = |words: &str| {
        let text = painted.iter().find(|(text, _)| text == words);
        text.unwrap_or_else(|| panic!("no painted {words:?} in {painted:?}")).1
    };
    let (title, other_artist) = (painted_box("Album 1"), painted_box("Ivo Tern"));
    let card = fixture.bounds("album-card-album-1-Mara Quill").expect("album 1 is in view");
    assert!(card.contains(&other_artist.origin) && card.contains(&other_artist.bottom_right()));
    assert!(other_artist.top() >= title.bottom(), "{other_artist:?} is not under {title:?}");
    let tree = fixture.window.tree();
    let nodes = tree["nodes"].as_object().expect("GPUI reports nodes");
    let headings = nodes
        .values()
        .filter(|node| node["aria"]["role"] == "Button" && node["aria"]["label"] == "Mara Quill");
    assert_eq!(headings.count(), 1, "{tree}");
    fixture.finish();
}
