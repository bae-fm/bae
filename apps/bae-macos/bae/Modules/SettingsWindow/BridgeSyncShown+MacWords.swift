import BaeKit
import Foundation

extension BridgeSyncShown {
    /// Why the state is what it is, in the person's language and this Mac's
    /// terms.
    public var causeLine: String? {
        // With iCloud refusing the account the person signs in from System
        // Settings. Where the fix signs in from bae, this Mac holds no sign-in
        // for the storage, so the line names no settings.
        if case .signedOut(.cloudKit)? = cause, case .signIn? = fix {
            return BridgeCloudProvider.cloudKit.macSignInAgainLine
        }
        return cause?.macLine
    }
}

extension BridgeSyncCause {
    /// Core's words for the cause, but for those that name the device: the
    /// Mac words those, with the keychain where the saved keys live.
    public var macLine: String {
        switch self {
        case .message(let message, _):
            message.localizedLine
        case .deviceDiskFull:
            String(
                localized:
                    "There is no space left on this Mac. Free some space and bae will try again.",
                comment:
                    "Sync failed: the Mac's disk is full; bae retries once there is room."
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
        }
    }
}

extension BridgeCloudProvider {
    /// What happens to this Mac's changes while it is signed out of the
    /// provider. An S3 library has no sign-in, so its line names none.
    fileprivate var macSignedOutLine: String {
        switch self {
        case .dropbox, .oneDrive:
            macSignInAgainLine
        case .s3:
            String(
                localized: "Your changes stay on this Mac.",
                comment:
                    "Sync status line while S3 storage refuses this Mac's access key: what this Mac changed waits here until the person signs in again."
            )
        case .cloudKit:
            String(
                localized:
                    "Your changes stay on this Mac until you sign in to iCloud in System Settings.",
                comment:
                    "Sync status line while this Mac is signed out of iCloud: the person signs in from System Settings."
            )
        }
    }

    /// The line of a sign-out that the person mends by signing in from bae.
    fileprivate var macSignInAgainLine: String {
        String(
            localized:
                "Your changes stay on this Mac until you sign in to \(displayName) again.",
            comment:
                "Sync status line while this Mac is signed out of Dropbox, OneDrive or iCloud (%@ is its name): what this Mac changed waits here until the person signs in again."
        )
    }
}
