//! Values that a field draws as chips among its typed text. Each chip is one position of the
//! field's text: a Unicode noncharacter, which stands for no typed or pasted character.

use gpui::{ClipboardItem, SharedString};
use serde::{Deserialize, Serialize};

/// A value that a field with chips knows.
#[derive(Clone)]
pub struct ChipValue {
    /// Names the value on the clipboard, the same in every language.
    pub kind: &'static str,
    /// The words that the chip shows and a screen reader reads.
    pub name: SharedString,
}

/// A part of what a field with chips holds.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum FieldPiece {
    Text(String),
    /// The value at this place in the field's values.
    Chip(usize),
}

/// The first of the 32 noncharacters that Unicode reserves in the Arabic block.
const FIRST_CHIP: u32 = 0xFDD0;
const CHIPS: u32 = 32;

/// What one chip copied from a field puts on the clipboard beside its name.
#[derive(Deserialize, Serialize)]
struct CopiedChip {
    format: String,
    kind: String,
}

const FORMAT: &str = "bae.field-chip";

/// The character that stands for the value at `index` in a field's text.
pub(crate) fn chip_char(index: usize) -> char {
    u32::try_from(index)
        .ok()
        .filter(|index| *index < CHIPS)
        .and_then(|index| char::from_u32(FIRST_CHIP + index))
        .expect("a field knows at most 32 chip values")
}

/// The value that `character` stands for, when it is a chip.
pub(crate) fn chip_index(character: char) -> Option<usize> {
    u32::from(character)
        .checked_sub(FIRST_CHIP)
        .filter(|index| *index < CHIPS)
        .map(|index| index as usize)
}

/// `text` as typed text, without the characters that stand for chips.
pub(crate) fn typed(text: &str) -> String {
    text.chars().filter(|character| chip_index(*character).is_none()).collect()
}

/// The field's text for `pieces`.
pub(crate) fn encode(pieces: &[FieldPiece]) -> String {
    let mut text = String::new();
    for piece in pieces {
        match piece {
            FieldPiece::Text(words) => text.push_str(&typed(words)),
            FieldPiece::Chip(index) => text.push(chip_char(*index)),
        }
    }
    text
}

/// What the field's `text` holds.
pub(crate) fn pieces(text: &str) -> Vec<FieldPiece> {
    let mut pieces = Vec::new();
    let mut words = String::new();
    for character in text.chars() {
        match chip_index(character) {
            Some(index) => {
                if !words.is_empty() {
                    pieces.push(FieldPiece::Text(std::mem::take(&mut words)));
                }
                pieces.push(FieldPiece::Chip(index));
            }
            None => words.push(character),
        }
    }
    if !words.is_empty() {
        pieces.push(FieldPiece::Text(words));
    }
    pieces
}

/// The name of the chip that `character` stands for.
fn name(character: char, values: &[ChipValue]) -> Option<&SharedString> {
    chip_index(character).map(|index| &values[index].name)
}

/// `text` as the person reads it, each chip by its name among the typed text.
pub(crate) fn readable(text: &str, values: &[ChipValue]) -> String {
    let mut read = String::new();
    for character in text.chars() {
        match name(character, values) {
            Some(name) => read.push_str(name),
            None => read.push(character),
        }
    }
    read
}

/// The field's text for `value`, which a screen reader or voice control sets in a field with
/// `text`. The chips at the start and at the end whose names `value` still has there stay, and
/// the rest is typed text.
pub(crate) fn replaced(text: &str, value: &str, values: &[ChipValue]) -> String {
    let (start, past_start) =
        chips_kept(text.chars(), value, values, |rest, words| rest.strip_prefix(words));
    let (end, between) =
        chips_kept(text[start..].chars().rev(), past_start, values, |rest, words| {
            rest.strip_suffix(words)
        });
    format!("{}{}{}", &text[..start], typed(between), &text[text.len() - end..])
}

/// Matches `characters` of a field's text, a chip by its name, against the end of `value` that
/// `strip` takes them from, until one is not there. Answers how many bytes of the field's text
/// reach through the last chip that matched, and what `value` has past that chip.
fn chips_kept<'a>(
    characters: impl Iterator<Item = char>,
    value: &'a str,
    values: &[ChipValue],
    strip: impl Fn(&'a str, &str) -> Option<&'a str>,
) -> (usize, &'a str) {
    let mut kept = (0, value);
    let (mut bytes, mut rest) = (0, value);
    for character in characters {
        let mut utf8 = [0; 4];
        let chip = name(character, values);
        let words = match chip {
            Some(name) => name.as_ref(),
            None => character.encode_utf8(&mut utf8),
        };
        let Some(left) = strip(rest, words) else { break };
        rest = left;
        bytes += character.len_utf8();
        if chip.is_some() {
            kept = (bytes, rest);
        }
    }
    kept
}

/// The clipboard's copy of the selected `text`. One chip alone also says which value it is, so
/// that a field that knows the value pastes it as a chip.
pub(crate) fn copied(text: &str, values: &[ChipValue]) -> ClipboardItem {
    let mut characters = text.chars();
    let alone = match (characters.next().and_then(chip_index), characters.next()) {
        (Some(index), None) => Some(&values[index]),
        _ => None,
    };
    match alone {
        Some(value) => ClipboardItem::new_string_with_json_metadata(
            value.name.to_string(),
            CopiedChip { format: FORMAT.to_owned(), kind: value.kind.to_owned() },
        ),
        None => ClipboardItem::new_string(readable(text, values)),
    }
}

/// The text that pasting `item` puts in a field that knows `values`: the chip that the item
/// copied, when the field knows its value and the item's words are its name, and otherwise the
/// words as typed text. None for an item without words.
pub(crate) fn pasted(item: &ClipboardItem, values: &[ChipValue]) -> Option<String> {
    let words = item.text()?;
    let chip = item
        .metadata()
        .and_then(|metadata| serde_json::from_str::<CopiedChip>(metadata).ok())
        .filter(|chip| chip.format == FORMAT)
        .and_then(|chip| {
            values.iter().position(|value| value.kind == chip.kind && value.name.as_ref() == words)
        });
    Some(match chip {
        Some(index) => chip_char(index).to_string(),
        None => typed(&words),
    })
}

#[cfg(test)]
#[path = "chips_tests.rs"]
mod tests;
