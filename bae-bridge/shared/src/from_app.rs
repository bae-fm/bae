//! What the app sends that core reads back here: a path on this device as
//! coven's bytes for it (`coven::path_bytes`), so a name that isn't valid
//! Unicode opens on both sides — the app makes them from a URL's file-system
//! representation and opens a file from them the same way — and the ids and
//! names it passes as text.

use crate::BridgeError;
use std::path::PathBuf;

pub use coven::path_bytes;

/// The path the app sent as `bytes`. Only bytes no path on this device has,
/// which neither core nor the file system gives the app, fail.
pub fn path(bytes: Vec<u8>) -> Result<PathBuf, BridgeError> {
    coven::path_from_bytes(bytes)
        .map_err(|error| BridgeError::internal(format!("a path from the app: {error}")))
}

/// The library the app names by `library_id`; text that is no library id is
/// the app's mistake, refused as a configuration error.
pub fn store(library_id: &str) -> Result<coven::StoreId, BridgeError> {
    Ok(coven::StoreId(library_id.parse().map_err(BridgeError::config)?))
}

/// The member the app names by `member_id`, refused as [`store`]
/// refuses a library's.
pub fn member(member_id: &str) -> Result<coven::MemberId, BridgeError> {
    Ok(coven::MemberId(member_id.parse().map_err(BridgeError::config)?))
}

/// Whose plays History's list names by `member`: one person's, or everyone's
/// without one.
pub fn history_filter(
    member_id: Option<String>,
) -> Result<bae_views::history::HistoryFilter, BridgeError> {
    member_id.as_deref().map(member).transpose()
}

/// Parses `invite_id` into an invite id, and returns a configuration error
/// when the text is not one, as [`store`] does for a library id.
pub fn invite(invite_id: &str) -> Result<coven::InviteId, BridgeError> {
    Ok(coven::InviteId(invite_id.parse().map_err(BridgeError::config)?))
}

/// A name the person typed in the app, refused as a configuration error when
/// it is blank.
pub fn name(name: &str) -> Result<bae_store::EnteredName, BridgeError> {
    bae_store::EnteredName::parse(name).map_err(BridgeError::config)
}

/// Whether a name typed for a library, profile or playlist is blank, which
/// core refuses.
#[uniffi::export]
pub fn entered_name_is_blank(text: String) -> bool {
    bae_store::EnteredName::parse(&text).is_err()
}

#[cfg(test)]
#[path = "from_app_tests.rs"]
mod tests;
