import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

/// How long a wait for the app to settle gives it.
@MainActor
@Suite("FakeSettling.Limit")
struct FakeSettlingLimitTests {
    @Test("the app gets the whole limit again after each answer")
    func theAppGetsTheWholeLimitAgainAfterEachAnswer() async throws {
        let line = OwedAnswers()
        let start = ContinuousClock.now
        func after(_ seconds: Int) -> ContinuousClock.Instant {
            start.advanced(by: .seconds(seconds))
        }
        var limit = FakeSettling.Limit(.seconds(5), for: line, began: start)
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: true
        )
        let reader = Task { try await read.next() }
        read.owe("first")
        try await Wait.until { line.readersWaiting == 1 }
        #expect(limit.current(at: after(1)) == after(5))

        #expect(line.handOnNext())

        #expect(limit.current(at: after(2)) == after(7))
        #expect(limit.current(at: after(3)) == after(7))
        _ = try await reader.value
        read.cancel()
    }

    @Test("a wait that hands on more answers than it takes runs out")
    func aWaitThatHandsOnMoreAnswersThanItTakesRunsOut() async throws {
        let line = OwedAnswers()
        let start = ContinuousClock.now
        var limit = FakeSettling.Limit(
            .seconds(5),
            for: line,
            mostAnswers: 1,
            began: start
        )
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: true
        )
        let reader = Task {
            _ = try await read.next()
            _ = try await read.next()
        }
        for value in ["first", "second"] {
            read.owe(value)
            try await Wait.until { line.readersWaiting == 1 }
            #expect(line.handOnNext())
        }

        limit.looked(found: "busy")
        #expect(limit.current(at: start.advanced(by: .seconds(1))) == start)
        let looping = try #require(line.openReads.first).subscription
        #expect(
            limit.atTheEnd(waitingFor: .frame)
                .hasSuffix("the last of them to \(looping), \(looping)")
        )
        try await reader.value
        read.cancel()
    }

    @Test("a wait that ran out before another look names what did not come")
    func aWaitThatRanOutBeforeAnotherLookNamesWhatDidNotCome() async throws {
        let line = OwedAnswers()
        var limit = FakeSettling.Limit(for: line)
        #expect(
            limit.atTheEnd(waitingFor: .frame)
                == "no frame of the display came since the wait began"
        )
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: true
        )
        let reader = Task { try await read.next() }
        read.owe("first")
        try await Wait.until { line.readersWaiting == 1 }

        // The look that hands on an answer says nothing about the app after it.
        #expect(line.handOnNext())
        limit.looked(found: "the fake handed on an answer")
        #expect(
            limit.atTheEnd(waitingFor: .idle)
                == "no idle of the main run loop came since the last answer"
        )

        limit.looked(found: "the window has layout to do")
        #expect(
            limit.atTheEnd(waitingFor: .frame)
                == "the window has layout to do, and it waited for a frame of the display"
        )
        _ = try await reader.value
        read.cancel()
    }
}
