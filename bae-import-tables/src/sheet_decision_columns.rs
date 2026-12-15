//! The columns that store a track sheet's place and the person's binding of
//! one of its `FILE` references. The scan's files, the candidate's decisions
//! and the release's decisions all store them this way, so each table's
//! writer and reader go through the one pair of conversions here.
//!
//! A [`SheetPlace`] is a `place` column, `'side'` or `'ignored'`, beside a
//! medium and a side that only a side has. A [`UserSheetBinding`] is the file that the
//! reference describes, absent when the person cleared the binding.

use super::*;
use bae_import_base::folder_scanner::{SheetPlace, UserSheetBinding};
use bae_types::mediums::MediumSide;

/// The `place`, medium and side columns that store `place`.
pub(super) fn place_columns(place: SheetPlace) -> (&'static str, Option<u32>, Option<u32>) {
    match place {
        SheetPlace::On(side) => ("side", Some(side.medium), Some(side.side)),
        SheetPlace::Ignored => ("ignored", None, None),
    }
}

/// The place that `place`, `medium` and `side`, read as `what`, store.
pub(super) fn place_of_columns(
    what: &str,
    place: &str,
    medium: Option<i64>,
    side: Option<i64>,
) -> Result<SheetPlace, DbError> {
    match (place, medium, side) {
        ("side", Some(medium), Some(side)) => Ok(SheetPlace::On(MediumSide {
            medium: to_u32(medium, what)?,
            side: to_u32(side, what)?,
        })),
        ("ignored", None, None) => Ok(SheetPlace::Ignored),
        stored => Err(DbError::unreadable(what, stored)),
    }
}

/// The file the column stores for `binding`: the audio it describes, or none
/// when the person cleared it.
pub(super) fn binding_stored_file(binding: &UserSheetBinding) -> Option<&str> {
    match binding {
        UserSheetBinding::Describes { file_id } => Some(file_id),
        UserSheetBinding::Cleared => None,
    }
}

/// The binding whose column stores `file`.
pub(super) fn binding_of_stored_file(file: Option<String>) -> UserSheetBinding {
    match file {
        Some(file_id) => UserSheetBinding::Describes { file_id },
        None => UserSheetBinding::Cleared,
    }
}
