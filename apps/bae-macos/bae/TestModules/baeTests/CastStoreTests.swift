import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeTestSupport

/// The casting device and the receivers that the cast surfaces read, which the
/// playback reads of the real macOS `AppService` fill.
@MainActor
@Suite("Cast store", .serialized)
struct CastStoreTests {
    /// An app whose reads are open over `handle`.
    private func startedApp(_ handle: FakeAppHandle) -> bae.AppService {
        let appService = makeAppService(handle: handle)
        appService.startCommonSubscriptions()
        return appService
    }

    /// Playback is on `device`.
    private func cast(
        to device: BridgeCastReceiver,
        in handle: FakeAppHandle
    ) {
        handle.deliverPlayback(
            playbackValues(state: .stopped, remote: .on(device: device))
        )
    }

    @Test(
        "the store names the receiver that plays, and says that it takes a volume"
    )
    func theDeviceThatPlaysIsTheCastingDevice() async throws {
        let handle = FakeAppHandle()
        let appService = startedApp(handle)
        let device = FakePlaybackState.receiver("Desk").receiver

        cast(to: device, in: handle)
        try await Wait.until { appService.stateForTesting.castingDevice != nil }

        #expect(appService.stateForTesting.castingDevice == device)
        #expect(appService.stateForTesting.castingDeviceName == "Desk")
        #expect(appService.stateForTesting.receiverWithoutVolume == nil)
    }

    @Test("the store names a casting receiver that takes no volume")
    func aReceiverWithNoVolumeIsNamed() async throws {
        let handle = FakeAppHandle()
        let appService = startedApp(handle)
        var device = FakePlaybackState.receiver("Desk").receiver
        device.takesVolume = false

        cast(to: device, in: handle)
        try await Wait.until { appService.stateForTesting.castingDevice != nil }

        #expect(appService.stateForTesting.receiverWithoutVolume == "Desk")
    }

    /// A new store says that it lists nothing before any read answers, so
    /// core finds a receiver first and then loses it.
    @Test(
        "with no receiver the store lists nothing and names no casting device"
    )
    func aListWithNoReceiversListsNothing() async throws {
        let handle = FakeAppHandle()
        handle.fakePlayback.seedCastReceivers([
            FakePlaybackState.receiver("Desk")
        ])
        let appService = startedApp(handle)
        try await Wait.until {
            handOnAnswers(of: handle)
            return handle.line.isSettled
                && !appService.stateForTesting.listsNothing
        }

        handle.fakePlayback.findCastReceivers([])
        try await Wait.until {
            handOnAnswers(of: handle)
            return handle.line.isSettled
                && appService.stateForTesting.listsNothing
        }

        #expect(appService.stateForTesting.receivers.isEmpty)
        #expect(appService.stateForTesting.castingDevice == nil)
    }

    @Test("the read's receivers are the store's list")
    func theReceiversReadFillsTheList() async throws {
        let handle = FakeAppHandle()
        let listed = FakePlaybackState.receiver("Desk")
        handle.fakePlayback.seedCastReceivers([listed])
        let appService = startedApp(handle)

        try await Wait.until {
            handOnAnswers(of: handle)
            return handle.line.isSettled
                && !appService.stateForTesting.receivers.isEmpty
                && !appService.stateForTesting.listsNothing
        }

        #expect(appService.stateForTesting.receivers == [listed])
    }
}
