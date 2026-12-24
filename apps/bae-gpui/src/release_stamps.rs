//! The values a release stamps into the program.
//!
//! The release program's `release.env` gives each value as a `{STABLE_…}` placeholder, which the
//! build replaces with the stamp of the same name when the build sets it.

use std::io;

/// The value the build stamped: none when it is absent, blank or still its placeholder.
pub(crate) fn stamped(value: Option<&str>) -> Option<&str> {
    value.filter(|value| !value.trim().is_empty() && !value.starts_with("{STABLE_"))
}

/// The values of the named stamps, or an error that names each one the release did not set.
pub(crate) fn require<'a, const N: usize>(
    stamps: [(&str, Option<&'a str>); N],
) -> io::Result<[&'a str; N]> {
    let set: Vec<_> = stamps.iter().filter_map(|(_, value)| stamped(*value)).collect();
    if let Ok(values) = set.try_into() {
        return Ok(values);
    }
    let missing: Vec<_> = stamps
        .iter()
        .filter(|(_, value)| stamped(*value).is_none())
        .map(|(name, _)| *name)
        .collect();
    Err(io::Error::other(format!("The release did not set {}", missing.join(", "))))
}

#[cfg(test)]
mod tests {
    use super::stamped;

    #[test]
    fn a_stamp_the_build_did_not_set_is_absent() {
        assert_eq!(stamped(Some("{STABLE_BAE_OAUTH_CONFIG}")), None);
    }

    #[test]
    fn the_sign_in_json_is_a_set_value() {
        let settings = r#"{"dropbox":{"client_id":"fixture-key"}}"#;
        assert_eq!(stamped(Some(settings)), Some(settings));
    }
}
