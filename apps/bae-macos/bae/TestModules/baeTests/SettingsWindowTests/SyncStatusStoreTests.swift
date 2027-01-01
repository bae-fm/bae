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
        #expect(sync.shown?.status.key == "core.sync.synced")

        sync.apply(status(.fixtureNotSynced))
        #expect(sync.shown?.status.key == "core.sync.status.not_synced")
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
        #expect(sync.shown?.status.key == "core.sync.synced")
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
        #expect(sync.shown?.status.key == "core.sync.synced")
        #expect(!sync.unreadable)
    }

    @Test("lost access, a wrong clock and a removal are worded for the Mac")
    func accessClockAndRemovalAreWordedForTheMac() {
        #expect(
            BridgeSyncCause.noAccess(provider: .dropbox).macLine(now: Self.now)
                == "This Mac can no longer reach the library in Dropbox. Ask the person who shared it to give you access again."
        )
        #expect(
            BridgeSyncCause.noAccess(provider: .s3).macLine(now: Self.now)
                == "This Mac can no longer reach the library in S3 storage. Ask the person who shared it to give you access again."
        )
        #expect(
            BridgeSyncCause.clockWrong.macLine(now: Self.now)
                == "The storage service refuses this Mac’s requests because its clock is off. Set the date and time automatically in System Settings."
        )
        #expect(
            BridgeSyncCause.removed(removal: .device).macLine(now: Self.now)
                == "An admin removed this Mac from the library, so it no longer syncs. To reconnect, add this Mac from one of your other devices."
        )
        #expect(
            BridgeSyncCause.removed(removal: .member).macLine(now: Self.now)
                == "An admin removed you from the library, so this Mac no longer syncs. To reconnect, ask an admin to re-add you."
        )
    }

    @Test("the causes that name the device are worded for the Mac")
    func deviceCausesAreWordedForTheMac() {
        #expect(
            BridgeSyncCause.awaitingFreshCopy.macLine(now: Self.now)
                == "This Mac needs a fresh copy of the library from your other devices, so nothing comes in or goes out. Open bae on one of them so it can save one."
        )
        #expect(
            BridgeSyncCause.offline(unsentChanges: false).macLine(now: Self.now)
                == "Syncing resumes when this Mac reconnects."
        )
        #expect(
            BridgeSyncCause.offline(unsentChanges: true).macLine(now: Self.now)
                == "Syncing resumes when this Mac reconnects. Your changes stay here until then."
        )
        #expect(
            BridgeSyncCause.deviceDiskFull.macLine(now: Self.now)
                == "There is no space left on this Mac. Free some space and bae will try again."
        )
        #expect(
            BridgeSyncCause.deviceReplaced.macLine(now: Self.now)
                == "Another copy of bae replaced this Mac in the library."
        )
        #expect(
            BridgeSyncCause.deviceKeysUnreadable.macLine(now: Self.now)
                == "bae cannot read its keys while the keychain is locked. Unlock it to keep syncing."
        )
        #expect(
            BridgeSyncCause.baeProblemOnDevice.macLine(now: Self.now)
                == "bae ran into a problem on this Mac. If it does not clear, restart bae."
        )
        #expect(
            BridgeSyncCause.enterNewRestoreCode(madeOn: nil)
                .macLine(now: Self.now)
                == "Enter the new restore code to restore the library on this Mac. The restore discards any changes this Mac has not sent."
        )
        #expect(
            BridgeSyncCause.signedOut(provider: .dropbox).macLine(now: Self.now)
                == "Your changes stay on this Mac until you sign in to Dropbox again."
        )
        #expect(
            BridgeSyncCause.signedOut(provider: .s3).macLine(now: Self.now)
                == "Your changes stay on this Mac."
        )
        #expect(
            BridgeSyncCause.signedOut(provider: .cloudKit)
                .macLine(now: Self.now)
                == "Your changes stay on this Mac until you sign in to iCloud again."
        )
        #expect(
            BridgeSyncCause.iCloudAccountRefused.macLine(now: Self.now)
                == "Your changes stay on this Mac until you sign in to iCloud in System Settings."
        )
    }

    /// The line names the computer and when it last answered: a time of today,
    /// or an earlier day's date.
    @Test("a computer that does not answer is named with when it last did")
    func aComputerThatDoesNotAnswerIsNamed() {
        let cause = { (since: Date?, unsentChanges: Bool) in
            BridgeSyncCause.computerNotReached(
                computer: "Ana’s Mac",
                since: since,
                unsentChanges: unsentChanges
            )
            .macLine(now: Self.now)
        }
        let time = Self.now.formatted(date: .omitted, time: .shortened)
        #expect(
            cause(Self.now, false)
                == "Ana’s Mac has not answered since \(time). Check that it is awake and that this library is open there in bae. Until it answers, this Mac plays what it has."
        )
        let earlier = Self.now.addingTimeInterval(-3 * 86_400)
        let day = earlier.formatted(.dateTime.month(.abbreviated).day())
        #expect(
            cause(earlier, true)
                .hasPrefix("Ana’s Mac has not answered since \(day). ")
        )
        #expect(
            cause(nil, true)
                == "Ana’s Mac does not answer. Check that it is awake and that this library is open there in bae. Until it answers, this Mac plays what it has. \(localizedCoreString("core.sync.cause.unsent_until_it_answers"))"
        )
    }

    /// The Mac that keeps the library names itself, and a Mac whose person
    /// refused bae the local network says where to turn it on.
    @Test(
        "the causes of a library that a computer keeps are worded for the Mac"
    )
    func keptLibraryCausesAreWordedForTheMac() {
        #expect(
            BridgeSyncCause.localNetworkOff(computer: "Ana’s Mac")
                .macLine(now: Self.now)
                == "bae cannot look for Ana’s Mac on your local network. Turn on Local Network for bae in System Settings."
        )
        #expect(
            BridgeSyncCause.notReachable.macLine(now: Self.now)
                == "Devices cannot connect to this Mac."
        )
        #expect(
            BridgeSyncCause.sharedCopyMissing.macLine(now: Self.now)
                == "The library’s shared copy is gone from this Mac. Put its folder back from the Trash or a backup."
        )
    }

    @Test("a new restore code made on the person's device names it")
    func aNewRestoreCodeNamesTheDeviceThatMadeIt() {
        let madeOn = BridgeMessage(
            key: "core.sync.cause.new_code_made_on",
            args: [BridgeMessageArg(name: "device", value: "iPhone")]
        )
        #expect(
            BridgeSyncCause.enterNewRestoreCode(madeOn: madeOn)
                .macLine(now: Self.now)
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
            status: BridgeMessage(
                key: "core.sync.status.waiting_to_sync",
                args: []
            ),
            shortStatus: BridgeMessage(
                key: "core.sync.status.waiting_to_sync",
                args: []
            ),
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
        #expect(
            shown.causeLine(now: Self.now) == "Dropbox asked bae to slow down."
        )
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
            status: BridgeMessage(
                key: "core.sync.status.signed_out_dropbox",
                args: []
            ),
            shortStatus: BridgeMessage(
                key: "core.sync.status.signed_out_dropbox",
                args: []
            ),
            tone: .warning,
            cause: nil,
            fix: .signIn(provider: .dropbox),
            lastSynced: nil
        )

        #expect(shown.causeLine(now: Self.now) == nil)
    }

    /// Where room is short, a sign-out says only Signed out; the full line
    /// still names the provider.
    @MainActor
    @Test("a sign-out says only Signed out where room is short")
    func aSignOutSaysOnlySignedOutWhereRoomIsShort() {
        let shown = BridgeSyncShown(
            status: BridgeMessage(
                key: "core.sync.status.signed_out_dropbox",
                args: []
            ),
            shortStatus: BridgeMessage(
                key: "core.sync.status.signed_out",
                args: []
            ),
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
            status: BridgeMessage(key: "core.sync.failed", args: []),
            shortStatus: BridgeMessage(key: "core.sync.failed", args: []),
            tone: .danger,
            cause: .deviceDiskFull,
            fix: .retryNow,
            lastSynced: nil
        )
        #expect(shown.causeCountdown == nil)
    }

    /// Noon in the middle of a year, so three days before is in that year.
    private static let now = Calendar.current.date(
        from: DateComponents(year: 2026, month: 7, day: 15, hour: 12)
    )!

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
