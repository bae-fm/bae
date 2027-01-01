import BaeKit
import Foundation
import SettingsWindow
import Testing

@Suite("SyncCauseWords")
struct SyncCauseWordsTests {
    /// Noon UTC on July 15, 2026. In each time zone this day and the day three
    /// days before are in the same year.
    static let now = Date(timeIntervalSince1970: 1_784_116_800)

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
    func aComputerThatDoesNotAnswerIsNamedWithWhenItLastDid() {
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
    @Test("the causes of a library that a computer keeps are worded")
    func theCausesOfAKeptLibraryAreWorded() {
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
}
