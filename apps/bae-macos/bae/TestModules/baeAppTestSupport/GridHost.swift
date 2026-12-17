import AppKit
import BaeKitServices
import HostForeground

@testable import ShotsHarness

/// The one bae the whole bundle runs in: the host app, which started with its
/// services and opened the library the run's fixture wrote, and the virtual
/// display its windows open on.
@MainActor
enum GridHost {
    private static var shotDisplay: ShotDisplay?

    /// The virtual display, added when the first test needs it.
    static func display() async throws -> ShotDisplay {
        if let shotDisplay { return shotDisplay }
        let added = try await ShotDisplay.add(size: ShotDisplay.size)
        shotDisplay = added
        return added
    }

    /// Whether the app has opened its library and started its services.
    static var libraryIsOpen: Bool { RunningApp.host.libraryIsOpen }

    private static var libraryFailure: String?

    /// The app's service over the open library, once the app has opened it.
    /// When it does not open, the failure says where the app stands and ends
    /// with its log, and every later test fails with it at once.
    static func core() async throws -> BaeKitServices.AppService {
        if let libraryFailure { throw LibraryNotOpen(reason: libraryFailure) }
        do {
            try await Wait.until("the app to open its library", within: 30) {
                libraryIsOpen
            }
        }
        catch {
            let reason =
                "\(error); \(RunningApp.host.state); the app's log ends:\n\(appLogEnd(4_000))"
            libraryFailure = reason
            throw LibraryNotOpen(reason: reason)
        }
        guard let core = RunningApp.host.core else {
            preconditionFailure("the library closed while a test began")
        }
        return core
    }

    struct LibraryNotOpen: Error, CustomStringConvertible {
        let reason: String
        var description: String { reason }
    }

    private static var running = false
    private static var waiting: [CheckedContinuation<Void, Never>] = []

    /// Runs `body` once no other test runs: the tests share the app's stores
    /// and the one recorder the views report to.
    static func alone<Result>(
        _ body: () async throws -> Result
    ) async rethrows -> Result {
        if running {
            await withCheckedContinuation { waiting.append($0) }
        }
        running = true
        defer {
            if waiting.isEmpty {
                running = false
            }
            else {
                waiting.removeFirst().resume()
            }
        }
        return try await body()
    }

    /// Take the foreground before the app's stores, in the same order as
    /// a test with the foreground trait that calls a store helper.
    static func inForeground<Result>(
        using session: HostForeground,
        _ body: () async throws -> Result
    ) async throws -> Result {
        try await ForegroundTest.run(using: session) { try await alone(body) }
    }

    /// The last `count` characters of the log the app writes for the run.
    static func appLogEnd(_ count: Int) -> String {
        do {
            return String(
                try String(
                    contentsOfFile: "/tmp/bae-app-tests/app.log",
                    encoding: .utf8
                )
                .suffix(count)
            )
        }
        catch {
            return "no log: \(error)"
        }
    }
}
