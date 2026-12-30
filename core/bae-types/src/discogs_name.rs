//! How Discogs writes a name.

/// A Discogs name without the " (n)" Discogs appends to tell apart two
/// entities of one name ("Label Name Records (2)", "Artist Name (3)"): the
/// name the entity goes by.
pub fn without_suffix(name: &str) -> String {
    let trimmed = name.trim_end();
    if let Some(open) = trimmed.strip_suffix(')').and_then(|rest| rest.rfind(" (")) {
        let number = &trimmed[open + 2..trimmed.len() - 1];
        if !number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit()) {
            return trimmed[..open].to_string();
        }
    }
    trimmed.to_string()
}
