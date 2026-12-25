use bae_gpui_bae_kit::text_direction::TextDirection;

use super::{DirectedText, LetterOrder};

/// The offset at each edge of the row from left to right, counted in characters, for a text
/// whose letters are each one character.
fn edges(text: &str) -> Vec<usize> {
    let order = LetterOrder::line(text, 0, TextDirection::of_line(text));
    let mut edges = vec![None; order.letters().len() + 1];
    for (at, _) in text.char_indices().chain([(text.len(), ' ')]) {
        let edge = &mut edges[order.edge_of(at)];
        *edge = Some(text[..at].chars().count());
    }
    edges.into_iter().map(|offset| offset.expect("each edge has an offset")).collect()
}

#[test]
fn a_number_in_a_hebrew_line_reads_from_left_to_right() {
    let text = "אב 12 גד";
    let order = LetterOrder::line(text, 0, TextDirection::of_line(text));
    let shown = order.letters().iter().map(|letter| &text[letter.bytes.clone()]);
    assert_eq!(shown.collect::<String>(), "דג 12 בא");
    assert_eq!(edges(text), [8, 7, 6, 5, 4, 3, 2, 1, 0]);
}

#[test]
fn a_hebrew_letter_and_its_vowel_point_are_one_letter() {
    let text = "ש\u{5B8}ל";
    let order = LetterOrder::line(text, 0, TextDirection::of_line(text));
    let shown = order.letters().iter().map(|letter| letter.bytes.clone()).collect::<Vec<_>>();
    assert_eq!(shown, [4..6, 0..4]);
    assert_eq!(order.edge_of(0), 2);
    assert_eq!(order.edge_of(4), 1);
    assert_eq!(order.edge_of(6), 0);
}

#[test]
fn a_text_without_right_to_left_letters_shows_in_its_own_order() {
    let directed = DirectedText::new("Lamp 12.", TextDirection::of_line("Lamp 12."));
    assert_eq!((directed.text.as_str(), directed.skip), ("Lamp 12.", 0));
    assert_eq!(edges("Lamp 12."), (0..=8).collect::<Vec<_>>());
    assert_eq!(TextDirection::of_line("12."), TextDirection::LeftToRight);
}
