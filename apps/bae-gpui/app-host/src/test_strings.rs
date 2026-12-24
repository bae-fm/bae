//! The app's strings as the tests read them.

use bae_gpui_bae_kit::strings::{LocalePreferences, MessageBugs, Strings};

/// The app's strings in `language`, which fail the test on a message bug.
pub fn strings_in(language: &str) -> Strings {
    strings_reporting(language, |message| panic!("{message}"))
}

/// The app's strings in `language`, which give each message bug to `report`.
pub fn strings_reporting(language: &str, report: impl Fn(&str) + 'static) -> Strings {
    Strings::new(
        LocalePreferences { languages: vec![language.into()], ..Default::default() }.resolve(),
        MessageBugs::new(report),
    )
}

/// The app's English strings, as [`strings_in`] gives them.
pub fn english() -> Strings {
    strings_in("en-US")
}
