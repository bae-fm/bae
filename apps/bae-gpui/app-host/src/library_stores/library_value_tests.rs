use bae_gpui_bae_kit::{
    BridgeAlbumRating, BridgeImageRef, BridgeLibraryImageType, BridgeRater, BridgeReleaseName,
    BridgeStars,
};
use bae_gpui_bae_kit_store::{ReleaseDetail, ReleaseSummary};
use bae_gpui_fake_core::fake_album_page;

fn cover(version: &str) -> BridgeImageRef {
    BridgeImageRef {
        id: "release-1".into(),
        version: version.into(),
        image_type: BridgeLibraryImageType::Cover,
    }
}

#[test]
fn from_list_row() {
    let summary = ReleaseSummary {
        id: "release-1".into(),
        album_id: "album-1".into(),
        media: Vec::new(),
        media_terms: Vec::new(),
        storage_actions: Vec::new(),
        upload: None,
        file_count: 0,
        total_size: 200,
        cover: Some(cover("2")),
    };
    assert_eq!(summary.total_size, 200);
    assert_eq!(summary.cover, Some(cover("2")));
}

#[test]
fn detail_carries_name_and_cover() {
    let name = BridgeReleaseName::Named { name: "Deluxe Edition".into() };
    let detail = ReleaseDetail {
        name: name.clone(),
        cover: Some(cover("7")),
        ..fake_album_page("album-1", "release-1").release
    };
    assert_eq!(detail.name, name);
    assert_eq!(detail.cover.unwrap().version, "7");
}

#[test]
fn album_detail_carries_its_rating() {
    let mut detail = fake_album_page("album-1", "release-1");
    let rating = BridgeAlbumRating::Stars {
        mine: Some(BridgeStars::Four),
        raters: Some(vec![
            BridgeRater::You,
            BridgeRater::Member { name: "Rowan".into(), stars: BridgeStars::Two },
        ]),
    };
    detail.head.rating = rating.clone();
    assert_eq!(detail.head.rating, rating);
}

#[test]
fn album_detail_holds_its_releases() {
    let mut detail = fake_album_page("album-1", "r-2");
    detail.head.album.primary_release_id = "r-1".into();
    let primary = fake_album_page("album-1", "r-1").choices.releases.remove(0);
    detail.choices.releases.insert(0, primary);
    detail.choices.shown_release_index = 1;
    detail.choices.shown_release_can_become_primary = true;
    detail.choices.shows_release_choices = true;
    assert_eq!(detail.head.album.id, "album-1");
    assert_eq!(
        detail.choices.releases.iter().map(|release| release.id.as_str()).collect::<Vec<_>>(),
        ["r-1", "r-2"]
    );
    assert_eq!(detail.release.name, BridgeReleaseName::Named { name: "Edition r-2".into() });
    assert_eq!(detail.choices.shown_release_index, 1);
    assert!(detail.choices.shown_release_can_become_primary);
    assert!(detail.choices.shows_release_choices);
}
