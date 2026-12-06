//! `bae_supported_cover`, the scan's rule for the images a cover picker shows.

use bae_util::content_type_hint::ContentTypeHint;

/// `bae_supported_cover`: whether a cover picker can show the image at the
/// path its one argument names, as its extension says.
pub(crate) fn supported_cover(
    arguments: &bae_store::SqlArguments<'_>,
) -> rusqlite::Result<rusqlite::types::Value> {
    let path = arguments.get::<String>(0)?;
    Ok(rusqlite::types::Value::Integer(i64::from(ContentTypeHint::path_is_supported_cover(
        std::path::Path::new(&path),
    ))))
}
