//! The restore code a person's own device shows to add their new device.
//!
//! No restore code holds an S3 key (coven §13.1): the new device asks for it.

/// What this device shows for its person's restore code: the code to type or
/// copy, its groups as the masked code shows them, and the code for the QR.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestoreCodeShare {
    pub code: String,
    pub masked_groups: Vec<String>,
    pub qr_text: String,
}

impl RestoreCodeShare {
    /// Show `code` to type, and `qr_text`, the code coven made for the QR.
    pub fn new(code: String, qr_text: String) -> Self {
        let code = grouped(&code);
        Self { masked_groups: masked_groups(&code), code, qr_text }
    }
}

/// How many characters of a code show before the next space.
const GROUP: usize = 4;

/// How many groups a masked code shows before its hidden ones: the prefix
/// and the first four characters.
const MASK_SHOWS_FIRST: usize = 2;

/// What a masked code shows in place of each hidden group.
const HIDDEN_GROUP: &str = "••••";

/// The groups of `grouped`, a code in groups of four, as the masked code
/// shows them: the first two and the last as they are, and each group between
/// as dots. A person can tell one code from another by them, and nobody can
/// read the code over their shoulder.
fn masked_groups(grouped: &str) -> Vec<String> {
    let groups: Vec<&str> = grouped.split(' ').collect();
    let last = groups.len() - 1;
    groups
        .iter()
        .enumerate()
        .map(
            |(index, group)| {
                if index < MASK_SHOWS_FIRST || index == last {
                    group
                } else {
                    HIDDEN_GROUP
                }
            },
        )
        .map(str::to_string)
        .collect()
}

/// A code in groups of four, its prefix (`CVR1`) the first: how the code to
/// type or copy shows and prints. [`entered`] reads it back.
pub fn grouped(code: &str) -> String {
    grouped_code_characters(code).map(|(character, _)| character).collect()
}

/// A grouped code and the boundaries between Unicode characters it maps in both directions.
pub struct GroupedCodePositions {
    pub text: String,
    pub original_to_display: Vec<usize>,
    pub display_to_original: Vec<usize>,
}

/// Map removed separators to the end of the preceding character. A space added
/// between groups maps back to the end of the preceding original character.
pub fn grouped_code_positions(code: &str) -> GroupedCodePositions {
    let mut text = String::new();
    let mut original_to_display = vec![0];
    let mut display_to_original = vec![0];
    let mut original_end = 0;
    let mut display_end = 0;
    for (character, source) in grouped_code_characters(code) {
        text.push(character);
        if let Some(start) = source {
            original_to_display.resize(start + 1, display_end);
            display_end = display_to_original.len();
            original_to_display.push(display_end);
            original_end = start + 1;
        }
        display_to_original.push(original_end);
    }
    original_to_display.resize(code.chars().count() + 1, display_end);
    GroupedCodePositions { text, original_to_display, display_to_original }
}

/// The characters of a displayed code and their original character offsets. The spaces
/// between groups have no corresponding character in the original string.
fn grouped_code_characters(code: &str) -> impl Iterator<Item = (char, Option<usize>)> + '_ {
    code.chars()
        .enumerate()
        .filter(|(_, character)| *character != '-' && !character.is_whitespace())
        .enumerate()
        .flat_map(|(index, (original, character))| {
            let space = (index != 0 && index.is_multiple_of(GROUP)).then_some((' ', None));
            space.into_iter().chain(std::iter::once((character, Some(original))))
        })
}

/// A code as a person entered it, typed or pasted, ready to decode: with the
/// spaces and line breaks of its groups dropped, and the dash after its
/// prefix, which the groups don't show, back. A code with no more than a
/// prefix is left as it is.
pub fn entered(text: &str) -> String {
    let compact: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    match compact.char_indices().nth(GROUP) {
        Some((at, next)) if next != '-' => format!("{}-{}", &compact[..at], &compact[at..]),
        _ => compact,
    }
}

#[cfg(test)]
#[path = "restore_code_tests.rs"]
mod tests;
