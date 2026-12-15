//! CUE sheet text the tests of this crate and the crates above it parse.

/// The text of a sheet: `header`'s performer and title when given, a `FILE`
/// line naming `file` as written there (quoted or not), and one audio track
/// for each `(title, start)` in order, `start` its `INDEX 01` time as
/// `MM:SS:FF`.
pub fn cue_text(
    header: Option<(&str, &str)>,
    file: &str,
    tracks: impl IntoIterator<Item = (Option<String>, String)>,
) -> String {
    let mut text = header
        .map(|(performer, title)| format!("PERFORMER \"{performer}\"\nTITLE \"{title}\"\n"))
        .unwrap_or_default();
    text.push_str(&format!("FILE {file} WAVE\n"));
    for (index, (title, start)) in tracks.into_iter().enumerate() {
        text.push_str(&format!("  TRACK {:02} AUDIO\n", index + 1));
        if let Some(title) = title {
            text.push_str(&format!("    TITLE \"{title}\"\n"));
        }
        text.push_str(&format!("    INDEX 01 {start}\n"));
    }
    text
}
