//! A fake library's person and work pages.

use std::sync::Arc;

use bae_gpui_bae_kit::{
    BridgeAlbumLayout, BridgeDurationClock, BridgeImageRef, BridgeLibraryImageType,
    BridgeListedRows, BridgeListedSection, BridgeListedTrack, BridgeListedWork, BridgePersonHead,
    BridgePersonListing, BridgePersonSectionKind, BridgePersonShownText, BridgePersonWork,
    BridgeReleaseName, BridgeTrackDisplay, BridgeTrackRating, BridgeTrackRow, BridgeWebLink,
    BridgeWorkReleaseSummary, BridgeWorkSections, BridgeWorkSummary,
};
use bae_gpui_bae_kit_services::WorkPageValue;
use bae_gpui_fake_core::FakePeopleFixtures;

/// The person whose page [`fixtures`] gives.
pub const PERSON: &str = "person-1";

/// A section of `count`, of which the page shows the first `shown`, `shown` its most too: a test
/// whose section can show more gives `most` itself.
pub fn section(kind: BridgePersonSectionKind, count: u64, shown: u64) -> BridgeListedSection {
    BridgeListedSection {
        kind,
        count,
        held: count,
        shown,
        most: shown,
        shows_see_all: count > shown,
        discogs_page: None,
    }
}

/// The listing of a page with `sections`, whose lists are saved whole.
pub fn listing(sections: Vec<BridgeListedSection>) -> BridgePersonListing {
    BridgePersonListing { sections, notice: None }
}

pub fn head(person_id: &str, name: &str) -> BridgePersonHead {
    BridgePersonHead {
        person_id: person_id.into(),
        name: name.into(),
        picture: None,
        also_known_as: None,
        linked: Vec::new(),
        unlinked: Vec::new(),
    }
}

/// A library that holds [`PERSON`] with `sections` and `links`, and answers any count of tiles.
pub fn fixtures(
    sections: Vec<BridgeListedSection>,
    links: Vec<BridgeWebLink>,
) -> FakePeopleFixtures {
    let mut fixtures = FakePeopleFixtures::default();
    add_person(&mut fixtures, PERSON, "Person Name", sections, links);
    fixtures
}

pub fn add_person(
    fixtures: &mut FakePeopleFixtures,
    person_id: &str,
    name: &str,
    sections: Vec<BridgeListedSection>,
    links: Vec<BridgeWebLink>,
) {
    fixtures.head.set(person_id.into(), vec![Ok(Some(head(person_id, name)))]);
    let text = BridgePersonShownText { bio: None, links: Some(links), discogs_page: None };
    fixtures.shown_text.set((person_id.into(), "en-US".into()), vec![Ok(text)]);
    for per_row in 1..=12 {
        let listing = listing(sections.clone());
        let layout = BridgeAlbumLayout::Tiles { per_row };
        fixtures.listings.set((person_id.into(), layout), vec![Ok(listing)]);
    }
}

/// The key of the list of `section` on the page of [`PERSON`].
pub fn list_key(section: BridgePersonSectionKind) -> String {
    section_key(PERSON, section)
}

/// The key of the list of `section` on the page of `person_id`.
pub fn section_key(person_id: &str, section: BridgePersonSectionKind) -> String {
    bae_gpui_fake_core::section_key(person_id, &section)
}

/// The title of the work of [`work_pages`], and of its part.
pub const WORK: &str = "Work Title";
pub const PART: &str = "Movement One";

pub fn work_summary(id: &str, title: &str) -> BridgeWorkSummary {
    BridgeWorkSummary {
        work_id: id.into(),
        title: title.into(),
        composer_names: Some("Person Name".into()),
        representative_cover: None,
    }
}

/// The list of `count` works, each with a cover of its own when `covered`, of which a person's
/// page shows the first `shown`.
pub fn works(count: usize, shown: u64, covered: bool) -> BridgeListedRows {
    showing(numbered_works(0..count, covered), shown)
}

/// The list of `count` works with no covers, numbered from `first` on, all of which a person's
/// page shows.
pub fn works_from(first: usize, count: usize) -> BridgeListedRows {
    numbered_works(first..first + count, false)
}

/// The works of `list`, of which a person's page shows the first `shown`.
pub fn showing(list: BridgeListedRows, shown: u64) -> BridgeListedRows {
    let BridgeListedRows::Works { rows, .. } = list else {
        panic!("only a person's works say where their page ends them: {list:?}");
    };
    BridgeListedRows::Works { rows, shown }
}

/// The list of `works`, which the library holds, all of which a person's page shows.
pub fn credited_works(works: Vec<BridgePersonWork>) -> BridgeListedRows {
    let shown = works.len() as u64;
    let rows = works.into_iter().map(|work| BridgeListedWork::Credited { work }).collect();
    BridgeListedRows::Works { rows, shown }
}

fn numbered_works(numbers: std::ops::Range<usize>, covered: bool) -> BridgeListedRows {
    let works = numbers.map(|number| BridgePersonWork {
        id: number as i64,
        work: BridgeWorkSummary {
            representative_cover: covered.then(|| cover(number)),
            ..work_summary(&format!("work-{number}"), &format!("Work Title {number}"))
        },
        part: false,
        page_work_id: format!("work-{number}"),
    });
    credited_works(works.collect())
}

/// The cover of the work `number`.
pub fn cover(number: usize) -> BridgeImageRef {
    BridgeImageRef {
        id: format!("cover-{number}"),
        version: "1".into(),
        image_type: BridgeLibraryImageType::Cover,
    }
}

fn recording(number: usize) -> BridgeTrackRow {
    let track = BridgeListedTrack {
        track_id: format!("track-{number}"),
        display: BridgeTrackDisplay {
            title: format!("Track Title {number}"),
            artist_line: None,
            album_id: "album-1".into(),
            release_id: "release-1".into(),
            album_title: "Album Title".into(),
            cover_image: None,
        },
        duration_clock: BridgeDurationClock {
            negative: false,
            hours: None,
            minutes: 3,
            seconds: 0,
        },
        duration_ms: 180_000,
        rating: BridgeTrackRating::Hidden,
    };
    BridgeTrackRow { track, current: None }
}

/// The work, with a part, a release and two recordings, and the part, with none.
pub fn work_pages() -> Arc<[WorkPageValue]> {
    let release = BridgeWorkReleaseSummary {
        release_id: "release-1".into(),
        album_id: "album-1".into(),
        album_title: "Album Title".into(),
        name: BridgeReleaseName::Named { name: "Release Name".into() },
        media: Vec::new(),
        cover: None,
    };
    let work = WorkPageValue {
        work: work_summary("work-0", WORK),
        parts: vec![work_summary("work-part", PART)],
        releases: vec![release],
        tracks: vec![recording(1), recording(2)],
        sections: BridgeWorkSections { child_work_count: 1, release_count: 1, track_count: 2 },
    };
    let part = WorkPageValue {
        work: work_summary("work-part", PART),
        parts: Vec::new(),
        releases: Vec::new(),
        tracks: Vec::new(),
        sections: BridgeWorkSections { child_work_count: 0, release_count: 0, track_count: 0 },
    };
    [work, part].into()
}
