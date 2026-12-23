//! The app's strings as the tests read them.

use bae_gpui_bae_kit::strings::{LocalePreferences, MessageBugs, Strings};

/// The app's strings in `language`, which fail the test on a message bug.
pub(crate) fn strings_in(language: &str) -> Strings {
    Strings::new(
        LocalePreferences { languages: vec![language.into()], ..Default::default() }.resolve(),
        MessageBugs::new(|message| panic!("{message}")),
    )
}

/// The app's English strings, as [`strings_in`] gives them.
pub(crate) fn english() -> Strings {
    strings_in("en-US")
}
