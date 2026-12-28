//! Where a track's Credits and the works of the Details sheet put their words in
//! languages that read from right to left, and in English.

use std::rc::Rc;

use bae_gpui_album_tracks::{GpuiCreditSection, GpuiTrackCreditsFace};
use bae_gpui_bae_kit::{
    theme::ThemeSpace, BridgeCreditsSection, BridgeDetailsWork, BridgeNameLink, BridgePeopleLine,
    BridgePersonLink, BridgeTrackCredits, BridgeWorkPage, BridgeWorksHeading,
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_work_budgets::release_details_open;
use gpui::{
    div, px, Bounds, Context, IntoElement, LayoutDirection, ParentElement, Pixels, Render, Styled,
    TestAppContext, Window,
};

use super::stage::{answering, Album, Stage};
use crate::{
    component_window::ComponentWindow, release_details_fixtures::details, stage,
    test_strings::strings_in, track_actions::credits,
};

/// The width of the popover's content.
const WIDTH: Pixels = px(420.);
/// The width of the column of names and works' titles.
const NAME_COLUMN: Pixels = px(190.);

/// The section of a work with one part, the work by one composer.
fn works_with_a_part() -> BridgeCreditsSection {
    let work = |depth, composers| BridgeDetailsWork {
        work_id: format!("work-{depth}"),
        title: format!("Work Title {depth}"),
        depth,
        page: BridgeWorkPage::Held { work_id: format!("work-{depth}") },
        composers,
        tracks: None,
    };
    let composer = BridgeNameLink {
        name: "Abcd Efgh".into(),
        link: BridgePersonLink::Artist { id: "composer".into() },
        picture: None,
    };
    BridgeCreditsSection::Works {
        heading: BridgeWorksHeading::Work,
        works: vec![work(0, Some(BridgePeopleLine { people: vec![composer] })), work(1, None)],
    }
}

/// A work with one part, over one musician.
fn with_a_part() -> BridgeTrackCredits {
    let mut credits = credits(1, "Juno Vale");
    credits.sections.insert(0, works_with_a_part());
    credits
}

struct Face {
    credits: BridgeTrackCredits,
    language: &'static str,
}

impl Render for Face {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let face = GpuiTrackCreditsFace {
            credits: &self.credits,
            open_link: Rc::new(|_, _, _| {}),
            open_work: Rc::new(|_, _, _| {}),
            theme: stage::theme(),
        };
        let content = div().w(WIDTH).child(face.element(&strings_in(self.language), window, cx));
        // The content stands at the window's left edge, so the places count from 0.
        div().size_full().flex().layout_direction(LayoutDirection::LeftToRight).child(content)
    }
}

/// The boxes of what the popover's content shows.
struct Places {
    title: Bounds<Pixels>,
    number: Bounds<Pixels>,
    headings: [Bounds<Pixels>; 2],
    work: Bounds<Pixels>,
    composer: Bounds<Pixels>,
    part: Bounds<Pixels>,
    name: Bounds<Pixels>,
    role: Bounds<Pixels>,
}

async fn places(language: &'static str) -> Places {
    let mut window = ComponentWindow::open(move |_, cx| {
        strings_in(language).set_layout_direction(cx);
        Face { credits: with_a_part(), language }
    })
    .await;
    let texts = window.input.painted_texts();
    let painted = |words: &str| {
        let text = texts.iter().find(|(text, _)| text == words);
        text.unwrap_or_else(|| panic!("{words} is not in {texts:?}")).1
    };
    let strings = strings_in(language);
    let headings = with_a_part()
        .sections
        .iter()
        .map(|section| painted(&GpuiCreditSection::heading(section, &strings)))
        .collect::<Vec<_>>();
    let title = painted("Track Title 1");
    let role = painted("Piano");
    // The number is the line painted after the title.
    let number = texts[1].1;
    let mut link = |id: &'static str| {
        let bounds = window.input.visual.debug_bounds(id);
        bounds.unwrap_or_else(|| panic!("the window draws no {id}"))
    };
    let places = Places {
        title,
        number,
        headings: headings.try_into().expect("the credits have two sections"),
        work: link("track-credits-work-0"),
        composer: link("track-credit-0-0-0"),
        part: link("track-credits-work-1"),
        name: link("track-credit-1-0-0"),
        role,
    };
    window.input.visual.update(|window, _| window.remove_window());
    places
}

/// The head, the headings and the names start at the right, a part stands in from
/// there, and each role starts next to the names' column, on its left.
async fn assert_starts_at_the_right(language: &'static str) {
    let places = places(language).await;
    let [works, musicians] = places.headings;
    for start in [places.title, places.number, works, musicians, places.work, places.name] {
        assert_eq!(start.right(), WIDTH, "{language}");
    }
    assert_eq!(places.part.right(), WIDTH - ThemeSpace::EDGE, "{language}");
    let role_column_right = WIDTH - NAME_COLUMN - ThemeSpace::GROUP;
    assert_eq!(places.role.right(), role_column_right, "{language}");
    assert_eq!(places.composer.right(), role_column_right, "{language}");
}

#[gpui::test]
async fn hebrew_credits_start_at_the_right(_cx: &mut TestAppContext) {
    assert_starts_at_the_right("he").await;
}

#[gpui::test]
async fn arabic_credits_start_at_the_right(_cx: &mut TestAppContext) {
    assert_starts_at_the_right("ar").await;
}

#[gpui::test]
async fn english_credits_start_at_the_left(_cx: &mut TestAppContext) {
    let places = places("en-US").await;
    let [works, musicians] = places.headings;
    for start in [places.title, places.number, works, musicians, places.work, places.name] {
        assert_eq!(start.left(), px(0.));
    }
    assert_eq!(places.part.left(), ThemeSpace::EDGE);
    let role_column_left = NAME_COLUMN + ThemeSpace::GROUP;
    assert_eq!(places.role.left(), role_column_left);
    assert_eq!(places.composer.left(), role_column_left);
}

/// The boxes of the Details sheet's heading over the works, of the work's title
/// and of its part's. The heading starts where its section's rows do.
async fn details_places(language: &'static str) -> [Bounds<Pixels>; 3] {
    let mut release = details("Low Tide Hours", "Juno Vale");
    release.credit_sections[1] = works_with_a_part();
    let album = Album { language, ..Album::default() };
    let answers = answering("release-1", vec![Some(release)]);
    let mut stage = Stage::open(album, "release-1", answers).await;
    stage.window.counted(release_details_open("Open Details"), |window| {
        window.click("album-header-details")
    });
    let words = GpuiCreditSection::heading(&works_with_a_part(), &strings_in(language));
    let texts = stage.window.input.painted_texts();
    let heading = texts.iter().find(|(text, _)| *text == words.as_ref());
    let heading = heading.unwrap_or_else(|| panic!("{words} is not in {texts:?}")).1;
    let [work, part] = ["details-work-1-0", "details-work-1-1"].map(|id| {
        let bounds = stage.window.input.visual.debug_bounds(id);
        bounds.unwrap_or_else(|| panic!("the window draws no {id}"))
    });
    stage.finish();
    [heading, work, part]
}

/// The work's title starts at the right edge of its column, and its part's
/// stands in from there.
async fn assert_details_works_start_at_the_right(language: &'static str) {
    let [heading, work, part] = details_places(language).await;
    assert_eq!(work.right(), heading.right(), "{language}");
    assert_eq!(part.right(), heading.right() - ThemeSpace::EDGE, "{language}");
}

#[gpui::test]
async fn hebrew_details_start_works_at_the_right(_cx: &mut TestAppContext) {
    assert_details_works_start_at_the_right("he").await;
}

#[gpui::test]
async fn arabic_details_start_works_at_the_right(_cx: &mut TestAppContext) {
    assert_details_works_start_at_the_right("ar").await;
}

#[gpui::test]
async fn english_details_start_works_at_the_left(_cx: &mut TestAppContext) {
    let [heading, work, part] = details_places("en-US").await;
    assert_eq!(work.left(), heading.left());
    assert_eq!(part.left(), heading.left() + ThemeSpace::EDGE);
}
