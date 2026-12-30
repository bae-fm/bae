//! Text folded into the forms it is compared in: case and diacritics dropped,
//! and punctuation dropped or kept only as far as each form says. The folding
//! itself, [`bae_text::squash`] and the stop words are bae-text's.

use bae_text::folded;

/// The text's words, each squashed: a word is a run of letters and digits, so
/// `16033-2` is the words `16033` and `2`, and its words run together are
/// [`bae_text::squash`] of it.
pub fn words(text: &str) -> Vec<String> {
    folded(text)
        .collect::<String>()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_string)
        .collect()
}

/// The text's words as it writes them, case kept, with the dots between
/// letters dropped: "D.F.C." is the one word `DFC`. What a code or a set of
/// initials is recognized in, where capitals are what say it is one.
pub fn written_words(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric() && c != '.')
        .map(|word| word.replace('.', ""))
        .filter(|word| !word.is_empty())
        .collect()
}

/// Text as two spellings of one name compare: decomposed, its combining
/// marks dropped (so diacritics go), lowercased with a final sigma as the
/// medial one, as [`bae_text::squash`] folds it, with whitespace runs collapsed
/// to one space and leading and trailing non-alphanumerics stripped. Never
/// displayed.
///
/// The one normalization of a name: candidate text clusters by it, and an
/// artist is found by it — see [`super::person_name_key`].
pub fn normalize(text: &str) -> String {
    let mut collapsed = String::with_capacity(text.len());
    let mut prev_space = false;
    for c in folded(text) {
        if c.is_whitespace() {
            if !prev_space {
                collapsed.push(' ');
                prev_space = true;
            }
        } else {
            collapsed.push(c);
            prev_space = false;
        }
    }
    collapsed.trim_matches(|c: char| !c.is_alphanumeric()).to_string()
}

#[cfg(test)]
#[path = "fold_tests.rs"]
mod tests;
