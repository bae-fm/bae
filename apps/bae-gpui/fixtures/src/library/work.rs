//! The work that the work boards open from the search, and what its page shows.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    bridge_media_terms, BridgeFactTerm, BridgeMediaCount, BridgeMedium, BridgeReleaseName,
    BridgeSearchResults, BridgeTermLabel, BridgeWorkReleaseSummary, BridgeWorkSections,
    BridgeWorkSummary,
};
use bae_gpui_bae_kit_services::WorkPageValue;
use bae_gpui_fake_core::{FakeLibrary, FakePeopleFixtures};

use crate::{
    board_picture_bytes,
    main_window::{answer_library_picture, cover},
    search,
};

/// The work's title.
pub const TITLE: &str = "Low Tide Suite";
/// The album that the work's picture and its recordings are from.
const RECORDED_ON: &str = "Blue Room Sessions";

/// The search boards' library, whose work has a page.
pub fn library() -> FakeLibrary {
    let mut library = search::library();
    let image = cover(RECORDED_ON);
    answer_library_picture(&library, &image, board_picture_bytes(RECORDED_ON));
    library.people =
        Arc::new(FakePeopleFixtures { works: Some([page()].into()), ..Default::default() });
    library
}

/// What a search for the work's title finds: the work.
pub fn found() -> BridgeSearchResults {
    let mut results = BridgeSearchResults {
        works: vec![summary("work-suite", TITLE)],
        found: true,
        ..BridgeSearchResults::default()
    };
    results.section_counts.works = 1;
    results
}

fn summary(work_id: &str, title: &str) -> BridgeWorkSummary {
    BridgeWorkSummary {
        work_id: work_id.into(),
        title: title.into(),
        composer_names: Some("Ada Lindqvist".into()),
        representative_cover: Some(cover(RECORDED_ON)),
    }
}

/// The release of `album`, named `name` on `media`.
fn release(
    album: &str,
    name: BridgeReleaseName,
    media: Vec<BridgeFactTerm>,
) -> BridgeWorkReleaseSummary {
    BridgeWorkReleaseSummary {
        release_id: format!("release-{album}"),
        album_id: format!("album-{album}"),
        album_title: album.into(),
        name,
        media,
        cover: Some(cover(album)),
    }
}

/// The work's three parts, the two releases that have it and two of its recordings.
pub fn page() -> WorkPageValue {
    let parts = ["I. Ebb", "II. Slack Water", "III. Flood"]
        .map(|part| summary(&format!("work-{part}"), part))
        .into();
    let cd = bridge_media_terms(vec![BridgeMediaCount { medium: BridgeMedium::Cd, count: 1 }]);
    let lp =
        vec![BridgeFactTerm::Worded { label: BridgeTermLabel::Verbatim { text: "LP".into() } }];
    let releases = vec![
        release(RECORDED_ON, BridgeReleaseName::Described { year: None, media: cd.clone() }, cd),
        release("Glass Harbor", BridgeReleaseName::Named { name: "2014 reissue".into() }, lp),
    ];
    let tracks = [("I. Ebb", 432), ("II. Slack Water", 408)]
        .map(|(part, seconds)| {
            let title = format!("{TITLE}: {part}");
            search::track(&title, "Northlight String Quartet", RECORDED_ON, seconds, None)
        })
        .into();
    WorkPageValue {
        work: summary("work-suite", TITLE),
        parts,
        releases,
        tracks,
        sections: BridgeWorkSections { child_work_count: 3, release_count: 2, track_count: 2 },
    }
}
