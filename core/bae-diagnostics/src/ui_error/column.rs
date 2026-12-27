//! How a table's column stores a failure's category, and reads it back: the
//! class's name, then what the category carries.

use super::{GroupingBlockReason, UiErrorCategory};
use bae_types::edit_validation::EditValidationError;
use bae_types::mediums::SideHeading;

fn block_column(reason: GroupingBlockReason) -> &'static str {
    match reason {
        GroupingBlockReason::SourceChanged => "source_changed",
        GroupingBlockReason::SourceGone => "source_gone",
        GroupingBlockReason::FolderFilesTaken => "folder_files_taken",
        GroupingBlockReason::FolderFilesContested => "folder_files_contested",
        GroupingBlockReason::FolderFilesDownloading => "folder_files_downloading",
    }
}

fn edit_column(reason: EditValidationError) -> &'static str {
    match reason {
        EditValidationError::EmptyAlbumTitle => "empty_album_title",
        EditValidationError::NoAlbumPerson => "no_album_person",
        EditValidationError::EmptyPersonName => "empty_person_name",
        EditValidationError::InvalidYear => "invalid_year",
    }
}

/// How a failure's class is stored: its name, and for a class that carries a
/// reason, counts or a receiver's, a person's or a catalog's name, each after a dot. A
/// name comes last, since it may hold dots itself.
pub fn category_column(category: UiErrorCategory) -> String {
    use UiErrorCategory as C;
    let class = category.class().name();
    match category {
        C::MetadataTrackCount { folder_tracks, release_tracks } => {
            format!("{class}.{folder_tracks}.{release_tracks}")
        }
        C::TiedMediums { sides } => {
            let sides: Vec<String> = sides
                .iter()
                .map(|side| match side {
                    SideHeading::Sided { side_letter } => format!("side:{side_letter}"),
                    SideHeading::Disc { disc } => format!("disc:{disc}"),
                })
                .collect();
            format!("{class}.{}", sides.join("."))
        }
        C::AirPlayBackOff { receiver, seconds } => format!("{class}.{seconds}.{receiver}"),
        C::AirPlayPairingFailed { receiver }
        | C::AirPlayLockedOut { receiver }
        | C::AirPlayBusy { receiver }
        | C::AirPlayNotPairing { receiver }
        | C::AirPlayFull { receiver }
        | C::AirPlayUnreachable { receiver }
        | C::AirPlayHomeOnly { receiver }
        | C::AirPlayAdminsOnly { receiver }
        | C::AirPlayOwnerOnly { receiver } => format!("{class}.{receiver}"),
        C::PersonLookupFailed { person } => format!("{class}.{person}"),
        C::CatalogAnswerUnreadable { catalog } => format!("{class}.{catalog}"),
        C::CatalogLookupFailed { catalog, failure } => {
            let failure = serde_json::to_string(&failure).expect("a lookup failure serializes");
            format!("{class}.{failure}.{catalog}")
        }
        C::GroupingBlocked(reason) => format!("{class}.{}", block_column(reason)),
        C::InvalidEdit(reason) => format!("{class}.{}", edit_column(reason)),
        C::Storage(failure) | C::S3VersioningUnknown(failure) => {
            format!("{class}.{}", storage_failure_json(&failure))
        }
        C::StorageCheck { check, failure } => {
            format!("{class}.{}.{}", check_column(check), storage_failure_json(&failure))
        }
        C::S3VersioningUnsupported(state) => format!("{class}.{}", versioning_column(state)),
        C::ReplacementUnfinished(by) => {
            format!("{class}.{}", serde_json::to_string(&by).expect("a replacing call serializes"))
        }
        C::SignedOut(provider) => {
            format!("{class}.{}", serde_json::to_string(&provider).expect("a provider serializes"))
        }
        C::UnfinishedInstallationUnreadable { library_id } => format!("{class}.{library_id}"),
        _ => class.to_string(),
    }
}

fn storage_failure_json(failure: &coven::StorageFailure) -> String {
    serde_json::to_string(failure).expect("storage failure serializes")
}

fn check_column(value: coven::StorageCheck) -> &'static str {
    match value {
        coven::StorageCheck::Create => "Create",
        coven::StorageCheck::CreateOnce => "CreateOnce",
        coven::StorageCheck::ConditionalReplace => "ConditionalReplace",
        coven::StorageCheck::Read => "Read",
        coven::StorageCheck::ReadRange => "ReadRange",
        coven::StorageCheck::List => "List",
        coven::StorageCheck::Delete => "Delete",
        coven::StorageCheck::MultipartCreateOnce => "MultipartCreateOnce",
        coven::StorageCheck::PublicationTime => "PublicationTime",
        coven::StorageCheck::Behavior => "Behavior",
    }
}
fn check_of(value: &str) -> Option<coven::StorageCheck> {
    Some(match value {
        "Create" => coven::StorageCheck::Create,
        "CreateOnce" => coven::StorageCheck::CreateOnce,
        "ConditionalReplace" => coven::StorageCheck::ConditionalReplace,
        "Read" => coven::StorageCheck::Read,
        "ReadRange" => coven::StorageCheck::ReadRange,
        "List" => coven::StorageCheck::List,
        "Delete" => coven::StorageCheck::Delete,
        "MultipartCreateOnce" => coven::StorageCheck::MultipartCreateOnce,
        "PublicationTime" => coven::StorageCheck::PublicationTime,
        "Behavior" => coven::StorageCheck::Behavior,
        _ => return None,
    })
}
fn versioning_column(value: coven::S3BucketVersioning) -> &'static str {
    match value {
        coven::S3BucketVersioning::Disabled => "Disabled",
        coven::S3BucketVersioning::Enabled => "Enabled",
        coven::S3BucketVersioning::Suspended => "Suspended",
        coven::S3BucketVersioning::Unavailable => "Unavailable",
    }
}
fn versioning_of(value: &str) -> Option<coven::S3BucketVersioning> {
    Some(match value {
        "Disabled" => coven::S3BucketVersioning::Disabled,
        "Enabled" => coven::S3BucketVersioning::Enabled,
        "Suspended" => coven::S3BucketVersioning::Suspended,
        "Unavailable" => coven::S3BucketVersioning::Unavailable,
        _ => return None,
    })
}

/// The category that `column` stores, as [`category_column`] wrote it. `Err`
/// is the text that no category is stored as, with why when a value in it
/// didn't parse.
pub fn category_of(column: &str) -> Result<UiErrorCategory, String> {
    use super::UiErrorClass as K;
    use GroupingBlockReason as B;
    use UiErrorCategory as C;
    let unreadable = || column.to_string();
    let unreadable_because = |error: &dyn std::fmt::Display| format!("{column}: {error}");
    let (name, stored) = match column.split_once('.') {
        Some((name, stored)) => (name, Some(stored)),
        None => (column, None),
    };
    let class = K::named(name).ok_or_else(unreadable)?;
    let Some(stored) = stored else {
        return UiErrorCategory::plain(class).ok_or_else(unreadable);
    };
    Ok(match class {
        K::GroupingBlocked => C::GroupingBlocked(
            [
                B::SourceChanged,
                B::SourceGone,
                B::FolderFilesTaken,
                B::FolderFilesContested,
                B::FolderFilesDownloading,
            ]
            .into_iter()
            .find(|reason| block_column(*reason) == stored)
            .ok_or_else(unreadable)?,
        ),
        K::InvalidEdit => C::InvalidEdit(
            [
                EditValidationError::EmptyAlbumTitle,
                EditValidationError::NoAlbumPerson,
                EditValidationError::EmptyPersonName,
                EditValidationError::InvalidYear,
            ]
            .into_iter()
            .find(|reason| edit_column(*reason) == stored)
            .ok_or_else(unreadable)?,
        ),
        K::Storage => {
            C::Storage(serde_json::from_str(stored).map_err(|error| unreadable_because(&error))?)
        }
        K::StorageCheck => {
            let (check, failure) = stored.split_once('.').ok_or_else(unreadable)?;
            C::StorageCheck {
                check: check_of(check).ok_or_else(unreadable)?,
                failure: serde_json::from_str(failure)
                    .map_err(|error| unreadable_because(&error))?,
            }
        }
        K::S3VersioningUnknown => C::S3VersioningUnknown(
            serde_json::from_str(stored).map_err(|error| unreadable_because(&error))?,
        ),
        K::S3VersioningUnsupported => {
            C::S3VersioningUnsupported(versioning_of(stored).ok_or_else(unreadable)?)
        }
        K::ReplacementUnfinished => C::ReplacementUnfinished(
            serde_json::from_str(stored).map_err(|error| unreadable_because(&error))?,
        ),
        K::SignedOut => {
            C::SignedOut(serde_json::from_str(stored).map_err(|error| unreadable_because(&error))?)
        }
        K::UnfinishedInstallationUnreadable => {
            C::UnfinishedInstallationUnreadable { library_id: stored.to_owned() }
        }
        K::TiedMediums => C::TiedMediums {
            sides: stored
                .split('.')
                .map(|side| match side.split_once(':') {
                    Some(("side", side_letter)) => {
                        Ok(SideHeading::Sided { side_letter: side_letter.to_owned() })
                    }
                    Some(("disc", disc)) => disc
                        .parse()
                        .map(|disc| SideHeading::Disc { disc })
                        .map_err(|error| unreadable_because(&error)),
                    _ => Err(unreadable()),
                })
                .collect::<Result<_, _>>()?,
        },
        K::AirPlayBackOff => {
            let (seconds, receiver) = stored.split_once('.').ok_or_else(unreadable)?;
            C::AirPlayBackOff {
                receiver: receiver.to_owned(),
                seconds: seconds.parse().map_err(|error| unreadable_because(&error))?,
            }
        }
        K::AirPlayPairingFailed => C::AirPlayPairingFailed { receiver: stored.to_owned() },
        K::AirPlayLockedOut => C::AirPlayLockedOut { receiver: stored.to_owned() },
        K::AirPlayBusy => C::AirPlayBusy { receiver: stored.to_owned() },
        K::AirPlayNotPairing => C::AirPlayNotPairing { receiver: stored.to_owned() },
        K::AirPlayFull => C::AirPlayFull { receiver: stored.to_owned() },
        K::AirPlayUnreachable => C::AirPlayUnreachable { receiver: stored.to_owned() },
        K::AirPlayHomeOnly => C::AirPlayHomeOnly { receiver: stored.to_owned() },
        K::AirPlayAdminsOnly => C::AirPlayAdminsOnly { receiver: stored.to_owned() },
        K::AirPlayOwnerOnly => C::AirPlayOwnerOnly { receiver: stored.to_owned() },
        K::PersonLookupFailed => C::PersonLookupFailed { person: stored.to_owned() },
        K::CatalogAnswerUnreadable => C::CatalogAnswerUnreadable { catalog: stored.to_owned() },
        K::CatalogLookupFailed => {
            let (failure, catalog) = stored.split_once('.').ok_or_else(unreadable)?;
            C::CatalogLookupFailed {
                catalog: catalog.to_owned(),
                failure: serde_json::from_str(failure)
                    .map_err(|error| unreadable_because(&error))?,
            }
        }
        K::MetadataTrackCount => {
            let (folder_tracks, release_tracks) = stored.split_once('.').ok_or_else(unreadable)?;
            C::MetadataTrackCount {
                folder_tracks: folder_tracks.parse().map_err(|error| unreadable_because(&error))?,
                release_tracks: release_tracks
                    .parse()
                    .map_err(|error| unreadable_because(&error))?,
            }
        }
        _ => return Err(unreadable()),
    })
}

#[cfg(test)]
#[path = "column_tests.rs"]
mod tests;
