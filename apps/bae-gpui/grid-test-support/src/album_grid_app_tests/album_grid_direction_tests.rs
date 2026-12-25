//! The grid's cards and open album and the heading start at the side where the language's lines
//! start, and the scroll bar is at the other side.

use bae_gpui_app_host::component_window::ComponentWindow;
use bae_gpui_bae_kit::{text_direction::TextDirection, theme::ThemeSpace};
use bae_gpui_bae_kit_views::shot_elements::Role;
use bae_gpui_work_budgets::WorkBudget;
use gpui::{px, Bounds, Pixels, TestAppContext, TextAlign};

use crate::{
    grid_fixture::{bounds, opening_budget, Albums, GridFixture},
    library_heading_row_tests::CollapsedHeading,
};

const FIRST: &str = "album-card-album-1-";
const SECOND: &str = "album-card-album-2-";

async fn grid_in(language: &str) -> GridFixture {
    grid_of_in(6, language).await
}

async fn grid_of_in(albums: usize, language: &str) -> GridFixture {
    let mut fixture = GridFixture::open(Albums::flat(albums)).await;
    fixture.read_in(language);
    fixture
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
async fn the_first_card_is_at_the_right(_cx: &mut TestAppContext) {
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
    fixture.window.activate_accessibility();
    for id in order {
        fixture.within(WorkBudget::discrete("Tab to the next control"), GridFixture::tab);
        assert_eq!(fixture.focused(&order), id);
    }
    fixture.finish();
}

#[gpui::test]
async fn a_cards_words_start_at_the_right(_cx: &mut TestAppContext) {
    let mut fixture = grid_in("he").await;
    assert_eq!(first_cards_alignments(&mut fixture), aligned(TextAlign::Right));
    fixture.finish();
}

#[gpui::test]
async fn the_options_button_is_at_the_covers_left(_cx: &mut TestAppContext) {
    let mut fixture = grid_in("he").await;
    let card = bounds(&mut fixture, FIRST);
    let options = bounds(&mut fixture, "album-card-options-album-1-");
    assert_eq!(options.left() - card.left(), ThemeSpace::COMPACT * 2.);
    fixture.finish();
}

mod a_click_selects_the_card_under_it {
    use super::*;

    #[gpui::test]
    async fn in_hebrew(_cx: &mut TestAppContext) {
        let mut fixture = grid_in("he").await;
        fixture.within(opening_budget("Press a card"), |fixture| fixture.click(FIRST));
        fixture.assert_shows_open(&[FIRST]);
        fixture.finish();
    }

    #[gpui::test]
    async fn after_a_scroll_in_hebrew(_cx: &mut TestAppContext) {
        let mut fixture = grid_of_in(40, "he").await;
        fixture.scroll_to_the_middle();
        let row = fixture.rows()[0].clone();
        let rightmost = *row.last().expect("a row has cards");
        let listed = fixture.card_ids.iter().find(|id| row.contains(id));
        assert_eq!(listed, Some(&rightmost));
        fixture.within(opening_budget("Press a card"), |fixture| fixture.click(rightmost));
        fixture.assert_shows_open(&[rightmost]);
        fixture.finish();
    }
}

#[gpui::test]
async fn a_detail_opens_under_its_row(_cx: &mut TestAppContext) {
    let mut fixture = grid_in("he").await;
    fixture.within(opening_budget("Press a card"), |fixture| fixture.click(FIRST));
    let (card, detail) = (bounds(&mut fixture, FIRST), bounds(&mut fixture, "album-detail"));
    assert!((detail.right() - card.right()).abs() <= px(1.), "{detail:?} is not under {card:?}");
    assert!(detail.top() >= card.bottom(), "{detail:?} is not below {card:?}");
    fixture.finish();
}

#[gpui::test]
async fn a_screen_reader_reads_each_row_from_the_right_in_hebrew(_cx: &mut TestAppContext) {
    let mut fixture = grid_in("he").await;
    let rows = fixture.rows();
    let listed = fixture.card_ids[..rows[0].len() + rows[1].len()].to_vec();
    assert_eq!(fixture.read_order(&listed), listed);
    assert_eq!(rows[0].last(), Some(&listed[0]));
    assert_eq!(rows[1].last(), Some(&listed[rows[0].len()]));
    fixture.finish();
}

#[gpui::test]
async fn the_scroll_bars_thumb_is_at_the_left_in_hebrew(_cx: &mut TestAppContext) {
    let mut fixture = grid_of_in(40, "he").await;
    fixture.point_at("grid-view");
    let (grid, thumb) =
        (bounds(&mut fixture, "grid-view"), bounds(&mut fixture, "album-grid-thumb"));
    assert_eq!(thumb.left() - grid.left(), ThemeSpace::LINE);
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

mod the_headings_name_is_at_the_right {
    use super::*;

    #[gpui::test]
    async fn the_name_in_hebrew(_cx: &mut TestAppContext) {
        let mut fixture = grid_in("he").await;
        fixture.stand_in_main_window();
        let (card, name) =
            (bounds(&mut fixture, FIRST), bounds(&mut fixture, "library-view-title"));
        let gap = card.right() - ThemeSpace::COMPACT - name.right();
        assert!(gap.abs() <= px(2.), "the name is at {name:?}, the first column at {card:?}");
        fixture.finish();
    }

    #[gpui::test]
    async fn its_controls_at_the_left_in_hebrew(_cx: &mut TestAppContext) {
        let [heading, name, controls] = heading_places(TextDirection::RightToLeft).await;
        let inset = ThemeSpace::EDGE + ThemeSpace::COMPACT;
        assert_eq!(
            (heading.right() - name.right(), controls.left() - heading.left()),
            (inset, inset)
        );
    }

    #[gpui::test]
    async fn its_controls_at_the_right_in_english(_cx: &mut TestAppContext) {
        let [heading, name, controls] = heading_places(TextDirection::LeftToRight).await;
        let inset = ThemeSpace::EDGE + ThemeSpace::COMPACT;
        assert_eq!(
            (name.left() - heading.left(), heading.right() - controls.right()),
            (inset, inset)
        );
    }
}
