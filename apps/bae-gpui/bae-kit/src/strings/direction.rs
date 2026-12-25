//! The marks that make a translated text read in its translation's direction. GPUI gets a text
//! without its language, and reads it in the direction of the mark it starts with, else in that
//! of its first strong letter.

use std::borrow::Cow;

use icu_list::ListFormatter;
use unicode_bidi::{bidi_class, BidiClass};

use super::Strings;
use crate::text_direction::TextDirection;

impl Strings {
    /// The names joined as all of them, "A, B and C".
    pub fn names_together(&self, names: &[String]) -> String {
        self.and_list(names.iter().map(String::as_str))
    }

    /// The items as one list in the reader's language, joined with "and".
    pub fn and_list<'a>(&self, items: impl Iterator<Item = &'a str>) -> String {
        self.formatted(&self.list, items)
    }

    /// The items as one list in the reader's language, joined with "or".
    pub(crate) fn or_list<'a>(&self, items: impl Iterator<Item = &'a str>) -> String {
        self.formatted(&self.list_or, items)
    }

    /// The items as one line with `separator` between them.
    pub(crate) fn separated<'a>(
        &self,
        items: impl Iterator<Item = &'a str>,
        separator: &str,
    ) -> String {
        self.joined(items, |items| items.join(separator))
    }

    fn formatted<'a>(&self, list: &ListFormatter, items: impl Iterator<Item = &'a str>) -> String {
        self.joined(items, |items| list.format_to_string(items.iter().map(AsRef::as_ref)))
    }

    /// What `join` makes of `items`, as a list that reads in the translation's direction: each
    /// item isolated where the list would reorder it. A list of one item is that item.
    fn joined<'a>(
        &self,
        items: impl Iterator<Item = &'a str>,
        join: impl FnOnce(&[Cow<'a, str>]) -> String,
    ) -> String {
        let items: Vec<&str> = items.collect();
        if let [item] = items[..] {
            return item.to_owned();
        }
        let mut isolates = false;
        let items: Vec<Cow<'a, str>> = items
            .into_iter()
            .map(|item| {
                let item = self.argument(item);
                isolates |= matches!(item, Cow::Owned(_));
                item
            })
            .collect();
        self.directed(join(&items).into(), isolates).into_owned()
    }

    /// `text` as it goes into a translated text: isolated, and so owned, where the text around it
    /// would reorder it. That is a text with a letter of the other direction, and in a
    /// translation that reads from right to left also one with no letter that is not one number,
    /// whose parts would change places.
    pub(super) fn argument<'a>(&self, text: &'a str) -> Cow<'a, str> {
        let mut letters = text.chars().filter_map(letter_direction).peekable();
        let reordered = match letters.peek() {
            Some(_) => letters.any(|letter| letter != self.direction),
            None => self.direction.is_rtl() && !text.is_empty() && !is_one_number(text),
        };
        if reordered {
            TextDirection::interpolated(text).into()
        } else {
            text.into()
        }
    }

    /// `text` with the mark of the translation's direction, where it would read the other way
    /// without one. `isolates` says whether an argument or an item of it is isolated. A text that
    /// isolates nothing and has no letter of the translation's direction stays as it is: a term,
    /// a number with its unit, or digits and signs.
    pub(super) fn directed(&self, text: Cow<'static, str>, isolates: bool) -> Cow<'static, str> {
        let translated =
            isolates || text.chars().any(|letter| letter_direction(letter) == Some(self.direction));
        if translated && TextDirection::of_line(&text) != self.direction {
            self.direction.line(&text).into()
        } else {
            text
        }
    }
}

fn letter_direction(letter: char) -> Option<TextDirection> {
    match bidi_class(letter) {
        BidiClass::L => Some(TextDirection::LeftToRight),
        BidiClass::R | BidiClass::AL => Some(TextDirection::RightToLeft),
        _ => None,
    }
}

/// Digits with the separators inside them, such as "12" or "3.5".
fn is_one_number(text: &str) -> bool {
    text.starts_with(char::is_numeric)
        && text.ends_with(char::is_numeric)
        && text.chars().all(|part| part.is_numeric() || bidi_class(part) == BidiClass::CS)
}
