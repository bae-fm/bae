import BaeKitServices
import BaeKitStore
import FakeCore
import Testing

@testable import ShotsHarness

/// The read of a subscription that an async call opens, as a settle wait on
/// the fake core sees it.
@MainActor
@Suite("AsyncSubscriptionReader")
struct AsyncSubscriptionReaderTests {
    private let line = OwedAnswers()

    /// What the app still has to do before the next answer is handed on.
    private var pendingWork: String? {
        FakeSettling.pendingWork(line: line, windowWork: nil)
    }

    @Test("the opening counts until its call waits in the fake")
    func theOpeningCountsOnItsWayToTheFake() async throws {
        let values = PullQueue<String>(
            line: line,
            arguments: .nothing,
            registered: false,
            owesFirstAnswer: true
        )
        values.deliver("first")
        let reader = AsyncSubscriptionReader<String>()
        reader.open(
            counting: line.unanswered,
            { [line] in
                try await line.read("subscribe") {
                    values.madeByCallsAnswer()
                    return PulledValues(
                        read: { try await values.next() },
                        cancel: { values.cancel() }
                    )
                }
            },
            onError: { Issue.record($0) }
        )
        #expect(line.calls.all.isEmpty)
        #expect(pendingWork != nil)

        try await Wait.until { line.owed == 1 }
        try await Wait.until { pendingWork == nil }
        #expect(reader.value == nil)

        #expect(line.handOnNext())
        try await Wait.until { reader.value == "first" && pendingWork == nil }
        reader.close()
    }

    @Test("an opening that fails stops counting")
    func aFailedOpeningStopsCounting() async throws {
        let errors = CallLog<String>()
        let reader = AsyncSubscriptionReader<String>()
        reader.open(
            counting: line.unanswered,
            { throw StubError.notImplemented },
            onError: { errors.record("\($0)") }
        )
        #expect(pendingWork != nil)

        try await Wait.until { errors.all.count == 1 && pendingWork == nil }
    }
}
