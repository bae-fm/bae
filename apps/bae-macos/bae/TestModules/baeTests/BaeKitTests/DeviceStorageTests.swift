import BaeKit
import BaeKitServices
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

/// What this Mac keeps for the open library, and the cache limit the person
/// chooses.
@MainActor
@Suite("DeviceStorageStore")
struct DeviceStorageTests {
    @Test(
        "a chosen cache limit shows, and a refused one keeps the old limit and reaches the caller"
    )
    func aChosenCacheLimitShowsAndARefusedOneReachesTheCaller() async throws {
        let handle = FakeAppHandle()
        let usual = BridgeDeviceStorage.fakeUsual()
        handle.fakeSettings.deviceStorage = usual
        var shown: [BridgeError] = []
        let store = DeviceStorageStore(
            handle: handle,
            unanswered: handle.line.unanswered,
            bugReporter: .recording(),
            showError: { error in
                guard let error = error as? BridgeError else {
                    Issue.record("an unexpected failure: \(error)")
                    return
                }
                shown.append(error)
            }
        )
        let following = Task { await store.follow() }
        try await Wait.until { handle.line.owed == 1 }
        #expect(handle.line.handOnNext())
        try await Wait.until { store.storage == usual }

        var limited = usual
        limited.cacheLimit = try #require(
            usual.cacheLimits.first { $0.choice == .gb50 }
        )
        try await Self.choose(.gb50, in: store, over: handle)
        handle.fakeSettings.setDeviceStorage(limited)
        try await Wait.until { store.storage == limited }
        #expect(shown.isEmpty)

        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "the cache limit is refused"
        )
        handle.fakeSettings.cacheLimitError.change { $0 = refusal }
        try await Self.choose(.gb1, in: store, over: handle)
        #expect(shown == [refusal])
        #expect(store.storage == limited)
        #expect(
            handle.line.calls.all.filter { $0.name == "setCacheLimit" } == [
                RecordedCall("setCacheLimit", "gb50"),
                RecordedCall("setCacheLimit", "gb1"),
            ]
        )
        following.cancel()
        await following.value
    }

    @Test(
        "a deletion of the data from before a reset keeps the size it was confirmed for until core answers"
    )
    func aDeletionKeepsItsSizeUntilCoreAnswers() async throws {
        let handle = FakeAppHandle()
        let store = DeviceStorageStore(
            handle: handle,
            unanswered: handle.line.unanswered,
            bugReporter: .recording(),
            showError: { error in
                Issue.record("an unexpected failure: \(error)")
            }
        )
        let deleting = Task {
            await store.deleteDataFromBeforeReset(size: 540_000_000)
        }
        try await Wait.until { handle.line.owed == 1 }
        #expect(store.deletingBeforeReset == 540_000_000)

        #expect(handle.line.handOnNext())
        await deleting.value
        #expect(store.deletingBeforeReset == nil)
    }

    /// Choose `choice` as the screen does, and hand on core's answer.
    private static func choose(
        _ choice: BridgeCacheLimitChoice,
        in store: DeviceStorageStore,
        over handle: FakeAppHandle
    ) async throws {
        let choosing = Task { await store.setCacheLimit(choice) }
        // Once the reader has pulled again, the fake's save answers in one
        // turn.
        try await Wait.until {
            handle.line.owed == 1 && handle.line.onTheirWay == 0
        }
        #expect(handle.line.handOnNext())
        await choosing.value
    }
}
