use super::LocalePreferences;
use crate::{error_kind, ErrorFields, TypedError};

/// A failed operating-system locale query.
#[derive(Debug)]
pub struct LocaleReadError {
    operation: &'static str,
    source: std::io::Error,
}

impl LocaleReadError {
    pub fn new(operation: &'static str, source: std::io::Error) -> Self {
        Self { operation, source }
    }
}

impl std::fmt::Display for LocaleReadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} failed", self.operation)
    }
}

impl std::error::Error for LocaleReadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.source)
    }
}

impl TypedError for LocaleReadError {
    fn record(&self, fields: &mut ErrorFields) {
        fields.kind(error_kind!(name LocaleReadError));
        self.source.record(fields);
    }
}

#[cfg(target_os = "linux")]
pub fn system_locale_preferences() -> Result<LocalePreferences, LocaleReadError> {
    Ok(linux_preferences(|name| match std::env::var(name) {
        Ok(value) => Some(value),
        Err(std::env::VarError::NotPresent) => None,
        Err(error) => {
            tracing::warn!(name, %error, "The desktop locale setting is malformed");
            None
        }
    }))
}

#[cfg(any(target_os = "linux", test))]
fn linux_preferences(env: impl Fn(&str) -> Option<String>) -> LocalePreferences {
    let value = |name| env(name).filter(|text| !text.is_empty());
    let common = value("LC_ALL");
    let lang = value("LANG");
    let category = |name| common.clone().or_else(|| value(name)).or_else(|| lang.clone());

    let message = category("LC_MESSAGES").map(|locale| posix_tag(&locale));
    let uses_posix_default = message.as_ref().is_some_and(|(_, root)| *root);
    let mut languages = Vec::new();
    if !uses_posix_default {
        if let Some(language) = value("LANGUAGE") {
            languages.extend(
                language.split(':').filter(|tag| !tag.is_empty()).map(|tag| posix_tag(tag).0),
            );
        }
    }
    languages.extend(message.map(|(locale, _)| locale));
    LocalePreferences {
        languages,
        numbers: category("LC_NUMERIC").map(|locale| posix_tag(&locale).0),
        time: category("LC_TIME").map(|locale| posix_tag(&locale).0),
        root_name_order: uses_posix_default,
    }
}

#[cfg(any(target_os = "linux", test))]
fn posix_tag(locale: &str) -> (String, bool) {
    let (name, modifier) = locale.split_once('@').unwrap_or((locale, ""));
    let name = name.split_once('.').map_or(name, |(name, _)| name);
    if matches!(name, "C" | "POSIX") {
        return ("en-US".into(), true);
    }
    let mut tag = name.replace('_', "-");
    let script = match modifier {
        "latin" => "-Latn",
        "cyrillic" => "-Cyrl",
        _ => return (tag, false),
    };
    tag.insert_str(tag.find('-').unwrap_or(tag.len()), script);
    (tag, false)
}

#[cfg(target_os = "macos")]
pub fn system_locale_preferences() -> Result<LocalePreferences, LocaleReadError> {
    let identifier = objc2_foundation::NSLocale::currentLocale().localeIdentifier().to_string();
    let (tag, keywords) = identifier.split_once('@').unwrap_or((&identifier, ""));
    let mut regional = tag.replace('_', "-");
    if let Some(digits) = keywords.split(';').find_map(|item| item.strip_prefix("numbers=")) {
        regional.push_str("-u-nu-");
        regional.push_str(digits);
    }
    Ok(LocalePreferences {
        languages: sys_locale::get_locales().collect(),
        numbers: Some(regional.clone()),
        time: Some(regional),
        ..Default::default()
    })
}

#[cfg(target_os = "windows")]
pub fn system_locale_preferences() -> Result<LocalePreferences, LocaleReadError> {
    let languages = preferred_languages()
        .map_err(|source| LocaleReadError::new("GetUserPreferredUILanguages", source))?;
    let regional = regional_locale()
        .map_err(|source| LocaleReadError::new("GetUserDefaultLocaleName", source))?;
    Ok(LocalePreferences {
        languages,
        numbers: Some(regional.clone()),
        time: Some(regional),
        ..Default::default()
    })
}

#[cfg(target_os = "windows")]
fn preferred_languages() -> std::io::Result<Vec<String>> {
    use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};

    let mut count = 0;
    let mut size = 0;
    // A null buffer with size zero asks Windows for the required length.
    if unsafe {
        GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, std::ptr::null_mut(), &mut size)
    } == 0
    {
        return Err(std::io::Error::last_os_error());
    }
    let mut buffer = vec![0; size as usize];
    // Windows writes at most `size` UTF-16 code units into this buffer.
    if unsafe {
        GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, buffer.as_mut_ptr(), &mut size)
    } == 0
    {
        return Err(std::io::Error::last_os_error());
    }
    buffer[..size as usize]
        .split(|&unit| unit == 0)
        .take(count as usize)
        .map(|name| {
            String::from_utf16(name)
                .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
        })
        .collect()
}

#[cfg(target_os = "windows")]
fn regional_locale() -> std::io::Result<String> {
    use windows_sys::Win32::Globalization::GetUserDefaultLocaleName;
    use windows_sys::Win32::System::SystemServices::LOCALE_NAME_MAX_LENGTH;

    let mut buffer = [0; LOCALE_NAME_MAX_LENGTH as usize];
    // Windows reports the written length including the terminating null.
    let size = unsafe { GetUserDefaultLocaleName(buffer.as_mut_ptr(), buffer.len() as i32) };
    if size == 0 {
        return Err(std::io::Error::last_os_error());
    }
    String::from_utf16(&buffer[..size as usize - 1])
        .map_err(|error| std::io::Error::new(std::io::ErrorKind::InvalidData, error))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_strings_reads_posix_categories_independently() {
        let locales = linux_preferences(|name| match name {
            "LANG" => Some("en_GB.UTF-8".into()),
            "LC_MESSAGES" => Some("sr_RS.UTF-8@latin".into()),
            "LANGUAGE" => Some("is:pl".into()),
            "LC_NUMERIC" => Some("fr_FR.UTF-8".into()),
            "LC_TIME" => Some("de_DE.UTF-8".into()),
            _ => None,
        })
        .resolve();
        assert_eq!(locales.device_language.to_string(), "is");
        assert_eq!(locales.translation(), "pl");
        assert_eq!(locales.numbers.to_string(), "fr-FR");
        assert_eq!(locales.time.to_string(), "de-DE");
        assert_eq!(posix_tag("sr_RS.UTF-8@latin").0, "sr-Latn-RS");
        assert_eq!(posix_tag("sr_RS@cyrillic").0, "sr-Cyrl-RS");
    }

    #[test]
    fn desktop_strings_posix_c_ignores_language() {
        let locales = linux_preferences(|name| match name {
            "LC_ALL" => Some("C.UTF-8".into()),
            "LANGUAGE" => Some("pl".into()),
            "LC_NUMERIC" => Some("fr_FR".into()),
            _ => None,
        })
        .resolve();
        assert_eq!(locales.device_language.to_string(), "en-US");
        assert_eq!(locales.translation(), "en");
        assert_eq!(locales.numbers.to_string(), "en-US");
        assert_eq!(locales.time.to_string(), "en-US");
        assert_eq!(locales.name_order.to_string(), "und");
        assert_eq!(posix_tag("POSIX").0, "en-US");
    }
}
