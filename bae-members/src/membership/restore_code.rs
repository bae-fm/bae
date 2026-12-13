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
    display_characters(code).map(|(character, _)| character).collect()
}

/// A code editor's grouped text and the cursor positions it maps in both directions.
/// Each index and position counts UTF-16 units, including the end of each string.
pub struct CodeEditorText {
    pub text: String,
    pub original_to_display: Vec<usize>,
    pub display_to_original: Vec<usize>,
}

pub fn code_editor_text(code: &str) -> CodeEditorText {
    let mut text = String::new();
    let mut original_to_display = vec![0];
    let mut display_to_original = vec![0];
    let mut original_end = 0;
    let mut display_end = 0;
    for (character, source) in display_characters(code) {
        text.push(character);
        if let Some(start) = source {
            // Removed separators leave the cursor at the end of the preceding character.
            original_to_display.resize(start + 1, display_end);
            for unit in 1..=character.len_utf16() {
                original_to_display.push(display_to_original.len());
                display_to_original.push(start + unit);
            }
            original_end = start + character.len_utf16();
            display_end = display_to_original.len() - 1;
        } else {
            display_to_original.push(original_end);
        }
    }
    original_to_display.resize(code.encode_utf16().count() + 1, display_end);
    CodeEditorText { text, original_to_display, display_to_original }
}

/// The characters of a displayed code and their original offsets. The spaces
/// between groups have no corresponding character in the original string.
fn display_characters(code: &str) -> impl Iterator<Item = (char, Option<usize>)> + '_ {
    let mut offset = 0;
    code.chars()
        .filter_map(move |character| {
            let original = offset;
            offset += character.len_utf16();
            (character != '-' && !character.is_whitespace()).then_some((character, original))
        })
        .enumerate()
        .flat_map(|(index, (character, original))| {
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
