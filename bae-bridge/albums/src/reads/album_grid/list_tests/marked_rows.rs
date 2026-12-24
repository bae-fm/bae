//! Which row of an album grid window is each card asked about.

use super::*;
use crate::BridgeAlbumWindowRow;

/// The card of album `index`, in the artist `section_id`'s group when the grid
/// is grouped.
fn card(index: u32, section_id: Option<&str>) -> BridgeAlbumCard {
    BridgeAlbumCard { album_id: grouped_album(index), section_id: section_id.map(str::to_string) }
}

fn marked(card: BridgeAlbumCard, row: Option<u64>) -> BridgeAlbumMarkedRow {
    let row = row.map(|index| BridgeAlbumWindowRow { index, section_id: None });
    BridgeAlbumMarkedRow { card, row }
}

/// [`marked`] in the grid grouped by artist, whose row stands in `artist`'s
/// group.
fn marked_in(card: BridgeAlbumCard, index: u64, artist: &str) -> BridgeAlbumMarkedRow {
    let row = BridgeAlbumWindowRow { index, section_id: Some(artist.into()) };
    BridgeAlbumMarkedRow { card, row: Some(row) }
}

fn by_title() -> [BridgeSortCriterion; 1] {
    [BridgeSortCriterion {
        field: BridgeSortField::Title,
        direction: BridgeSortDirection::Ascending,
    }]
}

/// What the window of `window` under the title order says of `cards`.
async fn marked_rows(
    db: &Store,
    group_by_artist: bool,
    window: ListWindow,
    cards: Vec<BridgeAlbumCard>,
) -> Vec<BridgeAlbumMarkedRow> {
    subscribe_album_window(db, &by_title(), group_by_artist, window, cards)
        .next_inline()
        .await
        .expect("the query stays open")
        .result
        .unwrap()
        .marked_rows
}

/// A card's row is its place in the window, from the top or from a key.
#[tokio::test]
async fn a_window_marks_the_row_of_a_card() {
    let (db, _dir) = grouped_library().await;
    // Albums A to E: Album C is third.
    let c = card(2, None);
    assert_eq!(
        marked_rows(&db, false, top(10), vec![c.clone()]).await,
        [marked(c.clone(), Some(2))]
    );
    let second = key_of_row(&db, &by_title(), false, 1).await;
    assert_eq!(
        marked_rows(&db, false, from_key(second, 3), vec![c.clone()]).await,
        [marked(c, Some(1))]
    );
}

/// Grouped by artist, an album has a card under each of its artists, and the
/// window marks the one in the card's section.
#[tokio::test]
async fn a_grouped_window_marks_the_card_in_its_section() {
    let (db, _dir) = library_with_a_shared_album().await;
    let (under_b, under_a) = (card(5, Some(PERSON_B)), card(5, Some(PERSON_A)));
    assert_eq!(
        marked_rows(&db, true, top(10), vec![under_a.clone()]).await,
        [marked_in(under_a, 6, PERSON_A)]
    );
    assert_eq!(
        marked_rows(&db, true, top(10), vec![under_b.clone()]).await,
        [marked_in(under_b.clone(), 3, PERSON_B)]
    );
    let second = key_of_row(&db, &by_title(), true, 1).await;
    assert_eq!(
        marked_rows(&db, true, from_key(second, 3), vec![under_b.clone()]).await,
        [marked_in(under_b, 2, PERSON_B)]
    );
}

/// A card with no section, or with one whose group lacks the album, is the
/// album's first card, as core's place of it is.
#[tokio::test]
async fn a_grouped_window_marks_the_first_card_without_the_cards_section() {
    let (db, _dir) = library_with_a_shared_album().await;
    let (no_section, elsewhere) = (card(5, None), card(5, Some(PERSON_C)));
    assert_eq!(
        marked_rows(&db, true, top(10), vec![no_section.clone()]).await,
        [marked_in(no_section, 3, PERSON_B)]
    );
    assert_eq!(
        marked_rows(&db, true, top(10), vec![elsewhere.clone()]).await,
        [marked_in(elsewhere, 3, PERSON_B)]
    );
}

/// The flat grid has one card of each album, whichever section is asked.
#[tokio::test]
async fn a_flat_window_marks_the_albums_card_for_any_section() {
    let (db, _dir) = grouped_library().await;
    let c = card(2, Some(PERSON_A));
    assert_eq!(marked_rows(&db, false, top(10), vec![c.clone()]).await, [marked(c, Some(2))]);
}

/// Two cards that the grid has as one each say its row.
#[tokio::test]
async fn cards_that_are_one_row_each_say_it() {
    let (db, _dir) = library_with_a_shared_album().await;
    let (no_section, under_b) = (card(5, None), card(5, Some(PERSON_B)));
    assert_eq!(
        marked_rows(&db, true, top(10), vec![no_section.clone(), under_b.clone()]).await,
        [marked_in(no_section, 3, PERSON_B), marked_in(under_b, 3, PERSON_B)]
    );
}

/// The grouped library with Album F, which artists A and B share: its rows are
/// E, then B's B, D and F, then A's A, C and F.
async fn library_with_a_shared_album() -> (Store, bae_util::test_files::TestFolder) {
    let (db, dir) = grouped_library().await;
    RecordsFixture::new()
        .album(&grouped_album(5), "Album F", None, &[PERSON_A, PERSON_B])
        .release(&grouped_album(5), &grouped_release(5))
        .write(&test_records(&db))
        .await;
    (db, dir)
}

#[tokio::test]
async fn a_card_outside_the_window_has_no_row() {
    let (db, _dir) = grouped_library().await;
    let d = card(3, None);
    assert_eq!(marked_rows(&db, false, top(2), vec![d.clone()]).await, [marked(d, None)]);
}

/// Each card has its own entry, in the order asked, a card asked about twice
/// included.
#[tokio::test]
async fn the_cards_keep_the_order_they_were_asked_in() {
    let (db, _dir) = grouped_library().await;
    let (a, d) = (card(0, None), card(3, None));
    assert_eq!(
        marked_rows(&db, false, top(10), vec![d.clone(), a.clone(), d.clone()]).await,
        [marked(d.clone(), Some(3)), marked(a, Some(0)), marked(d, Some(3))]
    );
}

#[tokio::test]
async fn a_window_asked_about_no_card_marks_none() {
    let (db, _dir) = grouped_library().await;
    assert_eq!(marked_rows(&db, false, top(10), Vec::new()).await, []);
}

/// A new set of cards runs the same query again, whether or not its rows
/// change what it marks.
#[tokio::test]
async fn new_cards_alone_rerun_the_window() {
    let (db, _dir) = grouped_library().await;
    let mut live = subscribe_album_window(&db, &by_title(), false, top(2), Vec::new());
    let requests = live.requests();
    let first = live.next_inline().await.expect("the query stays open").result.unwrap();

    // Album D is past the first two rows, so asking about it reads the rows as
    // they were.
    let d = card(3, None);
    requests.set(MarkedWindow { window: top(2), marks: vec![d.clone()] }).unwrap();
    let outside = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(outside.marked_rows, [marked(d, None)]);
    assert_eq!(outside.read, first.read);

    let b = card(1, None);
    requests.set(MarkedWindow { window: top(2), marks: vec![b.clone()] }).unwrap();
    let inside = live.next_inline().await.expect("the query stays open").result.unwrap();
    assert_eq!(inside.marked_rows, [marked(b, Some(1))]);
    assert_eq!(inside.read, first.read);
}
