//! The words a search matches by. The job stores each release under the words
//! of its names, and the service splits a query with the same rules.
//!
//! The rules split text much as MusicBrainz's search does: accents and case
//! drop out, a traditional Chinese character matches its simplified form, each
//! Chinese character is a word of its own, and a word keeps the dots of an
//! acronym or a number together.

use unicode_normalization::char::is_combining_mark;
use unicode_normalization::UnicodeNormalization;

fn is_han(c: char) -> bool {
    matches!(
        u32::from(c),
        0x3100..=0x312f | 0x3300..=0x337f | 0x3400..=0x4dbf | 0x4e00..=0x9fff | 0xf900..=0xfaff
    )
}

/// `word` with accents and case dropped and katakana as hiragana, pushed when
/// anything is left of it.
fn push_folded(word: &str, out: &mut Vec<String>) {
    let mut folded = String::with_capacity(word.len());
    for c in word.nfkd().filter(|c| !is_combining_mark(*c)) {
        for c in c.to_lowercase().filter(|c| !is_combining_mark(*c)) {
            match c {
                'ß' => folded.push_str("ss"),
                'ø' => folded.push('o'),
                'đ' | 'ð' => folded.push('d'),
                'ł' => folded.push('l'),
                'æ' => folded.push_str("ae"),
                'œ' => folded.push_str("oe"),
                'ı' => folded.push('i'),
                'ħ' => folded.push('h'),
                'þ' => folded.push_str("th"),
                'ς' => folded.push('σ'),
                '\u{30a1}'..='\u{30f6}' => {
                    folded.extend(char::from_u32(u32::from(c) - 0x60));
                }
                c => folded.push(c),
            }
        }
    }
    if !folded.is_empty() {
        out.push(folded);
    }
}

/// The words of `text`.
pub fn words(text: &str) -> Vec<String> {
    let simplified = fast2s::convert(text);
    let mut mapped = String::with_capacity(simplified.len());
    for c in simplified.chars() {
        match c {
            '&' => mapped.push_str("and"),
            '’' | '׳' | '‘' | 'ʼ' => mapped.push('\''),
            '‐' | '‑' | '–' | '‒' | '—' | '−' | '_' | '\u{05be}' => mapped.push('-'),
            c if c.is_control() || c == '\u{3000}' => mapped.push(' '),
            c => mapped.push(c),
        }
    }
    let mut out = Vec::new();
    for chunk in mapped.split_whitespace() {
        let mut run = String::new();
        for c in chunk.chars() {
            if is_han(c) {
                push_run(&run, &mut out);
                run.clear();
                push_folded(c.encode_utf8(&mut [0; 4]), &mut out);
            } else {
                run.push(c);
            }
        }
        push_run(&run, &mut out);
    }
    out
}

/// The words of a run of text with no space and no Chinese character in it.
fn push_run(run: &str, out: &mut Vec<String>) {
    if run.is_empty() {
        return;
    }
    // A run of letters and digits is a word, and a run of signs is one too,
    // so that a release named by signs alone can be found.
    if run.chars().all(char::is_alphanumeric) || !run.chars().any(char::is_alphanumeric) {
        return push_folded(run, out);
    }
    let chars: Vec<char> = run.chars().collect();
    // U.S.A.
    let body = match chars.last() {
        Some('.') => &chars[..chars.len() - 1],
        _ => &chars[..],
    };
    let acronym = body.len() >= 3
        && body.iter().enumerate().all(|(i, c)| match i % 2 {
            0 => c.is_alphabetic(),
            _ => *c == '.',
        });
    if acronym {
        return push_folded(&body.iter().step_by(2).collect::<String>(), out);
    }
    // it's, don't
    let apostrophes = chars.iter().all(|c| c.is_alphabetic() || *c == '\'')
        && !run.starts_with('\'')
        && !run.ends_with('\'')
        && !run.contains("''");
    if apostrophes {
        let lower = run.to_lowercase();
        let lower = lower.strip_suffix("'s").unwrap_or(&lower).replace('\'', "");
        return push_folded(&lower, out);
    }
    // a.com, 1990-2000
    let segments: Vec<&str> = run.split(['-', '/', '.', ',']).collect();
    let whole = segments.len() >= 2
        && segments.iter().all(|s| !s.is_empty() && s.chars().all(char::is_alphanumeric));
    if whole {
        let has_digit = |s: &&str| s.chars().any(|c| c.is_ascii_digit());
        let host = !run.contains(['-', '/', ',']);
        let numbered = (0..2).any(|from| segments.iter().skip(from).step_by(2).all(has_digit));
        if host || numbered {
            return push_folded(run, out);
        }
    }
    for part in run.replace('\'', "").split(|c: char| !c.is_alphanumeric()) {
        push_folded(part, out);
    }
}

/// The word cut to the longest a list is kept under.
pub fn bounded(word: &str) -> &str {
    let mut end = word.len().min(crate::format::LONGEST_WORD);
    while !word.is_char_boundary(end) {
        end -= 1;
    }
    &word[..end]
}

/// A name as an artist is stored and looked up by it: its words joined by
/// spaces.
pub fn name(value: &str) -> String {
    words(value).join(" ")
}

/// A catalog number as it is stored and looked up: letters and digits,
/// lowercase, its separators dropped.
pub fn catalog_number(value: &str) -> String {
    value.nfkd().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect()
}

/// A barcode as it is stored and looked up: its separators and leading zeros
/// dropped.
pub fn barcode(value: &str) -> String {
    catalog_number(value).trim_start_matches('0').to_string()
}

/// The terms a label name is stored under: each word, and each two words in a
/// row, so that a search for a name matches its words in order.
pub fn label_terms(name: &str) -> Vec<String> {
    let words = words(name);
    let pairs = words.windows(2).map(|pair| format!("{} {}", pair[0], pair[1]));
    words.iter().cloned().chain(pairs).collect()
}

/// The terms a search for the label `name` needs each of.
pub fn asked_label_terms(name: &str) -> Vec<String> {
    let words = words(name);
    match words.len() {
        0 | 1 => words,
        _ => words.windows(2).map(|pair| format!("{} {}", pair[0], pair[1])).collect(),
    }
}

#[cfg(test)]
#[path = "text_tests.rs"]
mod tests;
