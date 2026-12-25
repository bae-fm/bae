//! Where a row of typed text that wraps ends: after a space, and inside a word that is wider
//! than a row between its graphemes. A field measures each row as it shapes it, since GPUI's own
//! wrap breaks a line by where its glyphs show, which starts a right-to-left line at its end.
//!
//! `width` in these functions gives the room that a row of some words takes, which the caller
//! measures with or without the spaces at its end.

use gpui::Pixels;
use unicode_segmentation::UnicodeSegmentation;

/// Where the row that starts `text` ends, in `room`, with whole words: after `text` when all of
/// it fits, else after the last space that leaves words that fit. None when the first word is
/// wider than `room`.
pub(crate) fn after_words(
    text: &str,
    room: Pixels,
    width: impl Fn(&str) -> Pixels,
) -> Option<usize> {
    let fits = |end: usize| width(&text[..end]) <= room;
    if fits(text.len()) {
        return Some(text.len());
    }
    text.char_indices()
        .zip(text.chars().skip(1))
        .filter(|((_, space), next)| space.is_whitespace() && !next.is_whitespace())
        .map(|((at, space), _)| at + space.len_utf8())
        .take_while(|&end| fits(end))
        .last()
}

/// Where the row that starts `text` ends when its first word is wider than `room`: after the last
/// grapheme that fits, and after the first one at the least.
pub(crate) fn inside_word(text: &str, room: Pixels, width: impl Fn(&str) -> Pixels) -> usize {
    text.grapheme_indices(true)
        .map(|(at, grapheme)| at + grapheme.len())
        .take_while(|&end| width(&text[..end]) <= room)
        .last()
        .or_else(|| text.graphemes(true).next().map(str::len))
        .expect("a row starts a text that is not empty")
}
