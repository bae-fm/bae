import BaeKit
import Foundation

extension BridgeSyncShown {
    /// Why the state is what it is, in the person's language and this Mac's
    /// terms, at `now`.
    public func causeLine(now: Date) -> String? {
        cause?.macLine(now: now)
    }
}

extension BridgeSyncCause {
    /// That another copy of bae replaced this Mac, which the reset screen
    /// says too.
    public static var macReplacedLine: String {
        String(
            localized: "Another copy of bae replaced this Mac in the library.",
            comment:
                "Sync page and reset screen, after another copy of bae took this Mac's place in the library."
        )
    }

    /// Core's words for the cause, but for those that name the device: the
    /// Mac words those, with the keychain where the saved keys live. A moment
    /// is worded as it reads at `now`.
    public func macLine(now: Date) -> String {
        switch self {
        case .message(let message, _):
            message.localizedLine
        case .awaitingFreshCopy:
            Self.macFreshCopyLine
        case .offline(unsentChanges: false):
            Self.macOfflineLine
        case .offline(unsentChanges: true):
            Self.macOfflineUnsentLine
        case .computerNotReached(let computer, let since, let unsentChanges):
            Self.macNotReachedLine(
                computer,
                since: since,
                unsentChanges: unsentChanges,
                now: now
            )
        case .localNetworkOff(let computer):
            Self.macLocalNetworkOffLine(computer)
        case .notReachable:
            Self.macNotReachableLine
        case .sharedCopyMissing:
            Self.macSharedCopyMissingLine
        case .sharedCopyRefused:
            Self.macSharedCopyRefusedLine
        case .noAccess(let provider):
            provider.macNoAccessLine
        case .clockWrong:
            Self.macClockWrongLine
        case .removed(removal: .device):
            Self.macDeviceRemovedLine
        case .removed(removal: .member):
            Self.macMemberRemovedLine
        case .deviceDiskFull:
            Self.macDiskFullLine
        case .deviceReplaced:
            Self.macReplacedLine
        case .deviceKeysUnreadable:
            Self.macKeysUnreadableLine
        case .baeProblemOnDevice:
            Self.macBaeProblemLine
        case .enterNewRestoreCode(let madeOn):
            Self.macNewRestoreCodeLine(madeOn: madeOn)
        case .signedOut(let provider):
            provider.macSignedOutLine
        case .iCloudAccountRefused:
            Self.macICloudRefusedLine
        }
    }
}

extension BridgeSyncCause {
    /// That this Mac waits for another device to save a copy of the library.
    private static var macFreshCopyLine: String {
        String(
            localized:
                "This Mac needs a fresh copy of the library from your other devices, so nothing comes in or goes out. Open bae on one of them so it can save one.",
            comment:
                "Sync status line while this Mac needs a fresh copy of the library that another of the person's devices has yet to save."
        )
    }

    /// When an offline Mac syncs again.
    private static var macOfflineLine: String {
        String(
            localized: "Syncing resumes when this Mac reconnects.",
            comment:
                "Sync status line while this Mac cannot reach the storage provider, with no changes waiting to go out."
        )
    }

    /// When an offline Mac syncs again, and that its changes wait here.
    private static var macOfflineUnsentLine: String {
        String(
            localized:
                "Syncing resumes when this Mac reconnects. Your changes stay here until then.",
            comment:
                "Sync status line while this Mac cannot reach the storage provider and has changes waiting to go out."
        )
    }

    /// That the computer that keeps the library does not answer, since when,
    /// what this Mac plays until it does, and what waits here to go out.
    private static func macNotReachedLine(
        _ computer: String,
        since: Date?,
        unsentChanges: Bool,
        now: Date
    ) -> String {
        [
            BridgeMessage
                .computerNotReached(computer, since: since, now: now)
                .localizedLine,
            String(
                localized: "Until it answers, this Mac plays what it has.",
                comment:
                    "Sync status line while the computer that keeps the library does not answer this Mac."
            ),
            unsentChanges
                ? localizedCoreString(
                    "core.sync.cause.unsent_until_it_answers"
                ) : nil,
        ]
        .compactMap { $0 }
        .joined(separator: " ")
    }

    /// That the system refuses bae the local network, and where to allow it.
    private static func macLocalNetworkOffLine(
        _ computer: String
    ) -> String {
        [
            BridgeMessage.localNetworkOff(computer).localizedLine,
            String(
                localized:
                    "Turn on Local Network for bae in System Settings.",
                comment:
                    "Sync status line while macOS refuses bae the local network."
            ),
        ]
        .joined(separator: " ")
    }

    /// That this Mac, which keeps the library, serves no device.
    private static var macNotReachableLine: String {
        String(
            localized: "Devices cannot connect to this Mac.",
            comment:
                "Sync status line on the Mac that keeps the library, while it serves no device."
        )
    }

    /// That the library's shared copy is gone, and where to find it.
    private static var macSharedCopyMissingLine: String {
        String(
            localized:
                "The library’s shared copy is gone from this Mac. Put its folder back from the Trash or a backup.",
            comment:
                "Sync failed on the Mac that keeps the library: the folder with the library's shared copy is gone."
        )
    }

    /// That macOS refuses bae the library's shared copy, and what to check.
    private static var macSharedCopyRefusedLine: String {
        String(
            localized:
                "bae cannot read or change the shared copy on this Mac. Check the permissions of its folder.",
            comment:
                "Sync failed on the Mac that keeps the library: macOS refuses bae the folder with the library's shared copy."
        )
    }

    /// Why the storage service refuses requests, and where to set the clock.
    private static var macClockWrongLine: String {
        String(
            localized:
                "The storage service refuses this Mac’s requests because its clock is off. Set the date and time automatically in System Settings.",
            comment:
                "Sync status line while the storage service refuses this Mac's requests because its clock is off."
        )
    }

    /// That an admin removed this Mac, and how to reconnect.
    private static var macDeviceRemovedLine: String {
        String(
            localized:
                "An admin removed this Mac from the library, so it no longer syncs. To reconnect, add this Mac from one of your other devices.",
            comment:
                "Sync status line after an admin removed this Mac from the library."
        )
    }

    /// That an admin removed the person, and how to reconnect.
    private static var macMemberRemovedLine: String {
        String(
            localized:
                "An admin removed you from the library, so this Mac no longer syncs. To reconnect, ask an admin to re-add you.",
            comment:
                "Sync status line on this Mac after an admin removed the person from the library."
        )
    }

    /// That this Mac has no space left.
    private static var macDiskFullLine: String {
        String(
            localized:
                "There is no space left on this Mac. Free some space and bae will try again.",
            comment:
                "Sync failed: the Mac's disk is full; bae retries once there is room."
        )
    }

    /// That bae cannot read its saved keys, and what to do.
    private static var macKeysUnreadableLine: String {
        String(
            localized:
                "bae cannot read its keys while the keychain is locked. Unlock it to keep syncing.",
            comment:
                "Sync failed: the keychain holding bae's saved keys can't be read while it is locked."
        )
    }

    /// That bae ran into a problem of its own on this Mac.
    private static var macBaeProblemLine: String {
        String(
            localized:
                "bae ran into a problem on this Mac. If it does not clear, restart bae.",
            comment:
                "Sync failed: bae ran into a problem of its own on this Mac."
        )
    }

    /// Which device made the new restore code, and what entering it loses.
    private static func macNewRestoreCodeLine(
        madeOn: BridgeMessage?
    ) -> String {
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
    }

    /// Where to sign in to iCloud.
    private static var macICloudRefusedLine: String {
        String(
            localized:
                "Your changes stay on this Mac until you sign in to iCloud in System Settings.",
            comment:
                "Sync status line while iCloud refuses this Mac's account: the person signs in from System Settings."
        )
    }
}

extension BridgeCloudProvider {
    /// Why this Mac can't reach the library, and whom to ask. An S3 library
    /// names its storage and no provider.
    fileprivate var macNoAccessLine: String {
        switch self {
        case .dropbox, .oneDrive, .cloudKit, .storageService:
            String(
                localized:
                    "This Mac can no longer reach the library in \(displayName). Ask the person who shared it to give you access again.",
                comment:
                    "Sync status line while the account of this Mac may not use the library (%@ is the storage provider's name)."
            )
        case .s3:
            String(
                localized:
                    "This Mac can no longer reach the library in S3 storage. Ask the person who shared it to give you access again.",
                comment:
                    "Sync status line while this Mac's access key may not use the S3 library."
            )
        case .ownComputer:
            localizedCoreString("core.error.storage.not_admitted")
        }
    }

    /// What happens to this Mac's changes while it is signed out of the
    /// provider. A library on S3, on a computer or at bae cloud has no
    /// sign-in, so its line names none.
    fileprivate var macSignedOutLine: String {
        switch self {
        case .dropbox, .oneDrive, .cloudKit:
            String(
                localized:
                    "Your changes stay on this Mac until you sign in to \(displayName) again.",
                comment:
                    "Sync status line while this Mac is signed out of Dropbox, OneDrive or iCloud (%@ is its name): what this Mac changed waits here until the person signs in again."
            )
        case .s3, .ownComputer, .storageService:
            String(
                localized: "Your changes stay on this Mac.",
                comment:
                    "Sync status line while S3 storage refuses this Mac's access key: what this Mac changed waits here until the person signs in again."
            )
        }
    }
}
