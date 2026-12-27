import BaeKit
import Foundation
import OSLog

@testable import ShotsHarness
@testable import baeTestSupport

private let releaseLogger = Logger.bae("Release")

extension SnapshotTestSupport {
    /// Return once the object that `object` reads, which the caller keeps only
    /// weakly, is gone. An object still there after `limit` throws
    /// `NotReleased`, which calls it `name` and says what holds it.
    ///
    /// The object is read at each idle of the run loop, and each read after the
    /// first gives the loop a turn. A release can need one that nothing else
    /// causes: what the loop autoreleases as it lets a block go stays in the
    /// pool around its turn until a source arrives (`PooledRunLoop`), and an
    /// app at rest sends none.
    @MainActor
    static func untilReleased(
        _ name: @autoclosure () -> String,
        within limit: Duration = HangGuard.duration,
        file: StaticString = #filePath,
        line: UInt = #line,
        _ object: @MainActor () -> AnyObject?
    ) async throws {
        do {
            try await Wait.untilIdle(
                before: ContinuousClock.now.advanced(by: limit),
                file: file,
                line: line
            ) {
                object() == nil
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
    /// traces back to the process's roots, or why the trace failed.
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
        // The tree's top lines name the closest holders. A line that ends a
        // path in a library's global data is a word leaks' scan took for a
        // pointer, and hundreds of them would push the other paths out.
        return text.split(separator: "\n")
            .filter { !$0.contains(" Region ") }
            .prefix(150)
            .joined(separator: "\n")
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
