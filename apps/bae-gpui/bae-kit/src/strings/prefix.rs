//! Matches a typed prefix against text, ignoring case.

use icu_casemap::CaseMapper;
use unicode_normalization::{char::canonical_combining_class, UnicodeNormalization};

use super::Strings;

impl Strings {
    /// Whether `text` starts with `prefix`, ignoring case by the rules of the device's language,
    /// in which Turkish and Azerbaijani pair I with ı and İ with i. Canonically equivalent
    /// spellings match, and a letter does not match the same letter with an accent.
    pub fn has_prefix_ignoring_case(&self, text: &str, prefix: &str) -> bool {
        let language = self.locales.device_language.id.language.as_str();
        let turkic = matches!(language, "tr" | "az");
        let fold = |text: &str| {
            // Turkic folding pairs the composed İ, so compose before folding.
            let composed: String = text.nfc().collect();
            let mapper = CaseMapper::new();
            let folded = if turkic {
                mapper.fold_turkic_string(&composed)
            } else {
                mapper.fold_string(&composed)
            };
            folded.nfd().collect::<String>()
        };
        let prefix = fold(prefix);
        prefix.is_empty()
            || fold(text).strip_prefix(&prefix).is_some_and(|rest| {
                rest.chars().next().is_none_or(|next| canonical_combining_class(next) == 0)
            })
    }
}
