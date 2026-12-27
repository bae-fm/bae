import XCTest

@testable import IosApp
@testable import baeAppTestSupport

/// A background task ends once, whether its work or its expiration comes
/// first.
final class BackgroundTasksTests: XCTestCase {
    @MainActor
    func testTheTaskEndsOnceWhenTheWorkEnds() async throws {
        let calls = BackgroundTaskCalls()
        await calls.tasks.run("work") {}.value
        XCTAssertEqual(calls.ended, ["work"])
        try calls.expire()
        XCTAssertEqual(calls.ended, ["work"])
    }

    @MainActor
    func testAnExpirationEndsTheTaskOnceAndCancelsTheWork() async throws {
        let calls = BackgroundTaskCalls()
        // The work waits on a stream nothing writes, which only a
        // cancellation ends.
        let (never, finish) = AsyncStream.makeStream(of: Never.self)
        defer { finish.finish() }
        var cancelled = false
        let run = calls.tasks.run("work") {
            for await _ in never {}
            cancelled = Task.isCancelled
        }
        try calls.expire()
        XCTAssertEqual(calls.ended, ["work"])
        await run.value
        XCTAssertTrue(cancelled)
        XCTAssertEqual(calls.ended, ["work"])
    }
}
