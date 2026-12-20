import BaeKitStore
import Foundation
import Testing

@testable import BaeKit
@testable import BaeKitServices
@testable import ShotsHarness
@testable import baeTestSupport

@Suite("ImageStore pending requests")
@MainActor
struct ImageStorePendingTests {
    @Test("the window counts the request before the view yields the main actor")
    func registersBeforeYielding() async {
        let pending = UnansweredCount(includesInProcessTotal: false)
        let gate = FetchGate()
        let store = ImageStore(
            fetchLibraryImageBytes: { _, _ in
                await gate.pass()
                return nil
            },
            unanswered: pending
        )
        let content = ImageContent.libraryImage(coverRef(version: "1"))
        let executor = SerialTaskExecutor()
        let registered = await withTaskExecutorPreference(executor) {
            @MainActor in
            // The first check can run as soon as the view yields the main
            // actor. Keep background jobs from racing that check.
            executor.queue.suspend()
            let check = Task { @MainActor in
                let count = pending.value
                executor.queue.resume()
                await gate.open()
                return count
            }
            await store.presentImage(content, pointSize: 56, displayScale: 2) {
                _ in
            }
            return await check.value
        }
        #expect(registered == 1)
        #expect(pending.value == 0)
    }

    /// What a screenshot waits on before it captures the art it shows.
    @Test("an image counts as unanswered from its ask until it is handed back")
    func unansweredImagesCountsLoadsUnderWay() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let gate = FetchGate()
        let store = ImageStore(fetchLibraryImageBytes: { _, _ in
            await gate.pass()
            return bytes
        })
        let content = ImageContent.libraryImage(coverRef(version: "1"))
        #expect(store.unansweredImages == 0)

        let load = Task {
            try await store.image(content, pointSize: 56, displayScale: 2)
        }
        try await Wait.until { store.unansweredImages == 1 }
        await gate.open()
        #expect(try await load.value != nil)
        #expect(store.unansweredImages == 0)
    }

    /// A slot asks in layout and loads in a task that runs later, so a
    /// screenshot taken between the two would miss the art.
    @Test("a slot's ask counts as unanswered before its load runs")
    func anAskCountsBeforeItsLoadRuns() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let store = ImageStore(fetchLibraryImageBytes: { _, _ in bytes })
        let content = ImageContent.libraryImage(coverRef(version: "1"))

        var ask: ImageAsk? = store.ask()
        #expect(store.unansweredImages == 1)
        let loaded = await store.load(
            content,
            pointSize: 56,
            displayScale: 2,
            ask: ask
        )
        guard case .loaded = loaded else {
            Issue.record("the load gave \(String(describing: loaded))")
            return
        }
        #expect(store.unansweredImages == 1)
        withExtendedLifetime(ask) {}
        ask = nil
        #expect(store.unansweredImages == 0)
    }

    /// A fake core answers a load once, so a settle wait that weighs the
    /// fake's count against what the fake owes sees one picture owed.
    @Test("the asks of two slots that share a load count once in the fake")
    func sharedLoadCountsOnceInTheFake() async throws {
        let bytes = try PngFixture.bytes(width: 8, height: 8)
        let inTheFake = UnansweredCount(includesInProcessTotal: false)
        let gate = FetchGate()
        let store = ImageStore(
            fetchLibraryImageBytes: { _, _ in
                await gate.pass()
                return bytes
            },
            unanswered: inTheFake
        )
        let content = ImageContent.libraryImage(coverRef(version: "1"))

        var asks = [store.ask(), store.ask()]
        #expect(inTheFake.value == 2)
        let loads = asks.map { ask in
            Task {
                let loaded = await store.load(
                    content,
                    pointSize: 56,
                    displayScale: 2,
                    ask: ask
                )
                guard case .loaded = loaded else { return false }
                return true
            }
        }
        try await Wait.until { inTheFake.value == 1 }
        #expect(store.unansweredImages == 2)
        await gate.open()
        for load in loads {
            #expect(await load.value)
        }
        #expect(inTheFake.value == 1)
        withExtendedLifetime(asks) {}
        asks = []
        try await Wait.until { inTheFake.value == 0 }
        #expect(store.unansweredImages == 0)
    }
}
