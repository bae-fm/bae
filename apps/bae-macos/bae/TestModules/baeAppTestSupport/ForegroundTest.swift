import AppKit
import HostForeground
import Testing

@testable import ShotsHarness

/// A Mac test that holds the Mac's foreground for its whole length, for a case
/// whose own window outside the harness windows takes the key focus.
/// Parameterized tests reserve the foreground per case. A harness window's
/// case takes a turn from its first step that needs the key focus
/// (`HarnessWindow.focus`).
struct ForegroundTest: TestTrait, TestScoping {
    @MainActor
    func provideScope(
        for test: Test,
        testCase: Test.Case?,
        performing function: @Sendable () async throws -> Void
    ) async throws {
        try await Self.run(using: RunningApp.host.foreground, function)
    }

    func scopeProvider(for test: Test, testCase: Test.Case?) -> Self? {
        testCase == nil ? nil : self
    }

    /// The accessory app needs a window on its display to activate.
    /// The test reserves the turn before opening that window.
    @MainActor
    static func activate() async throws {
        guard !NSApp.isActive else { return }
        NSApp.activate(ignoringOtherApps: true)
        try await Wait.until(
            notices: [
                Wait.Notice(
                    NSApplication.didBecomeActiveNotification,
                    of: NSApp
                )
            ],
            by: ContinuousClock.now.advanced(by: .seconds(5))
        ) {
            NSApp.isActive
        }
    }

    /// Runs `body` during a turn of its own.
    @MainActor
    static func run<Result>(
        using session: HostForeground,
        _ body: @MainActor () async throws -> Result
    ) async throws -> Result {
        let turn = try await ForegroundTurn.take(using: session)
        let result: Result
        do {
            result = try await body()
        }
        catch {
            await turn.endRecordingFailure()
            throw error
        }
        try await turn.end()
        return result
    }
}

/// One turn of the Mac's foreground, from the runner's grant until `end`. While
/// it lasts, the case may activate the app and make its windows key; its end
/// gives the key focus up, so that outside a turn the app is never active
/// and its windows take none of the keys typed at the Mac or of the menus
/// other runs' cases open.
@MainActor
final class ForegroundTurn {
    private let session: HostForeground

    private init(session: HostForeground) {
        self.session = session
    }

    /// Waits for the runner to grant a turn and takes it.
    static func take(using session: HostForeground) async throws
        -> ForegroundTurn
    {
        try await session.acquire()
        KeyFocusCheck.turnBegan()
        return ForegroundTurn(session: session)
    }

    /// Gives the key focus up and releases the turn. Throws when the app
    /// stayed active, after releasing the turn all the same.
    func end() async throws {
        var kept: (any Error)?
        do {
            try await ForegroundTest.leaveKeyFocus()
        }
        catch {
            kept = error
        }
        KeyFocusCheck.turnEnded()
        try await session.release()
        if let kept { throw kept }
    }

    /// `end`, for a case that already failed: records each failure of the
    /// end as an issue of its own.
    func endRecordingFailure() async {
        do {
            try await end()
        }
        catch {
            Issue.record(
                error,
                "The case could not give up the Mac's foreground."
            )
        }
    }
}

extension ForegroundTest {
    /// The app stayed active after a turn or its launch, so it would take the
    /// Mac's key focus from the run that holds the next turn.
    struct KeyFocusKept: Error, CustomStringConvertible {
        var description: String {
            "the test host stayed active, so it would take the Mac's key focus from the run that holds the next turn"
        }
    }

    /// Makes the app inactive and returns once AppKit says it is: an active
    /// app holds the Mac's key focus. macOS activates the app as it launches,
    /// and a case activates it during its turn. `NSApp.deactivate` can leave
    /// the app active while no other app takes the focus, so the app hides,
    /// which makes macOS activate another, and shows its windows again
    /// without activating, however the wait ends.
    @MainActor
    static func leaveKeyFocus(within seconds: Double = 5) async throws {
        let app = NSApplication.shared
        defer { if app.isHidden { app.unhideWithoutActivation() } }
        do {
            try await Wait.until(
                notices: [
                    Wait.Notice(
                        NSApplication.didResignActiveNotification,
                        of: nil
                    ),
                    Wait.Notice(NSApplication.didHideNotification, of: nil),
                ],
                by: ContinuousClock.now.advanced(by: .seconds(seconds))
            ) {
                if app.isActive, !app.isHidden { app.hide(nil) }
                return !app.isActive
            }
        }
        catch is Wait.TimedOut {
            throw KeyFocusKept()
        }
    }
}
