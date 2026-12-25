import BaeKit
import Foundation

extension BridgeSyncShown {
    /// Why the state is what it is, in the person's language and this Mac's
    /// terms.
    public var causeLine: String? {
        cause?.macLine
    }
}

extension BridgeSyncCause {
    /// Core's words for the cause, but for those that name the device: the
    /// Mac words those, with the keychain where the saved keys live.
    public var macLine: String {
        switch self {
        case .message(let message, _):
            message.localizedLine
        case .awaitingFreshCopy:
            String(
                localized:
                    "This Mac needs a fresh copy of the library from your other devices, so nothing comes in or goes out. Open bae on one of them so it can save one.",
                comment:
                    "Sync status line while this Mac needs a fresh copy of the library that another of the person's devices has yet to save."
            )
        case .offline(unsentChanges: false):
            String(
                localized: "Syncing resumes when this Mac reconnects.",
                comment:
                    "Sync status line while this Mac cannot reach the storage provider, with no changes waiting to go out."
            )
        case .offline(unsentChanges: true):
            String(
                localized:
                    "Syncing resumes when this Mac reconnects. Your changes stay here until then.",
                comment:
                    "Sync status line while this Mac cannot reach the storage provider and has changes waiting to go out."
            )
        case .deviceDiskFull:
            String(
                localized:
                    "There is no space left on this Mac. Free some space and bae will try again.",
                comment:
                    "Sync failed: the Mac's disk is full; bae retries once there is room."
            )
        case .deviceReplaced:
            String(
                localized:
                    "Another copy of bae replaced this Mac in the library.",
                comment:
                    "Sync page and reset screen, after another copy of bae took this Mac's place in the library."
            )
        case .deviceKeysUnreadable:
            String(
                localized: "The keychain is locked. Unlock it to keep syncing.",
                comment:
                    "Sync failed: the keychain holding bae's saved keys can't be read while it is locked."
            )
        case .baeProblemOnDevice:
            String(
                localized:
                    "bae ran into a problem on this Mac. If it does not clear, restart bae.",
                comment:
                    "Sync failed: bae ran into a problem of its own on this Mac."
            )
        case .enterNewRestoreCode(let madeOn):
            [
                madeOn?.localizedLine,
                String(
                    localized:
                        "Enter the new restore code to restore the library on this Mac. The restore discards any changes this Mac has not sent.",
                    comment:
                        "Sync status line after another of the person's devices made a new restore code: entering it restores the library on this Mac, and the restore loses what this Mac had not sent."
                ),
            ]
            .compactMap { $0 }
            .joined(separator: " ")
        case .signedOut(let provider):
            provider.macSignedOutLine
        case .iCloudAccountRefused:
            String(
                localized:
                    "Your changes stay on this Mac until you sign in to iCloud in System Settings.",
                comment:
                    "Sync status line while iCloud refuses this Mac's account: the person signs in from System Settings."
            )
        }
    }
}

extension BridgeCloudProvider {
    /// What happens to this Mac's changes while it is signed out of the
    /// provider. An S3 library has no sign-in, so its line names none.
    fileprivate var macSignedOutLine: String {
        switch self {
        case .dropbox, .oneDrive, .cloudKit:
            String(
                localized:
                    "Your changes stay on this Mac until you sign in to \(displayName) again.",
                comment:
                    "Sync status line while this Mac is signed out of Dropbox, OneDrive or iCloud (%@ is its name): what this Mac changed waits here until the person signs in again."
            )
        case .s3:
            String(
                localized: "Your changes stay on this Mac.",
                comment:
                    "Sync status line while S3 storage refuses this Mac's access key: what this Mac changed waits here until the person signs in again."
            )
        }
    }
}
