//! The folding that text is compared after, and the words that say nothing
//! about which album or artist a name is.
//!
//! bae-types gives these out from its `text_match`, and the catalog service,
//! which compiles to WebAssembly, uses them here: nothing of coven's is
//! beneath this crate.

use unicode_normalization::UnicodeNormalization;

/// The text decomposed, its combining marks dropped (so diacritics go), and
/// lowercased one character at a time, a final sigma as the medial one: the
/// letter a capital sigma lowercases to depends on where it stands, and two
/// spellings of one name compare alike whichever was written.
pub fn folded(text: &str) -> impl Iterator<Item = char> + '_ {
    text.nfd()
        .filter(|c| !unicode_normalization::char::is_combining_mark(*c))
        .flat_map(char::to_lowercase)
        .map(|c| if c == 'ς' { 'σ' } else { c })
}

/// A value as it is looked up: lowercase, diacritics folded away, and
/// everything that is not a letter or a digit dropped — which is what makes
/// `WPCR-80001`, `WPCR 80001` and `wpcr80001` one value.
///
/// The one normalization of a catalog number: the text is searched by it, a
/// struck-out number is matched by it, and the sightings a chosen number folds
/// into one mark line are gathered by it.
pub fn squash(text: &str) -> String {
    folded(text).filter(|c| c.is_alphanumeric()).collect()
}

/// Whether `word` says nothing about which album or artist a name is: an
/// article, conjunction or preposition, in the languages record titles are
/// most often in. Compared squashed, so "The" and "the" are one word.
pub fn is_stop_word(word: &str) -> bool {
    STOP_WORDS.contains(&squash(word).as_str())
}

const STOP_WORDS: &[&str] = &[
    "a", "an", "and", "at", "by", "for", "from", "in", "of", "on", "or", "the", "to", "with",
    "das", "de", "del", "der", "des", "die", "du", "el", "et", "la", "le", "les", "los", "und",
    "y",
];

#[cfg(test)]
#[path = "lib_tests.rs"]
mod tests;
