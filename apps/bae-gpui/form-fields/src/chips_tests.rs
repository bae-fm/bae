use gpui::ClipboardItem;

use super::{chip_char, copied, encode, pasted, pieces, readable, ChipValue, FieldPiece};

fn values() -> [ChipValue; 2] {
    [
        ChipValue { kind: "artist", name: "Artist".into() },
        ChipValue { kind: "title", name: "Title".into() },
    ]
}

fn text_with_chips() -> String {
    encode(&[FieldPiece::Chip(1), FieldPiece::Text(" by ".into()), FieldPiece::Chip(0)])
}

#[test]
fn a_fields_text_holds_its_pieces_with_one_character_for_each_chip() {
    let text = text_with_chips();
    assert_eq!(text.chars().count(), 6);
    assert_eq!(
        pieces(&text),
        [FieldPiece::Chip(1), FieldPiece::Text(" by ".into()), FieldPiece::Chip(0)]
    );
    assert_eq!(readable(&text, &values()), "Title by Artist");
}

#[test]
fn one_copied_chip_pastes_as_that_chip() {
    let item = copied(&chip_char(1).to_string(), &values());
    assert_eq!(item.text().as_deref(), Some("Title"));
    assert_eq!(pasted(&item, &values()), Some(chip_char(1).to_string()));
}

#[test]
fn a_field_that_does_not_know_a_copied_chip_pastes_its_name() {
    let item = copied(&chip_char(1).to_string(), &values());
    let known = [ChipValue { kind: "artist", name: "Artist".into() }];
    assert_eq!(pasted(&item, &known), Some("Title".into()));
}

#[test]
fn a_selection_of_chips_and_text_copies_as_plain_text() {
    let item = copied(&text_with_chips(), &values());
    assert_eq!(item.text().as_deref(), Some("Title by Artist"));
    assert!(item.metadata().is_none());
}

#[test]
fn a_copy_with_other_metadata_pastes_as_plain_text() {
    let item = ClipboardItem::new_string_with_json_metadata("Title".into(), ("file-name-token", 1));
    assert_eq!(pasted(&item, &values()), Some("Title".into()));
}

#[test]
fn pasted_text_holds_no_character_that_stands_for_a_chip() {
    let item = ClipboardItem::new_string(format!("a{}b", chip_char(0)));
    assert_eq!(pasted(&item, &values()), Some("ab".into()));
}
