import BaeKit
import FakeCore
import Testing

@testable import PlaybackPanes
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baePlaybackTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// What the queue shows before the app has read core's queue status, and
/// after that read fails.
@MainActor
@Suite("Queue status read", .serialized)
struct QueueStatusReadTests {
    private typealias Fixture = PlaybackInteractionWindow

    @Test("The queue says it is empty only once its status says so")
    func queueSaysItIsEmptyOnceRead() async throws {
        try await Fixture.open(owesQueueStatus: false, pane: .queue) {
            playback,
            run,
            _ in
            #expect(try !run.lists("Queue is empty"))
            playback.queueStatus.owe(Fixture.status())
            try await run.settled()
            #expect(try run.lists("Queue is empty"))
        }
    }

    @Test("A failed read of the queue's status shows until a read succeeds")
    func failedStatusReadShowsInTheQueue() async throws {
        try await Fixture.open(owesQueueStatus: false, pane: .queue) {
            playback,
            run,
            _ in
            playback.queueStatus.owe(
                failure: BridgeError.Diagnostic(
                    category: .database,
                    detail: "queue status read closed"
                )
            )
            try await run.settled()
            #expect(try run.lists("Could not read your library"))
            #expect(try !run.lists("Queue is empty"))
            playback.queueStatus.owe(Fixture.status())
            try await run.settled()
            #expect(try !run.lists("Could not read your library"))
            #expect(try run.lists("Queue is empty"))
        }
    }

    @Test("Details on a failed read of the queue opens its causes")
    func detailsOpensWhyTheQueueCouldNotBeRead() async throws {
        try await Fixture.open(owesQueueStatus: false, pane: .queue) {
            playback,
            run,
            line in
            playback.queueStatus.owe(
                failure: BridgeError.Diagnostic(
                    category: .database,
                    detail: "Test read failure"
                )
            )
            try await run.settled()
            try await run.withKeyFocus {
                try await run.checkPlaybackInteraction(
                    .notice(.openDetails),
                    on: line,
                    perform: {
                        try run.press("Details")
                        try await run.settled("the causes to open") {
                            run.questionPanel != nil
                        }
                    },
                    shows: { () throws in
                        let alert = try #require(run.questionPanel)
                        let words = try run.alertWords(in: alert)
                        #expect(
                            words.contains {
                                $0.contains("Test read failure")
                            },
                            "\(words)"
                        )
                    }
                )
            }
        }
    }
}
