import BaeKit
import Foundation

extension BridgeSyncShown {
    /// Why the state is what it is, in the person's language and an
    /// iPhone's terms.
    var iosCauseLine: String? {
        cause?.iosLine
    }
}

extension BridgeSyncCause {
    /// Core's words for the cause, but for those that name the device, which
    /// the iPhone words as Android does.
    fileprivate var iosLine: String {
        switch self {
        case .message(let message, _):
            message.localizedLine
        case .awaitingFreshCopy:
            String(
                localized:
                    "This device needs a fresh copy of the library from your other devices, so nothing comes in or goes out. Open bae on one of them so it can save one.",
                comment:
                    "Sync status line while this iPhone needs a fresh copy of the library that another of the person's devices has yet to save."
            )
        case .offline(unsentChanges: false):
            String(
                localized: "Syncing resumes when this device reconnects.",
                comment:
                    "Sync status line while this iPhone cannot reach the storage provider, with no changes waiting to go out."
            )
        case .offline(unsentChanges: true):
            String(
                localized:
                    "Syncing resumes when this device reconnects. Your changes stay here until then.",
                comment:
                    "Sync status line while this iPhone cannot reach the storage provider and has changes waiting to go out."
            )
        case .deviceDiskFull:
            String(
                localized: "This device is out of space. Free some up and bae will try again.",
                comment:
                    "Sync failed: this iPhone's storage is full; bae retries once there is room."
            )
        case .deviceReplaced:
            String(
                localized: "Another copy of bae replaced this device in the library.",
                comment:
                    "Sync page, after another copy of bae took this iPhone's place in the library."
            )
        case .deviceKeysUnreadable:
            String(
                localized: "bae could not read its saved keys on this device.",
                comment: "Sync failed: bae can't read the keys it saved on this iPhone."
            )
        case .baeProblemOnDevice:
            String(
                localized:
                    "bae ran into a problem on this device. If it does not clear, restart bae.",
                comment:
                    "Sync failed: bae ran into a problem of its own on this iPhone."
            )
        case .enterNewRestoreCode(let madeOn):
            [
                madeOn?.localizedLine,
                String(
                    localized:
                        "Enter the new restore code to restore the library on this device. The restore discards any changes this device has not sent.",
                    comment:
                        "Sync status line after another of the person's devices made a new restore code: entering it restores the library on this iPhone, and the restore loses what this iPhone had not sent."
                ),
            ]
            .compactMap { $0 }
            .joined(separator: " ")
        case .signedOut(let provider):
            provider.iosSignedOutLine
        case .iCloudAccountRefused:
            String(
                localized: "Sign in to iCloud in Settings to keep syncing.",
                comment:
                    "Sync status line while iCloud refuses this iPhone's account: the person signs in from the Settings app."
            )
        }
    }
}

extension BridgeCloudProvider {
    /// What to say while this iPhone is signed out of the provider. An S3
    /// library has no sign-in, so its line names none.
    fileprivate var iosSignedOutLine: String {
        switch self {
        case .dropbox, .oneDrive, .cloudKit:
            String(
                localized:
                    "Your changes stay on this device until you sign in to \(displayName) again.",
                comment:
                    "Sync status line while this iPhone is signed out of Dropbox, OneDrive or iCloud (%@ is its name): what this iPhone changed waits here until the person signs in again."
            )
        case .s3:
            String(
                localized: "Your changes stay on this device.",
                comment:
                    "Sync status line while S3 storage refuses this iPhone's access key: what this iPhone changed waits here until the person signs in again."
            )
        }
    }
}
