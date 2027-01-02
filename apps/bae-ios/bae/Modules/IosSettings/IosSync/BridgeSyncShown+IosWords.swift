import BaeKit
import Foundation

extension BridgeSyncShown {
    /// Why the state is what it is, in the person's language and an
    /// iPhone's terms, at `now`.
    func iosCauseLine(now: Date) -> String? {
        cause?.iosLine(now: now)
    }
}

extension BridgeSyncCause {
    /// Core's words for the cause, but for those that name the device, which
    /// the iPhone words as Android does. A moment is worded as it reads at
    /// `now`.
    fileprivate func iosLine(now: Date) -> String {
        switch self {
        case .message(let message, _):
            message.localizedLine
        case .awaitingFreshCopy:
            Self.iosFreshCopyLine
        case .offline(unsentChanges: false):
            Self.iosOfflineLine
        case .offline(unsentChanges: true):
            Self.iosOfflineUnsentLine
        case .computerNotReached(let computer, let since, let unsentChanges):
            Self.iosNotReachedLine(
                computer,
                since: since,
                unsentChanges: unsentChanges,
                now: now
            )
        case .localNetworkOff(let computer):
            Self.iosLocalNetworkOffLine(computer)
        case .noAccess(let provider):
            provider.iosNoAccessLine
        case .clockWrong:
            Self.iosClockWrongLine
        case .removed(removal: .device):
            Self.iosDeviceRemovedLine
        case .removed(removal: .member):
            Self.iosMemberRemovedLine
        case .deviceDiskFull:
            Self.iosDiskFullLine
        case .deviceReplaced:
            Self.iosReplacedLine
        case .deviceKeysUnreadable:
            Self.iosKeysUnreadableLine
        // The three causes of a computer that keeps the library: no iPhone
        // keeps one.
        case .baeProblemOnDevice, .notReachable, .sharedCopyMissing, .sharedCopyRefused:
            Self.iosBaeProblemLine
        case .enterNewRestoreCode(let madeOn):
            Self.iosNewRestoreCodeLine(madeOn: madeOn)
        case .signedOut(let provider):
            provider.iosSignedOutLine
        case .iCloudAccountRefused:
            Self.iosICloudRefusedLine
        }
    }
}

extension BridgeSyncCause {
    /// That this iPhone waits for another device to save a copy of the library.
    private static var iosFreshCopyLine: String {
        String(
            localized:
                "This device needs a fresh copy of the library from your other devices, so nothing comes in or goes out. Open bae on one of them so it can save one.",
            comment:
                "Sync status line while this iPhone needs a fresh copy of the library that another of the person's devices has yet to save."
        )
    }

    /// When an offline iPhone syncs again.
    private static var iosOfflineLine: String {
        String(
            localized: "Syncing resumes when this device reconnects.",
            comment:
                "Sync status line while this iPhone cannot reach the storage provider, with no changes waiting to go out."
        )
    }

    /// When an offline iPhone syncs again, and that its changes wait here.
    private static var iosOfflineUnsentLine: String {
        String(
            localized:
                "Syncing resumes when this device reconnects. Your changes stay here until then.",
            comment:
                "Sync status line while this iPhone cannot reach the storage provider and has changes waiting to go out."
        )
    }

    /// That the computer that keeps the library does not answer, since when,
    /// what this iPhone plays until it does, and what waits here to go out.
    private static func iosNotReachedLine(
        _ computer: String,
        since: Date?,
        unsentChanges: Bool,
        now: Date
    ) -> String {
        [
            BridgeMessage.computerNotReached(computer, since: since, now: now)
                .localizedLine,
            String(
                localized: "Until it answers, this device plays what it has.",
                comment:
                    "Sync status line while the computer that keeps the library does not answer this iPhone."
            ),
            unsentChanges
                ? localizedCoreString("core.sync.cause.unsent_until_it_answers") : nil,
        ]
        .compactMap { $0 }
        .joined(separator: " ")
    }

    /// That the system refuses bae the local network, and where to allow it.
    private static func iosLocalNetworkOffLine(
        _ computer: String
    ) -> String {
        [
            BridgeMessage.localNetworkOff(computer).localizedLine,
            String(
                localized: "Turn on Local Network for bae in Settings.",
                comment: "Sync status line while iOS refuses bae the local network."
            ),
        ]
        .joined(separator: " ")
    }

    /// Why the storage service refuses requests, and where to set the clock.
    private static var iosClockWrongLine: String {
        String(
            localized:
                "The storage service refuses this device’s requests because its clock is off. Set the date and time automatically in Settings.",
            comment:
                "Sync status line while the storage service refuses this iPhone's requests because its clock is off."
        )
    }

    /// That an admin removed this iPhone, and how to reconnect.
    private static var iosDeviceRemovedLine: String {
        String(
            localized:
                "An admin removed this device from the library, so it no longer syncs. To reconnect, add this device from one of your other devices.",
            comment:
                "Sync status line after an admin removed this iPhone from the library."
        )
    }

    /// That an admin removed the person, and how to reconnect.
    private static var iosMemberRemovedLine: String {
        String(
            localized:
                "An admin removed you from the library, so this device no longer syncs. To reconnect, ask an admin to re-add you.",
            comment:
                "Sync status line on this iPhone after an admin removed the person from the library."
        )
    }

    /// That this iPhone has no space left.
    private static var iosDiskFullLine: String {
        String(
            localized: "This device is out of space. Free some up and bae will try again.",
            comment:
                "Sync failed: this iPhone's storage is full; bae retries once there is room."
        )
    }

    /// That another copy of bae replaced this iPhone in the library.
    private static var iosReplacedLine: String {
        String(
            localized: "Another copy of bae replaced this device in the library.",
            comment:
                "Sync page, after another copy of bae took this iPhone's place in the library."
        )
    }

    /// That bae cannot read its saved keys, and what to do.
    private static var iosKeysUnreadableLine: String {
        String(
            localized: "bae could not read its saved keys on this device. Restart bae.",
            comment: "Sync failed: bae can't read the keys it saved on this iPhone."
        )
    }

    /// That bae ran into a problem of its own on this iPhone.
    private static var iosBaeProblemLine: String {
        String(
            localized:
                "bae ran into a problem on this device. If it does not clear, restart bae.",
            comment:
                "Sync failed: bae ran into a problem of its own on this iPhone."
        )
    }

    /// Which device made the new restore code, and what entering it loses.
    private static func iosNewRestoreCodeLine(
        madeOn: BridgeMessage?
    ) -> String {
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
    }

    /// Where to sign in to iCloud.
    private static var iosICloudRefusedLine: String {
        String(
            localized: "Sign in to iCloud in Settings to keep syncing.",
            comment:
                "Sync status line while iCloud refuses this iPhone's account: the person signs in from the Settings app."
        )
    }
}

extension BridgeCloudProvider {
    /// Why this iPhone can't reach the library, and whom to ask. An S3
    /// library names its storage and no provider.
    fileprivate var iosNoAccessLine: String {
        switch self {
        case .dropbox, .oneDrive, .cloudKit, .storageService:
            String(
                localized:
                    "This device can no longer reach the library in \(displayName). Ask the person who shared it to give you access again.",
                comment:
                    "Sync status line while the account of this iPhone may not use the library (%@ is the storage provider's name)."
            )
        case .s3:
            String(
                localized:
                    "This device can no longer reach the library in S3 storage. Ask the person who shared it to give you access again.",
                comment:
                    "Sync status line while this iPhone's access key may not use the S3 library."
            )
        case .ownComputer:
            localizedCoreString("core.error.storage.not_admitted")
        }
    }

    /// What to say while this iPhone is signed out of the provider. A library
    /// on S3, on a computer or at bae cloud has no sign-in, so its line names
    /// none.
    fileprivate var iosSignedOutLine: String {
        switch self {
        case .dropbox, .oneDrive, .cloudKit:
            String(
                localized:
                    "Your changes stay on this device until you sign in to \(displayName) again.",
                comment:
                    "Sync status line while this iPhone is signed out of Dropbox, OneDrive or iCloud (%@ is its name): what this iPhone changed waits here until the person signs in again."
            )
        case .s3, .ownComputer, .storageService:
            String(
                localized: "Your changes stay on this device.",
                comment:
                    "Sync status line while S3 storage refuses this iPhone's access key: what this iPhone changed waits here until the person signs in again."
            )
        }
    }
}
