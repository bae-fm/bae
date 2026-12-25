import UIKit
import XCTest

@testable import IosApp

/// A background task ends once, whether its work or its expiration comes
/// first.
final class BackgroundTasksTests: XCTestCase {
    @MainActor
    func testTheTaskEndsOnceWhenTheWorkEnds() async throws {
        let calls = BackgroundTaskCalls()
        await calls.tasks.run("work") {}.value
        XCTAssertEqual(calls.ended, [calls.given])
        try calls.expire()
        XCTAssertEqual(calls.ended, [calls.given])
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
        XCTAssertEqual(calls.ended, [calls.given])
        await run.value
        XCTAssertTrue(cancelled)
        XCTAssertEqual(calls.ended, [calls.given])
    }
}

/// The begin and end calls of background tasks, counted.
@MainActor
private final class BackgroundTaskCalls {
    let given = UIBackgroundTaskIdentifier(rawValue: 7)
    private(set) var ended: [UIBackgroundTaskIdentifier] = []
    private var expiration: (@MainActor @Sendable () -> Void)?

    var tasks: BackgroundTasks {
        BackgroundTasks(
            begin: { [self] _, expired in
                expiration = expired
                return given
            },
            end: { [self] in ended.append($0) }
        )
    }

    /// Expire the task, as iOS does when its time runs out.
    func expire() throws {
        try XCTUnwrap(expiration)()
    }
}
