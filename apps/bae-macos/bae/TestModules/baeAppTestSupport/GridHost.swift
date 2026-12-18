import AppKit
import BaeKit
import BaeKitServices

@testable import ShotsHarness

/// The one bae the whole bundle runs in: the host app, which started with its
/// services and opened the library the run's fixture wrote, and the virtual
/// display its windows open on.
@MainActor
enum GridHost {
    private static var shotDisplay: ShotDisplay?

    /// The virtual display, which the first test that needs it adds. A
    /// change of the Mac's displays can move a window to another display and
    /// shrink it there, a window of another run's case among them, so the
    /// host adds and removes its display only while it holds the foreground,
    /// and a test shows a window on the display only during its turn.
    static func display() async throws -> ShotDisplay {
        guard KeyFocusCheck.turnHeld else { throw DisplayOutsideTurn() }
        if let shotDisplay { return shotDisplay }
        let added = try await ShotDisplay.add(size: ShotDisplay.size)
        shotDisplay = added
        return added
    }

    /// The id of the virtual display a test added, or nil while none did.
    static var addedDisplay: CGDirectDisplayID? { shotDisplay?.id }

    /// Removes the virtual display `id`, which `addedDisplay` gave, and
    /// returns once AppKit no longer lists it. The bundle's end calls it in a
    /// turn of its own, where XCTest gives no async context, so it runs the
    /// main run loop while it waits.
    static func removeDisplay(_ id: CGDirectDisplayID) throws {
        // The display goes with its last reference.
        shotDisplay = nil
        let deadline = Date.now.addingTimeInterval(20)
        while ShotDisplay.screen(for: id) != nil {
            guard Date.now < deadline else {
                throw DisplayNotRemoved(id: id)
            }
            RunLoop.current.run(mode: .default, before: deadline)
        }
    }

    struct DisplayOutsideTurn: Error, CustomStringConvertible {
        var description: String {
            "The test asks for the virtual display while it holds no foreground turn. Give the case a turn (AppHost.foreground) for the time it shows a window on the display."
        }
    }

    struct DisplayNotRemoved: Error, CustomStringConvertible {
        let id: CGDirectDisplayID
        var description: String {
            "AppKit still lists the virtual display \(id) 20 seconds after the host let it go."
        }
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
        _ body: () async throws -> Result
    ) async throws -> Result {
        try await RunningApp.host.runInForeground { try await alone(body) }
    }

    /// The last `count` characters of the log the app writes for the run.
    private static func appLogEnd(_ count: Int) -> String {
        guard let path = RunningApp.host.launchLogPath else {
            return "The test host has no log path."
        }
        BaeLogger.flushLaunchLog()
        do {
            let log = try String(contentsOfFile: path, encoding: .utf8)
            return String(log.suffix(count))
        }
        catch {
            return "The test host could not read its log at \(path). \(error)"
        }
    }
}
