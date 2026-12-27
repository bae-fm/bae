use super::*;

/// A busy database passes when asked again; a damaged one, or a refusal,
/// never does.
#[test]
fn only_a_busy_database_is_worth_retrying() {
    assert!(UiErrorCategory::DatabaseBusy.retry_can_help());
    assert!(!UiErrorCategory::DatabaseDamaged.retry_can_help());
    assert!(!UiErrorCategory::Database.retry_can_help());
}

/// The person can free space, and the same call then passes.
#[test]
fn a_full_disk_is_worth_retrying() {
    assert!(UiErrorCategory::DiskFull.retry_can_help());
}

/// A provider failure is worth retrying as coven retries it: the network
/// yes, refused credentials no.
#[test]
fn a_storage_failure_is_worth_retrying_as_coven_retries_it() {
    assert!(UiErrorCategory::Storage(coven::StorageFailure::Network).retry_can_help());
    assert!(!UiErrorCategory::Storage(coven::StorageFailure::Authentication).retry_can_help());
    // A refused sharing waits on the person who fixes their account.
    assert!(!UiErrorCategory::Storage(coven::StorageFailure::SharingRefused(
        coven::SharingRefusal::EmailUnverified
    ))
    .retry_can_help());
    assert!(!UiErrorCategory::StorageCheck {
        check: coven::StorageCheck::Create,
        failure: coven::StorageFailure::PermissionDenied,
    }
    .retry_can_help());
}

/// A grouped release waiting on a download passes once it lands; one whose
/// folder is gone waits on the person.
#[test]
fn a_grouping_block_is_worth_retrying_only_while_a_download_runs() {
    assert!(UiErrorCategory::GroupingBlocked(GroupingBlockReason::FolderFilesDownloading)
        .retry_can_help());
    assert!(!UiErrorCategory::GroupingBlocked(GroupingBlockReason::SourceGone).retry_can_help());
}

/// An AirPlay receiver that is busy pairing, asks to wait, or couldn't be
/// reached passes when asked again; one that is locked, full or not
/// accepting pairings, or whose pairing failed, answers the same way, and one
/// that plays only from some people never changes who that is.
#[test]
fn an_airplay_receiver_is_worth_retrying_only_when_the_cause_ends_by_itself() {
    use UiErrorCategory as C;
    let receiver = || "Kitchen".to_string();
    for category in [
        C::AirPlayBusy { receiver: receiver() },
        C::AirPlayBackOff { receiver: receiver(), seconds: 30 },
        C::AirPlayUnreachable { receiver: receiver() },
    ] {
        assert!(category.retry_can_help(), "{category:?}");
    }
    for category in [
        C::AirPlayPairingFailed { receiver: receiver() },
        C::AirPlayLockedOut { receiver: receiver() },
        C::AirPlayNotPairing { receiver: receiver() },
        C::AirPlayFull { receiver: receiver() },
        C::AirPlayHomeOnly { receiver: receiver() },
        C::AirPlayAdminsOnly { receiver: receiver() },
        C::AirPlayOwnerOnly { receiver: receiver() },
    ] {
        assert!(!category.retry_can_help(), "{category:?}");
    }
}

/// A person's lookup that a source could not answer passes once the source
/// answers.
#[test]
fn a_failed_person_lookup_is_worth_retrying() {
    assert!(
        UiErrorCategory::PersonLookupFailed { person: "Test Person".to_string() }.retry_can_help()
    );
}

/// A catalog that did not answer a lookup may answer the next one.
#[test]
fn a_failed_catalog_lookup_is_worth_retrying() {
    assert!(UiErrorCategory::CatalogLookupFailed {
        catalog: "MusicBrainz".to_string(),
        failure: crate::LookupFailure::Timeout,
    }
    .retry_can_help());
}

/// The same change to a playlist or an entry that is gone fails again.
#[test]
fn a_change_to_a_gone_playlist_or_entry_is_not_worth_retrying() {
    assert!(!UiErrorCategory::PlaylistGone.retry_can_help());
    assert!(!UiErrorCategory::PlaylistEntryGone.retry_can_help());
}

#[test]
fn typing_in_a_pressing_row_that_is_gone_is_not_worth_retrying() {
    assert!(!UiErrorCategory::TypedRowGone.retry_can_help());
}

/// The lookup asks Discogs again with no key until the person adds one.
#[test]
fn a_missing_discogs_key_is_not_worth_retrying() {
    assert!(!UiErrorCategory::DiscogsKeyMissing.retry_can_help());
}

/// The same call usually reads the same bytes.
#[test]
fn an_unreadable_catalog_answer_is_not_worth_retrying() {
    assert!(!UiErrorCategory::CatalogAnswerUnreadable { catalog: "MusicBrainz".to_string() }
        .retry_can_help());
}
