import BaeKit
import Foundation
import OSLog

@testable import ShotsHarness
@testable import baeTestSupport

private let releaseLogger = Logger.bae("Release")

extension SnapshotTestSupport {
    /// The turns of the run loop that a release wait asks for after a wake.
    /// A turn drains the pool around it, with what the drain itself
    /// autoreleases, and the releases of the hosted tests need none or one. A
    /// release outlasts a turn only when it queues another run loop block, by
    /// one turn for each block, and the code that tears a window down queues
    /// a fixed number of them. The second turn covers a block that the first
    /// turn's releases queue.
    private static let turnsOfARelease = 2

    /// Return once the object that `object` reads, which the caller keeps only
    /// weakly, is gone. An object still there after `limit` throws
    /// `NotReleased`, which calls it `name` and says what holds it.
    ///
    /// The object is read at once and then at each idle of the run loop after
    /// something woke it. A release can need a turn of the loop that nothing
    /// else causes: what the loop autoreleases as it lets a block go stays in
    /// the pool around its turn until a source arrives (`PooledRunLoop`), and
    /// an app at rest sends none. Such a block can run long after the wait
    /// began, so each wake gets its turns: of the readings that find the
    /// object, `turnsOfARelease` in a row have the loop turn and the next one
    /// does not. The loop then rests until something else wakes it, since
    /// turns without end would keep a core busy. A release on another thread
    /// wakes nothing by itself: `Wait.release(of:)` records it, which tells
    /// the main thread and so wakes the loop.
    @MainActor
    static func untilReleased(
        _ name: @autoclosure () -> String,
        within limit: Duration = HangGuard.duration,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ object: @MainActor () -> AnyObject?
    ) async throws {
        autoreleasepool { _ = object().map(Wait.release(of:)) }
        var found = 0
        do {
            try await Wait.untilIdle(
                by: ContinuousClock.now.advanced(by: limit),
                file: file,
                line: line
            ) {
                if object() == nil { return true }
                found += 1
                if !found.isMultiple(of: turnsOfARelease + 1) {
                    IdleReadings.turnLoop()
                }
                return false
            }
        }
        catch is Wait.TimedOut {
            // The trace gets the address alone: a reference kept while it
            // runs would be traced too, ahead of the real holder.
            let address = autoreleasepool {
                object()
                    .map {
                        UInt(
                            bitPattern: Unmanaged.passUnretained($0).toOpaque()
                        )
                    }
            }
            let failure = NotReleased(
                name: name(),
                limit: limit,
                file: file,
                line: line,
                holders: address.map(holders(at:))
                    ?? "nothing: it went as the wait ended"
            )
            // The trace can take the test past its time limit, whose issue
            // then stands in for this error, so the log gets it too.
            releaseLogger.error(failure.description)
            throw failure
        }
    }

    /// What holds the object at `address`: the references to it that `leaks`
    /// traces back to the process's roots, or why the trace failed. The whole
    /// tree: any line of it can be the one that names the holder.
    @MainActor
    private static func holders(at address: UInt) -> String {
        let address = String(format: "0x%lx", address)
        let process = Process()
        process.executableURL = URL(fileURLWithPath: "/usr/bin/leaks")
        process.arguments = [
            "--traceTree=\(address)",
            "\(ProcessInfo.processInfo.processIdentifier)",
        ]
        let output = Pipe()
        process.standardOutput = output
        process.standardError = output
        do { try process.run() }
        catch { return "leaks did not start: \(error)" }
        let trace = output.fileHandleForReading.readDataToEndOfFile()
        process.waitUntilExit()
        guard let text = String(bytes: trace, encoding: .utf8) else {
            return "leaks printed \(trace.count) bytes that are not UTF-8"
        }
        return text
    }
}

/// An object that outlived the wait for its release.
struct NotReleased: Error, CustomStringConvertible {
    let name: String
    let limit: Duration
    /// Where the test waited.
    let file: StaticString
    let line: UInt
    /// What `leaks` traced holding the object.
    let holders: String

    var description: String {
        "\(name) was not released within \(limit) of the wait at \(file):\(line)\nwhat holds it:\n\(holders)"
    }
}
