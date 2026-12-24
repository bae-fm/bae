use std::{sync::Arc, time::Duration};

use bae_gpui_bae_kit::{
    BridgeCreditLine, BridgeCreditsSection, BridgeDetailsWork, BridgeDurationClock, BridgeLinkSite,
    BridgeListedTrack, BridgePeopleListRows, BridgePersonSectionKind, BridgePersonWork,
    BridgeReleaseName, BridgeTrackCredits, BridgeTrackDisplay, BridgeTrackRating, BridgeTrackRow,
    BridgeWebLink, BridgeWorkReleaseSummary, BridgeWorkSections, BridgeWorkSummary,
    BridgeWorksHeading,
};
use bae_gpui_bae_kit_services::WorkPageValue;
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_work_budgets::{work_back, work_credits, work_open};
use gpui::{point, px, Modifiers, MouseButton, TestAppContext};

use super::person_stage::{fixtures, list_key, section, Credits, PersonStage};

const WORK: &str = "Work Title";
const PART: &str = "Movement One";

fn summary(id: &str, title: &str) -> BridgeWorkSummary {
    BridgeWorkSummary {
        work_id: id.into(),
        title: title.into(),
        composer_names: Some("Person Name".into()),
        representative_cover: None,
    }
}

fn recording(number: usize) -> BridgeTrackRow {
    let track = BridgeListedTrack {
        track_id: format!("track-{number}"),
        display: BridgeTrackDisplay {
            title: format!("Track Title {number}"),
            artist_line: BridgeCreditLine { names: Vec::new() },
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
pub(super) fn pages() -> Arc<[WorkPageValue]> {
    let release = BridgeWorkReleaseSummary {
        release_id: "release-1".into(),
        album_id: "album-1".into(),
        album_title: "Album Title".into(),
        name: BridgeReleaseName::Named { name: "Release Name".into() },
        media: Vec::new(),
        cover: None,
    };
    let work = WorkPageValue {
        work: summary("work-0", WORK),
        parts: vec![summary("work-part", PART)],
        releases: vec![release],
        tracks: vec![recording(1), recording(2)],
        sections: BridgeWorkSections { child_work_count: 1, release_count: 1, track_count: 2 },
    };
    let part = WorkPageValue {
        work: summary("work-part", PART),
        parts: Vec::new(),
        releases: Vec::new(),
        tracks: Vec::new(),
        sections: BridgeWorkSections { child_work_count: 0, release_count: 0, track_count: 0 },
    };
    [work, part].into()
}

/// The page of a composer whose works list the work and its part.
fn composer_stage(credits: Credits, cx: &mut TestAppContext) -> PersonStage {
    linked_composer_stage(Vec::new(), credits, cx)
}

/// [`composer_stage`], with `links` beside the composer's works.
fn linked_composer_stage(
    links: Vec<BridgeWebLink>,
    credits: Credits,
    cx: &mut TestAppContext,
) -> PersonStage {
    let kind = BridgePersonSectionKind::Works;
    let mut fixtures = fixtures(vec![section(kind.clone(), 2, 2)], links);
    let row = |id, work_id: &str, title, part| BridgePersonWork {
        id,
        work: summary(work_id, title),
        part,
        page_work_id: "work-0".into(),
    };
    let rows = vec![row(0, "work-0", WORK, false), row(1, "work-part", PART, true)];
    fixtures.lists.set(list_key(kind), vec![Ok(BridgePeopleListRows::PersonWorks { rows })]);
    fixtures.works = Some(pages());
    PersonStage::open_with_works(fixtures, credits, cx)
}

/// The page of the work, opened from its composer's page.
fn work_stage(credits: Credits, cx: &mut TestAppContext) -> PersonStage {
    let mut stage = composer_stage(credits, cx);
    stage.press(Role::Text, WORK, cx);
    stage
}

/// A link the browser does not open while a work's page covers the person's says so in the
/// window's alert, and under the link once the person's page is back.
#[gpui::test]
fn a_link_that_fails_under_a_works_page_says_so(cx: &mut TestAppContext) {
    let link = BridgeWebLink {
        url: "https://example.invalid/article".into(),
        site: BridgeLinkSite::Wikipedia,
        opens_at_once: true,
    };
    let mut stage = linked_composer_stage(vec![link], Credits::default(), cx);
    let start = Duration::from_secs(1);
    stage.takes.set(start);
    stage.refuses.set(true);
    stage.press(Role::Link, "Wikipedia", cx);
    stage.press(Role::Text, WORK, cx);
    cx.executor().advance_clock(start);
    stage.settle(cx);
    assert_eq!(stage.take_error().as_deref(), Some("Could not open the link."));
    stage.window.click("library-back");
    stage.settle(cx);
    assert_eq!(paints(&mut stage, "Could not open the link."), 1, "{:?}", stage.words());
    stage.close();
}

fn paints(stage: &mut PersonStage, word: &str) -> usize {
    stage.words().iter().filter(|painted| *painted == word).count()
}

/// The ids of the works whose heads were read, in order.
fn work_heads(stage: &PersonStage) -> Vec<String> {
    stage.calls("subscribe_work_head.set_id")
}

#[gpui::test]
fn work_on_the_composer_page_opens_its_page(cx: &mut TestAppContext) {
    let mut stage = composer_stage(Credits::default(), cx);
    stage.click_within(Role::Text, WORK, work_open("work-open-from-composer"), cx);
    for word in [WORK, PART, "Album Title", "Track Title 1"] {
        assert!(paints(&mut stage, word) > 0, "{word} is not in {:?}", stage.words());
    }
    stage.control(Role::Button, "Back to Person Name");
    assert_eq!(work_heads(&stage), ["work-0"]);
    stage.close();
}

#[gpui::test]
fn part_on_the_composer_page_opens_its_works_page(cx: &mut TestAppContext) {
    let mut stage = composer_stage(Credits::default(), cx);
    stage.click_within(Role::Text, PART, work_open("work-open-from-composer-part"), cx);
    for word in [WORK, PART, "Track Title 1"] {
        assert!(paints(&mut stage, word) > 0, "{word} is not in {:?}", stage.words());
    }
    stage.control(Role::Button, "Back to Person Name");
    assert_eq!(work_heads(&stage), ["work-0"]);
    stage.close();
}

#[gpui::test]
fn part_on_the_works_page_opens_its_page(cx: &mut TestAppContext) {
    let mut stage = work_stage(Credits::default(), cx);
    stage.click_within(Role::Text, PART, work_open("work-open-part"), cx);
    assert!(paints(&mut stage, PART) > 0, "{:?}", stage.words());
    assert_eq!(paints(&mut stage, "Track Title 1"), 0, "{:?}", stage.words());
    // Back over the part's page reads the title of the work it returns to.
    stage.control(Role::Button, "Back to Work Title");
    assert_eq!(work_heads(&stage), ["work-0", "work-part", "work-0"]);
    stage.close();
}

#[gpui::test]
fn credits_in_a_recordings_menu_opens_the_credits(cx: &mut TestAppContext) {
    let work = BridgeDetailsWork {
        work_id: "work-0".into(),
        title: WORK.into(),
        depth: 0,
        page_work_id: "work-0".into(),
        composers: None,
        tracks: None,
    };
    let credits = BridgeTrackCredits {
        track_id: "track-1".into(),
        title: "Track Title 1".into(),
        position_text: "1".into(),
        sections: vec![BridgeCreditsSection::Works {
            heading: BridgeWorksHeading::Work,
            works: vec![work],
        }],
    };
    let mut answers = Credits::default();
    answers.set("track-1".into(), vec![Ok(Some(credits))]);
    let mut stage = work_stage(answers, cx);
    let titles = paints(&mut stage, WORK);
    let row =
        stage.window.visual.debug_bounds("page-track-track-1").expect("the recording is drawn");
    let at = row.origin + point(px(10.), px(10.));
    stage.window.visual.simulate_mouse_down(at, MouseButton::Right, Modifiers::none());
    stage.window.visual.simulate_mouse_up(at, MouseButton::Right, Modifiers::none());
    stage.settle(cx);
    stage.work.take();
    // Play, Play next, Add to queue, a divider, Credits.
    stage.window.click("menu-line-4");
    stage.settle(cx);
    work_credits().check(&stage.work.take()).unwrap();
    assert_eq!(stage.calls("subscribe_track_credits.set_id"), [r#""track-1""#]);
    assert_eq!(paints(&mut stage, WORK), titles + 1, "{:?}", stage.words());
    stage.close();
}

#[gpui::test]
fn back_shows_the_page_the_work_was_opened_from(cx: &mut TestAppContext) {
    let mut stage = work_stage(Credits::default(), cx);
    let calls = stage.browse.line.calls().len();
    stage.work.take();
    stage.window.click("library-back");
    stage.settle(cx);
    work_back().check(&stage.work.take()).unwrap();
    // Back ends the read of its title and the work's reads, and starts none: the page it
    // returns to kept its own, and has no Back to title.
    let made = stage.browse.line.calls().split_off(calls);
    let made = made.into_iter().map(|call| call.name.to_string()).collect::<Vec<_>>();
    let ended = [
        "subscribe_person_head.cancel",
        "subscribe_work_head.cancel",
        "subscribe_work_parts.cancel",
        "subscribe_work_releases.cancel",
        "subscribe_work_tracks.cancel",
        "subscribe_work_sections.cancel",
    ];
    assert_eq!(made, ended);
    assert!(paints(&mut stage, WORK) > 0, "{:?}", stage.words());
    assert!(paints(&mut stage, PART) > 0, "{:?}", stage.words());
    assert_eq!(paints(&mut stage, "Track Title 1"), 0, "{:?}", stage.words());
    stage.close();
}
