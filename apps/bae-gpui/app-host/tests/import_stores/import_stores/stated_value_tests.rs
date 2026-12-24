//! A fact with several values lists every one in one line.

use bae_gpui_bae_kit::bridge_words::PressingText;

#[test]
fn titles_list_every_title() {
    let titles = ["Low Tide Hours".into(), "Low Tide Hours (Remastered)".into()];
    assert_eq!(
        PressingText::alternatives(&titles, &crate::test_strings::english()),
        "Low Tide Hours / Low Tide Hours (Remastered)"
    );
}
