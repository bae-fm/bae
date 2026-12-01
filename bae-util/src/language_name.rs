//! A language's name in its own language, as a language menu lists it:
//! "Svenska" for Swedish, "Deutsch" for German.

use crate::name_key::{InvalidLanguage, NameKeys};
use icu_casemap::options::TitlecaseOptions;
use icu_casemap::TitlecaseMapper;
use icu_experimental::displaynames::multi::LocaleDisplayNamesFormatter;
use icu_experimental::displaynames::DisplayNamesOptions;
use icu_locale_core::Locale;

/// The name of the language `tag` (a BCP 47 tag) in that language, its first
/// letter in capitals as a menu shows it. A language with no name of its own
/// in the data is named by its tag.
pub fn own_name(tag: &str) -> Result<String, InvalidLanguage> {
    let keys = NameKeys::for_language(tag)?;
    let locale = Locale::try_from_str(keys.tag()).expect("a canonical tag parses");
    let formatter =
        LocaleDisplayNamesFormatter::try_new((&locale).into(), DisplayNamesOptions::default())
            .expect("the display name data is compiled in");
    let name = formatter.of(&locale);
    Ok(TitlecaseMapper::new()
        .titlecase_segment_to_string(&name, &locale.id, TitlecaseOptions::default())
        .into_owned())
}

#[cfg(test)]
#[path = "language_name_tests.rs"]
mod tests;
