//! The grid's cards and the heading's controls start at the side where the language's lines
//! start.

use bae_gpui_app_host::component_window::ComponentWindow;
use bae_gpui_bae_kit::{text_direction::TextDirection, theme::ThemeSpace};
use bae_gpui_bae_kit_views::shot_elements::Role;
use gpui::{Bounds, Pixels, TestAppContext, TextAlign};

use crate::{
    grid_fixture::{opening_budget, Albums, GridFixture},
    library_heading_row_tests::CollapsedHeading,
};

const FIRST: &str = "album-card-album-1-";
const SECOND: &str = "album-card-album-2-";

async fn grid_in(language: &str) -> GridFixture {
    let mut fixture = GridFixture::open(Albums::flat(6)).await;
    fixture.read_in(language);
    fixture
}

fn bounds(fixture: &mut GridFixture, id: &'static str) -> Bounds<Pixels> {
    fixture.bounds(id).unwrap_or_else(|| panic!("the window draws no {id}"))
}

/// The alignment of each line of words painted on the first card.
fn first_cards_alignments(fixture: &mut GridFixture) -> Vec<(String, TextAlign)> {
    let card = bounds(fixture, FIRST);
    let painted = fixture.window.painted_semantics().into_iter();
    painted
        .filter(|(semantics, line)| semantics.role == Role::Text && card.contains(&line.origin))
        .map(|(semantics, _)| {
            let style = semantics.text.expect("a painted line has a text style");
            (semantics.label.expect("a painted line has words"), style.text_align)
        })
        .collect()
}

fn aligned(align: TextAlign) -> [(String, TextAlign); 3] {
    ["Album 1", "Mara Quill", "1990"].map(|words| (words.to_string(), align))
}

#[gpui::test]
async fn the_cards_start_at_the_left_in_english(_cx: &mut TestAppContext) {
    let mut fixture = grid_in("en").await;
    let (first, second) = (bounds(&mut fixture, FIRST), bounds(&mut fixture, SECOND));
    assert!(first.right() <= second.left(), "{first:?} is not left of {second:?}");
    assert_eq!(first_cards_alignments(&mut fixture), aligned(TextAlign::Left));
    let options = bounds(&mut fixture, "album-card-options-album-1-");
    assert_eq!(first.right() - options.right(), ThemeSpace::COMPACT * 2.);
    fixture.finish();
}

#[gpui::test]
async fn the_first_card_is_at_the_right_in_hebrew(_cx: &mut TestAppContext) {
    let mut fixture = grid_in("he").await;
    let (first, second) = (bounds(&mut fixture, FIRST), bounds(&mut fixture, SECOND));
    assert_eq!(first.top(), second.top());
    assert!(second.right() <= first.left(), "{first:?} is not right of {second:?}");
    fixture.finish();
}

#[gpui::test]
async fn tab_goes_from_the_first_card_to_the_next_in_hebrew(_cx: &mut TestAppContext) {
    let mut fixture = grid_in("he").await;
    let order = [FIRST, "album-card-options-album-1-", SECOND];
    for id in order {
        assert_eq!(fixture.focus_next(&order), id);
    }
    fixture.finish();
}

#[gpui::test]
async fn a_cards_words_start_at_the_right_in_hebrew(_cx: &mut TestAppContext) {
    let mut fixture = grid_in("he").await;
    assert_eq!(first_cards_alignments(&mut fixture), aligned(TextAlign::Right));
    fixture.finish();
}

#[gpui::test]
async fn a_cards_options_are_at_the_covers_left_in_hebrew(_cx: &mut TestAppContext) {
    let mut fixture = grid_in("he").await;
    let card = bounds(&mut fixture, FIRST);
    let options = bounds(&mut fixture, "album-card-options-album-1-");
    assert_eq!(options.left() - card.left(), ThemeSpace::COMPACT * 2.);
    fixture.finish();
}

#[gpui::test]
async fn a_click_selects_the_card_under_it_in_hebrew(_cx: &mut TestAppContext) {
    let mut fixture = grid_in("he").await;
    fixture.within(opening_budget("Press a card"), |fixture| fixture.click(FIRST));
    assert_eq!(fixture.open_album().as_deref(), Some("album-1"));
    fixture.finish();
}

/// Where the heading, the view's name and its controls are, in `direction`.
async fn heading_places(direction: TextDirection) -> [Bounds<Pixels>; 3] {
    let mut test = ComponentWindow::open(move |_, cx| {
        cx.set_layout_direction(direction.layout_direction());
        CollapsedHeading { focus: cx.focus_handle() }
    })
    .await;
    let places = ["heading", "view", "heading-controls"]
        .map(|id| test.input.visual.debug_bounds(id).expect("the window draws the heading"));
    test.finish();
    places
}

#[gpui::test]
async fn the_headings_controls_are_at_the_right_in_english(_cx: &mut TestAppContext) {
    let [heading, name, controls] = heading_places(TextDirection::LeftToRight).await;
    let inset = ThemeSpace::EDGE + ThemeSpace::COMPACT;
    assert_eq!((name.left() - heading.left(), heading.right() - controls.right()), (inset, inset));
}

#[gpui::test]
async fn the_headings_controls_are_at_the_left_in_hebrew(_cx: &mut TestAppContext) {
    let [heading, name, controls] = heading_places(TextDirection::RightToLeft).await;
    let inset = ThemeSpace::EDGE + ThemeSpace::COMPACT;
    assert_eq!((heading.right() - name.right(), controls.left() - heading.left()), (inset, inset));
}
