use gpui::TestAppContext;

use crate::grid_fixture::{Albums, GridFixture};

#[gpui::test]
async fn voice_over_reads_the_card(_cx: &mut TestAppContext) {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    let read = fixture.card_reads("album-card-album-1-");
    let read: Vec<_> = read.iter().map(|(role, name)| (role.as_str(), name.as_str())).collect();
    assert_eq!(
        read,
        [
            ("Label", "Album 1"),
            ("Label", "Mara Quill"),
            ("Label", "1990"),
            ("Button", "Album options"),
        ]
    );
    fixture.finish();
}
