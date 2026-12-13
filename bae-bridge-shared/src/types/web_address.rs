//! The bridge's web address type: core hands the apps a parsed URL, and each
//! app reads it as its platform's own URL type (`uniffi.toml`), so no app
//! parses an address's text.

// uniffi names a custom type by a single identifier, and drops one given as a
// path without an error.
use url::Url;

uniffi::custom_type!(Url, String, {
    remote,
    try_lift: |text| Ok(Url::parse(&text)?),
    lower: |address| address.into(),
});
