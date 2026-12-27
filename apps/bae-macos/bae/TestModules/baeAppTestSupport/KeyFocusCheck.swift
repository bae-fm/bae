import AppKit
import OSLog
import Testing

@testable import ShotsHarness

private let keyFocusLogger = Logger.bae("KeyFocusCheck")

/// Fails a Mac case that can take the Mac's key focus while it holds no
/// foreground turn (`ForegroundTest`).
///
/// A window that becomes key takes the Mac's key focus from whatever app
/// held it, and an iPhone case's menu tracks through that focus during the
/// iPhone case's turn. A layer's panel, bae's menus and a popover that takes
/// the keyboard are non-activating panels, which become key while the test
/// host is in the background. A sheet, an alert among them, becomes key
/// while the host is the active app, which it stays after a turn that
/// activated it until another app activates. The check fails a case for
/// each window that becomes key outside a turn, and for each sheet that
/// begins outside one, whether or not the host is active then.
///
/// A window usually becomes key, and a sheet begins, on a later pass of the
/// run loop than the call that showed it, outside the case's task, where an
/// issue names no case. A hosted window that is open then reports it in its
/// case as it closes (`reporting`); with none open, the run gets the issue.
@MainActor
enum KeyFocusCheck {
    /// One change outside a turn, numbered in the run's order of such
    /// changes.
    private struct Change {
        let number: Int
        let what: String
    }

    /// Whether a case of the run holds the foreground now.
    private(set) static var turnHeld = false
    /// How many hosted windows are open now, each of which reports the
    /// changes made while it was open.
    private static var reporters = 0
    private static var unreported: [Change] = []
    private static var count = 0
    private static var observers: [NSObjectProtocol] = []

    /// Starts watching key windows and sheets, once for the run, before its
    /// first case.
    static func install() {
        guard observers.isEmpty else { return }
        observers = [
            NotificationCenter.default.addObserver(
                forName: NSWindow.didBecomeKeyNotification,
                object: nil,
                queue: nil
            ) { notice in
                let window = notice.object as? NSWindow
                MainActor.assumeIsolated {
                    changed("\(describe(window)) became key")
                }
            },
            NotificationCenter.default.addObserver(
                forName: NSWindow.willBeginSheetNotification,
                object: nil,
                queue: nil
            ) { notice in
                let window = notice.object as? NSWindow
                MainActor.assumeIsolated {
                    changed("a sheet began on \(describe(window))")
                }
            },
        ]
    }

    /// Notes that a case holds the foreground from now until `turnEnded`.
    static func turnBegan() {
        turnHeld = true
    }

    static func turnEnded() {
        turnHeld = false
    }

    /// Runs `body`, which hosts a window, and then records in the calling
    /// case an issue for each change outside a turn while `body` ran.
    static func reporting<Result>(
        _ body: @MainActor () async throws -> Result
    ) async throws -> Result {
        let mark = count
        reporters += 1
        defer {
            reporters -= 1
            let changes = unreported.filter { $0.number > mark }
            unreported.removeAll { $0.number > mark }
            for change in changes { record(change.what) }
        }
        return try await body()
    }

    private static func changed(_ what: String) {
        guard !turnHeld else { return }
        keyFocusLogger.error(message(what))
        if Test.current == nil, reporters > 0 {
            count += 1
            unreported.append(Change(number: count, what: what))
        }
        else {
            record(what)
        }
    }

    private static func record(_ what: String) {
        Issue.record(Comment(rawValue: message(what)))
    }

    /// The type of `window` and of its content, for a failure.
    static func describe(_ window: NSWindow?) -> String {
        guard let window else { return "a window" }
        let content =
            window.contentView.map { " showing \(type(of: $0))" } ?? ""
        return "a \(type(of: window))\(content)"
    }

    private static func message(_ what: String) -> String {
        "\(what) while no case held a foreground turn, which can take the Mac's key focus from an iPhone case's menu. Run the step that shows the window in a key focus scope (HarnessWindow.withKeyFocus), or give the case a turn (AppHost.foreground). A window that shows an NSRemoteView beside a focused field is AutoFill's. The test host starts with the user default NSAutoFillHeuristicsEnabled off (bazel/macos/tests.bzl), so check that macOS still reads that default."
    }
}
