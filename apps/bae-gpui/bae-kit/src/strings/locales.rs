use icu_locale::{
    locale, subtags::language, LanguageIdentifier, Locale, LocaleCanonicalizer, LocaleExpander,
};

use super::catalog;

#[derive(Debug, Default)]
pub struct LocalePreferences {
    pub languages: Vec<String>,
    pub numbers: Option<String>,
    pub time: Option<String>,
    pub root_name_order: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct DesktopLocales {
    pub device_language: Locale,
    pub numbers: Locale,
    pub time: Locale,
    pub root_name_order: bool,
    pub(super) translation: usize,
}

impl DesktopLocales {
    pub fn translation(&self) -> &'static str {
        catalog::LOCALES[self.translation]
    }
}

impl LocalePreferences {
    pub fn english_us() -> Self {
        Self { languages: vec!["en-US".into()], ..Self::default() }
    }

    pub fn resolve(self) -> DesktopLocales {
        let mut device_language = None;
        let mut translation = None;
        for preference in &self.languages {
            if let Some(candidate) = canonicalize(preference) {
                translation = translation.or_else(|| match_translation(&candidate.id));
                device_language.get_or_insert(candidate);
            }
        }

        let regional = |preference: Option<String>| {
            preference
                .as_deref()
                .and_then(canonicalize)
                .or_else(|| device_language.clone())
                .unwrap_or(locale!("en-US"))
        };
        let numbers = regional(self.numbers);
        let time = regional(self.time);
        DesktopLocales {
            device_language: device_language.unwrap_or(locale!("und")),
            numbers,
            time,
            root_name_order: self.root_name_order,
            translation: translation.unwrap_or(0),
        }
    }
}

fn canonicalize(preference: &str) -> Option<Locale> {
    match preference.replace('_', "-").parse::<Locale>() {
        Ok(mut locale) => {
            LocaleCanonicalizer::new_extended().canonicalize(&mut locale);
            if locale.id.language == language!("no") {
                locale.id.language = language!("nb");
            }
            Some(locale)
        }
        Err(error) => {
            tracing::warn!(preference, %error, "The desktop locale tag is malformed");
            None
        }
    }
}

fn match_translation(candidate: &LanguageIdentifier) -> Option<usize> {
    let find = |id: &LanguageIdentifier| {
        let tag = id.to_string();
        catalog::LOCALES.iter().position(|shipped| *shipped == tag)
    };
    if let Some(exact) = find(candidate) {
        return Some(exact);
    }
    match candidate.language.as_str() {
        "zh" => {
            let mut inferred = candidate.clone();
            LocaleExpander::new_extended().maximize(&mut inferred);
            find(&LanguageIdentifier { script: inferred.script, ..locale!("zh").id })
        }
        "pt" => {
            let brazilian = candidate.region.is_none_or(|region| region.as_str() == "BR");
            find(&if brazilian { locale!("pt-BR").id } else { locale!("pt-PT").id })
        }
        _ => catalog::LOCALES.iter().position(|shipped| *shipped == candidate.language.as_str()),
    }
}
