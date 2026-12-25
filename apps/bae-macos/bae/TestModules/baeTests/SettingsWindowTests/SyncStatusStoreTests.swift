import BaeKit
import BaeKitServices
import BaeKitStore
import FakeCore
import Foundation
import Testing

@testable import baeTestSupport

@Suite("SyncStatusStore")
struct SyncStatusStoreTests {
    /// A folder renamed at the provider reaches the screen with the next
    /// recorded-storage value, with no read of its own.
    @MainActor
    @Test("each recorded-storage value brings the storage location it carries")
    func recordedStorageValuesBringTheStorageLocation() {
        let config = configStore()
        #expect(config.storage == nil)
        #expect(!config.syncs)

        let location = BridgeStorageLocation.dropbox(
            location: .appFolder,
            accountLabel: "name@example.com",
            folderLabel: nil
        )
        config.applyRecordedStorageSnapshot(.test(storage: location))
        #expect(config.storage == location)
        #expect(config.syncs)

        let renamed = BridgeStorageLocation.dropbox(
            location: .appFolder,
            accountLabel: "name@example.com",
            folderLabel: BridgeFolderLabel(
                name: "Renamed Music",
                webUrl: "https://www.dropbox.com/home/Renamed%20Music"
            )
        )
        config.applyRecordedStorageSnapshot(.test(storage: renamed))
        #expect(config.storage == renamed)
    }

    @MainActor
    @Test("config values cannot overwrite the sync state")
    func configValuesDoNotPublishTheState() {
        let config = configStore()
        let sync = SyncStatusStore()

        sync.apply(status(.fixtureSynced))
        config.applyConfigSnapshot(.test())
        #expect(sync.shown?.statusKey == "core.sync.synced")

        sync.apply(status(.fixtureNotSynced))
        #expect(sync.shown?.statusKey == "core.sync.status.not_synced")
    }

    /// Before the status is first read the page shows nothing in its block,
    /// never that the library is synced.
    @MainActor
    @Test("the state is absent until the status is read")
    func theStateIsAbsentUntilTheStatusIsRead() {
        let sync = SyncStatusStore()
        #expect(sync.shown == nil)
        #expect(!sync.unreadable)
        sync.apply(status(.fixtureSynced))
        #expect(sync.shown?.statusKey == "core.sync.synced")
    }

    /// A read that fails withdraws the state with the snapshot it came from,
    /// and says it couldn't be read until a read succeeds.
    @MainActor
    @Test("a failed read withdraws the state until a read succeeds")
    func aFailedReadWithdrawsTheState() {
        let sync = SyncStatusStore()
        sync.apply(status(.fixtureSynced))

        sync.fail(
            BridgeError.Diagnostic(
                category: .database,
                detail: "the read failed"
            )
        )
        #expect(sync.shown == nil)
        #expect(sync.unreadable)

        sync.apply(status(.fixtureSynced))
        #expect(sync.shown?.statusKey == "core.sync.synced")
        #expect(!sync.unreadable)
    }

    @Test("lost access, a wrong clock and a removal are worded for the Mac")
    func accessClockAndRemovalAreWordedForTheMac() {
        #expect(
            BridgeSyncCause.noAccess(provider: .dropbox).macLine
                == "This Mac can no longer reach the library in Dropbox. Ask the person who shared it to give you access again."
        )
        #expect(
            BridgeSyncCause.noAccess(provider: .s3).macLine
                == "This Mac can no longer reach the library in S3 storage. Ask the person who shared it to give you access again."
        )
        #expect(
            BridgeSyncCause.clockWrong.macLine
                == "The storage service refuses this Mac’s requests because its clock is off. Set the date and time automatically in System Settings."
        )
        #expect(
            BridgeSyncCause.removed(removal: .device).macLine
                == "An admin removed this Mac from the library, so it no longer syncs. To reconnect, add this Mac from one of your other devices."
        )
        #expect(
            BridgeSyncCause.removed(removal: .member).macLine
                == "An admin removed you from the library, so this Mac no longer syncs. To reconnect, ask an admin to re-add you."
        )
    }

    @Test("the causes that name the device are worded for the Mac")
    func deviceCausesAreWordedForTheMac() {
        #expect(
            BridgeSyncCause.awaitingFreshCopy.macLine
                == "This Mac needs a fresh copy of the library from your other devices, so nothing comes in or goes out. Open bae on one of them so it can save one."
        )
        #expect(
            BridgeSyncCause.offline(unsentChanges: false).macLine
                == "Syncing resumes when this Mac reconnects."
        )
        #expect(
            BridgeSyncCause.offline(unsentChanges: true).macLine
                == "Syncing resumes when this Mac reconnects. Your changes stay here until then."
        )
        #expect(
            BridgeSyncCause.deviceDiskFull.macLine
                == "There is no space left on this Mac. Free some space and bae will try again."
        )
        #expect(
            BridgeSyncCause.deviceReplaced.macLine
                == "Another copy of bae replaced this Mac in the library."
        )
        #expect(
            BridgeSyncCause.deviceKeysUnreadable.macLine
                == "bae cannot read its keys while the keychain is locked. Unlock it to keep syncing."
        )
        #expect(
            BridgeSyncCause.baeProblemOnDevice.macLine
                == "bae ran into a problem on this Mac. If it does not clear, restart bae."
        )
        #expect(
            BridgeSyncCause.enterNewRestoreCode(madeOn: nil).macLine
                == "Enter the new restore code to restore the library on this Mac. The restore discards any changes this Mac has not sent."
        )
        #expect(
            BridgeSyncCause.signedOut(provider: .dropbox).macLine
                == "Your changes stay on this Mac until you sign in to Dropbox again."
        )
        #expect(
            BridgeSyncCause.signedOut(provider: .s3).macLine
                == "Your changes stay on this Mac."
        )
        #expect(
            BridgeSyncCause.signedOut(provider: .cloudKit).macLine
                == "Your changes stay on this Mac until you sign in to iCloud again."
        )
        #expect(
            BridgeSyncCause.iCloudAccountRefused.macLine
                == "Your changes stay on this Mac until you sign in to iCloud in System Settings."
        )
    }

    @Test("a new restore code made on the person's device names it")
    func aNewRestoreCodeNamesTheDeviceThatMadeIt() {
        let madeOn = BridgeMessage(
            key: "core.sync.cause.new_code_made_on",
            args: [BridgeMessageArg(name: "device", value: "iPhone")]
        )
        #expect(
            BridgeSyncCause.enterNewRestoreCode(madeOn: madeOn).macLine
                == "You made the new code on your iPhone. Enter the new restore code to restore the library on this Mac. The restore discards any changes this Mac has not sent."
        )
    }

    /// The state's words, cause and last sync are core's, in the person's
    /// language: a provider's wait names it, and the line under it counts
    /// down to when sync resumes.
    @MainActor
    @Test("a state is worded from core's keys and arguments")
    func aStateIsWordedFromCoresKeys() throws {
        let resumes = Date(timeIntervalSince1970: 1_000_000)
        let shown = BridgeSyncShown(
            statusKey: "core.sync.status.waiting_to_sync",
            shortStatusKey: "core.sync.status.waiting_to_sync",
            tone: .warning,
            cause: .message(
                message: BridgeMessage(
                    key: "core.sync.cause.provider_wait",
                    args: [BridgeMessageArg(name: "provider", value: "Dropbox")]
                ),
                countdown: BridgeCountdown(
                    key: "core.sync.cause.provider_wait.countdown",
                    until: resumes
                )
            ),
            fix: nil,
            lastSynced: Date(timeIntervalSinceNow: -7_200)
        )
        #expect(shown.statusLine == "Waiting to sync")
        #expect(shown.causeLine == "Dropbox asked bae to slow down.")
        let countdown = try #require(shown.causeCountdown)
        #expect(
            countdown.line(at: resumes.addingTimeInterval(-42))
                == "Resuming in 42 seconds."
        )
        #expect(
            countdown.line(at: resumes.addingTimeInterval(-0.5))
                == "Resuming in 1 second."
        )
        #expect(shown.lastSyncedLine(now: Date()) == "2 hours ago")
        #expect(shown.statusTone.color == StatusTone.warning.color)
    }

    @Test("a state with a sign-in fix and no cause gives no cause line")
    func aSignInFixAloneGivesNoCause() {
        let shown = BridgeSyncShown(
            statusKey: "core.sync.status.signed_out_dropbox",
            shortStatusKey: "core.sync.status.signed_out_dropbox",
            tone: .warning,
            cause: nil,
            fix: .signIn(provider: .dropbox),
            lastSynced: nil
        )

        #expect(shown.causeLine == nil)
    }

    /// Where room is short, a sign-out says only Signed out; the full line
    /// still names the provider.
    @MainActor
    @Test("a sign-out says only Signed out where room is short")
    func aSignOutSaysOnlySignedOutWhereRoomIsShort() {
        let shown = BridgeSyncShown(
            statusKey: "core.sync.status.signed_out_dropbox",
            shortStatusKey: "core.sync.status.signed_out",
            tone: .warning,
            cause: nil,
            fix: nil,
            lastSynced: nil
        )
        #expect(shown.statusLine == "Signed out of Dropbox")
        #expect(shown.shortStatusLine == "Signed out")
    }

    /// A cause that names no moment has no countdown under it.
    @Test("a cause with no moment has no countdown")
    func aCauseWithNoMomentHasNoCountdown() {
        let shown = BridgeSyncShown(
            statusKey: "core.sync.failed",
            shortStatusKey: "core.sync.failed",
            tone: .danger,
            cause: .deviceDiskFull,
            fix: .retryNow,
            lastSynced: nil
        )
        #expect(shown.causeCountdown == nil)
    }

    private func status(_ shown: BridgeSyncShown) -> BridgeSyncStatusSnapshot {
        BridgeSyncStatusSnapshot(
            shown: shown,
            setupRunning: false,
            cloudHome: .recorded(location: .fakeS3),
            undoneSetup: nil
        )
    }

    @MainActor
    private func configStore() -> ConfigStore {
        ConfigStore(
            config: Config(bridge: .test()),
            saving: LibrarySessionSeed.fake.saving,
            recorded: .test()
        )
    }
}
