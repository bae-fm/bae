import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeTestSupport

/// How long a wait for the app to settle gives it.
@MainActor
@Suite("FakeSettling.Limit")
struct FakeSettlingLimitTests {
    @Test("the app gets the whole limit again after each answer")
    func eachAnswerStartsTheLimitAgain() async throws {
        let line = OwedAnswers()
        var limit = FakeSettling.Limit(.seconds(5), for: line)
        let end = try limit.current()
        let read = PullQueue<String>(
            line: line,
            arguments: .nothing,
            owesFirstAnswer: true
        )
        let reader = Task { try await read.next() }
        read.owe("first")
        try await Wait.until { line.readersWaiting == 1 }
        #expect(try limit.current() == end)

        #expect(line.handOnNext())

        let later = try limit.current()
        #expect(later > end)
        #expect(try limit.current() == later)
        _ = try await reader.value
        read.cancel()
    }

    @Test("a wait that hands on more answers than it takes gives up")
    func answersWithoutEndGiveUp() async throws {
        let line = OwedAnswers()
        var limit = FakeSettling.Limit(.seconds(5), for: line, mostAnswers: 1)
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

        #expect(throws: FakeSettling.Limit.AsksWithoutEnd.self) {
            try limit.current()
        }
        try await reader.value
        read.cancel()
    }
}
