use std::time::{Duration, SystemTime};

use bae_bridge_shared::{
    BridgeCloudProvider, BridgeCountdown, BridgeMessage, BridgeSyncCause, BridgeSyncFix,
    BridgeSyncRemoval, BridgeSyncShown, BridgeSyncTone,
};

use super::{strings, CountdownWords, LastSyncedWords, StatusTone, StatusWords, SyncWords};

fn shown(status_key: &str) -> BridgeSyncShown {
    BridgeSyncShown {
        status: BridgeMessage::plain(status_key),
        short_status: BridgeMessage::plain(status_key),
        tone: BridgeSyncTone::Warning,
        cause: None,
        fix: None,
        last_synced: None,
    }
}

#[test]
fn a_state_is_worded_from_cores_keys() {
    let strings = strings("en-US");
    let now = SystemTime::UNIX_EPOCH + Duration::from_secs(1_000_000);
    let resumes = now + Duration::from_secs(42);
    let shown = BridgeSyncShown {
        cause: Some(BridgeSyncCause::Message {
            message: BridgeMessage {
                key: "core.sync.cause.provider_wait".into(),
                args: vec![bae_bridge_shared::BridgeMessageArg::new("provider", "Dropbox".into())],
            },
            countdown: Some(BridgeCountdown {
                key: "core.sync.cause.provider_wait.countdown".into(),
                until: resumes,
            }),
        }),
        last_synced: Some(now - Duration::from_secs(7_200)),
        ..shown("core.sync.status.waiting_to_sync")
    };

    assert_eq!(shown.status_line(&strings), "Waiting to sync");
    assert_eq!(shown.status_tone(), StatusTone::Warning);
    assert_eq!(
        shown.cause_line(now, None, &strings).as_deref(),
        Some("Dropbox asked bae to slow down.")
    );
    let countdown = shown.cause_countdown().expect("a provider's wait counts down");
    assert_eq!(countdown.until, resumes);
    assert_eq!(countdown.line_with_seconds(42, &strings), "Resuming in 42 seconds.");
    assert_eq!(countdown.line_with_seconds(1, &strings), "Resuming in 1 second.");
    assert_eq!(shown.last_synced_line(now, &strings).as_deref(), Some("2 hours ago"));
}

#[test]
fn a_sign_out_says_only_signed_out_where_room_is_short() {
    let strings = strings("en-US");
    let shown = BridgeSyncShown {
        short_status: BridgeMessage::plain("core.sync.status.signed_out"),
        ..shown("core.sync.status.signed_out_dropbox")
    };
    assert_eq!(shown.status_line(&strings), "Signed out of Dropbox");
    assert_eq!(shown.short_status_line(&strings), "Signed out");
}

#[test]
fn a_cause_with_no_moment_has_no_countdown() {
    let shown = BridgeSyncShown {
        cause: Some(BridgeSyncCause::DeviceDiskFull),
        fix: Some(BridgeSyncFix::RetryNow),
        ..shown("core.sync.syncing")
    };
    assert!(shown.cause_countdown().is_none());
}

#[test]
fn an_update_needed_says_another_device_uses_a_newer_bae() {
    let shown = BridgeSyncShown {
        cause: Some(BridgeSyncCause::Message {
            message: BridgeMessage { key: "core.sync.cause.update_bae".into(), args: Vec::new() },
            countdown: None,
        }),
        ..shown("core.sync.status.update_needed")
    };
    assert_eq!(
        shown.cause_line(SystemTime::now(), None, &strings("en-US")).as_deref(),
        Some("Another device uses a newer bae. Update this one to keep syncing with it.")
    );
}

/// The line of a cause that names this computer.
fn computer_line(cause: BridgeSyncCause) -> String {
    let shown = BridgeSyncShown { cause: Some(cause), ..shown("core.sync.status.waiting_to_sync") };
    shown
        .cause_line(SystemTime::now(), None, &strings("en-US"))
        .expect("a cause has a line")
        .into_owned()
}

#[test]
fn a_wait_for_a_fresh_copy_says_what_to_open() {
    assert_eq!(
        computer_line(BridgeSyncCause::AwaitingFreshCopy),
        "This computer needs a fresh copy of the library from your other devices, so nothing comes \
         in or goes out. Open bae on one of them so it can save one."
    );
}

#[test]
fn offline_says_when_syncing_resumes_and_what_stays() {
    assert_eq!(
        computer_line(BridgeSyncCause::Offline { unsent_changes: false }),
        "Syncing resumes when this computer reconnects."
    );
    assert_eq!(
        computer_line(BridgeSyncCause::Offline { unsent_changes: true }),
        "Syncing resumes when this computer reconnects. Your changes stay here until then."
    );
}

#[test]
fn lost_access_names_the_provider_and_whom_to_ask() {
    assert_eq!(
        computer_line(BridgeSyncCause::NoAccess { provider: BridgeCloudProvider::OneDrive }),
        "This computer can no longer reach the library in OneDrive. Ask the person who shared it \
         to give you access again."
    );
    assert_eq!(
        computer_line(BridgeSyncCause::NoAccess { provider: BridgeCloudProvider::S3 }),
        "This computer can no longer reach the library in S3 storage. Ask the person who shared \
         it to give you access again."
    );
}

#[test]
fn a_wrong_clock_says_where_to_set_it() {
    assert_eq!(
        computer_line(BridgeSyncCause::ClockWrong),
        "The storage service refuses this computer’s requests because its clock is off. Set the \
         date and time automatically in the system’s settings."
    );
}

#[test]
fn a_removal_says_who_was_removed_and_how_to_reconnect() {
    assert_eq!(
        computer_line(BridgeSyncCause::Removed { removal: BridgeSyncRemoval::Device }),
        "An admin removed this computer from the library, so it no longer syncs. To reconnect, \
         add this computer from one of your other devices."
    );
    assert_eq!(
        computer_line(BridgeSyncCause::Removed { removal: BridgeSyncRemoval::Member }),
        "An admin removed you from the library, so this computer no longer syncs. To reconnect, \
         ask an admin to re-add you."
    );
}

#[test]
fn a_full_disk_is_worded_for_the_computer() {
    assert_eq!(
        computer_line(BridgeSyncCause::DeviceDiskFull),
        "There is no space left on this computer. Free some space and bae will try again."
    );
}

#[test]
fn a_replaced_computer_is_said_to_be_replaced() {
    assert_eq!(
        computer_line(BridgeSyncCause::DeviceReplaced),
        "Another copy of bae replaced this computer in the library."
    );
}

#[test]
fn unreadable_keys_name_the_system_keyring() {
    assert_eq!(
        computer_line(BridgeSyncCause::DeviceKeysUnreadable),
        "The system keyring is locked. Unlock it to keep syncing."
    );
}

#[test]
fn a_problem_of_baes_is_worded_for_the_computer() {
    assert_eq!(
        computer_line(BridgeSyncCause::BaeProblemOnDevice),
        "bae ran into a problem on this computer. If it does not clear, restart bae."
    );
}

#[test]
fn the_causes_of_a_kept_library_are_worded() {
    assert_eq!(
        computer_line(BridgeSyncCause::LocalNetworkOff { computer: "Ana’s Mac".into() }),
        "bae cannot look for Ana’s Mac on your local network."
    );
    assert_eq!(
        computer_line(BridgeSyncCause::NotReachable),
        "Devices cannot connect to this computer."
    );
    assert_eq!(
        computer_line(BridgeSyncCause::SharedCopyMissing),
        "The library’s shared copy is gone from this computer. Put its folder back from the Trash \
         or a backup."
    );
}

#[test]
fn a_new_restore_code_says_what_the_computer_loses() {
    assert_eq!(
        computer_line(BridgeSyncCause::EnterNewRestoreCode { made_on: None }),
        "Enter the new restore code to restore the library on this computer. You will lose \
         changes this computer has not sent."
    );
}

#[test]
fn a_new_restore_code_names_the_device_that_made_it() {
    let strings = strings("en-US");
    let made_on = bae_bridge_shared::BridgeMessage {
        key: "core.sync.cause.new_code_made_on".into(),
        args: vec![bae_bridge_shared::BridgeMessageArg::new("device", "iPhone".into())],
    };
    let shown = BridgeSyncShown {
        cause: Some(BridgeSyncCause::EnterNewRestoreCode { made_on: Some(made_on) }),
        ..shown("core.sync.status.waiting_to_sync")
    };

    assert_eq!(
        shown.cause_line(SystemTime::now(), None, &strings).as_deref(),
        Some(
            "You made the new code on your iPhone. Enter the new restore code to restore the \
             library on this computer. You will lose changes this computer has not sent."
        )
    );
}

#[test]
fn a_sign_out_names_the_provider_to_sign_in_to() {
    assert_eq!(
        computer_line(BridgeSyncCause::SignedOut { provider: BridgeCloudProvider::Dropbox }),
        "Your changes stay on this computer until you sign in to Dropbox again."
    );
    assert_eq!(
        computer_line(BridgeSyncCause::SignedOut { provider: BridgeCloudProvider::S3 }),
        "Your changes stay on this computer."
    );
}

#[test]
fn a_sign_in_fix_alone_gives_no_cause() {
    let shown = BridgeSyncShown {
        fix: Some(BridgeSyncFix::SignIn { provider: BridgeCloudProvider::Dropbox }),
        ..shown("core.sync.status.signed_out_dropbox")
    };
    assert_eq!(shown.cause_line(SystemTime::now(), None, &strings("en-US")), None);
}

/// The line of a computer that last answered at `since`, read at 6 PM UTC on December 31, 2026.
fn away_line(since: Option<&str>, unsent_changes: bool) -> String {
    let at = |text: &str| SystemTime::from(text.parse::<jiff::Timestamp>().unwrap());
    let cause = BridgeSyncCause::ComputerNotReached {
        computer: "Ana’s Mac".into(),
        since: since.map(at),
        unsent_changes,
    };
    let shown = BridgeSyncShown { cause: Some(cause), ..shown("core.sync.status.waiting_to_sync") };
    let now = at("2026-12-31T18:00:00Z");
    let zone = jiff::tz::TimeZone::UTC;
    let line = shown.cause_line(now, Some(&zone), &strings("en-US")).expect("a cause has a line");
    // ICU puts a narrow no-break space before AM and PM.
    line.replace('\u{202f}', " ")
}

#[test]
fn a_computer_that_does_not_answer_is_named_with_when_it_last_did() {
    let until = "Until it answers, this computer plays what it has.";
    assert_eq!(
        away_line(Some("2026-12-31T14:14:00Z"), false),
        format!(
            "Ana’s Mac has not answered since 2:14 PM. Check that it is awake and that this \
             library is open there in bae. {until}"
        )
    );
    assert!(away_line(Some("2026-12-30T14:14:00Z"), false).contains("since Dec 30. Check"));
    assert!(away_line(Some("2025-12-30T14:14:00Z"), false).contains("since Dec 30, 2025. Check"));
    assert_eq!(
        away_line(None, true),
        format!(
            "Ana’s Mac does not answer. Check that it is awake and that this library is open \
             there in bae. {until} Your changes stay here until then."
        )
    );
}
