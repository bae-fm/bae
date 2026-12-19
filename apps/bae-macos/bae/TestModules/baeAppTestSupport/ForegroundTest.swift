import AppKit
import HostForeground
import Testing

@testable import ShotsHarness

/// A Mac test that holds the Mac's foreground for its whole length, for a case
/// whose own window outside the harness windows takes the key focus.
/// Parameterized tests reserve the foreground per case. A harness window's
/// case takes a turn only for the steps that need the key focus
/// (`HarnessWindow.withKeyFocus`).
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
        try await ForegroundTurn.take(using: session)
        let result: Result
        do {
            result = try await body()
        }
        catch {
            await ForegroundTurn.endRecordingFailure(using: session)
            throw error
        }
        try await ForegroundTurn.end(using: session)
        return result
    }

    /// The run's one giving up of the key focus that macOS gave the app as it
    /// launched.
    @MainActor
    private static var launchKeyFocus: Task<Void, any Error>?

    /// macOS activates the app as it launches, and an active app holds the
    /// Mac's key focus. Gives it up once for the run, in a turn of its own:
    /// each opener of a window calls this before it opens one. A case that
    /// already holds a turn gives the key focus up as its turn ends.
    @MainActor
    static func giveUpLaunchKeyFocus() async throws {
        if let launchKeyFocus { return try await launchKeyFocus.value }
        guard !KeyFocusCheck.turnHeld else { return }
        let givingUp = Task { @MainActor in
            guard NSApp.isActive else { return }
            try await run(using: RunningApp.host.foreground) {}
        }
        launchKeyFocus = givingUp
        try await givingUp.value
    }
}

/// The steps that begin and end a turn of the Mac's foreground, from the
/// runner's grant until `end`; `KeyFocusCheck.turnHeld` says whether one
/// lasts. While it does, the case may activate the app and make its windows
/// key; its end hands the key focus back, so that outside a turn the app is
/// never active and its windows take none of the keys typed at the Mac or of
/// the menus other runs' cases open.
@MainActor
enum ForegroundTurn {
    /// The app that the turn's end hands the key focus to.
    private static var returnApp: NSRunningApplication?

    /// Waits for the runner to grant a turn and takes it, and records the
    /// app that holds the Mac's key focus then as the one that gets it back
    /// as the turn ends (`ReturnApp`).
    static func take(using session: HostForeground) async throws {
        try await session.acquire()
        returnApp = ReturnApp.now()
        KeyFocusCheck.turnBegan()
    }

    /// Hands the key focus to the app that held it as the turn began, and
    /// releases the turn. Throws when the app stayed active or one of its
    /// windows stayed key, after releasing the turn all the same.
    static func end(using session: HostForeground) async throws {
        var kept: (any Error)?
        do {
            try await ForegroundTest.leaveKeyFocus(to: returnApp)
        }
        catch {
            kept = error
        }
        returnApp = nil
        KeyFocusCheck.turnEnded()
        try await session.release()
        if let kept { throw kept }
    }

    /// `end`, for a case that already failed: records each failure of the
    /// end as an issue of its own.
    static func endRecordingFailure(using session: HostForeground) async {
        do {
            try await end(using: session)
        }
        catch {
            Issue.record(
                error,
                "The case could not give up the Mac's foreground."
            )
        }
    }
}

/// The app that gets the Mac's key focus back as a turn ends: the app in
/// front as the turn began, or Finder when that was a test host. When a
/// turn's end leaves the choice to macOS, macOS can activate another run's
/// test host, whose window then becomes key outside that run's turn.
@MainActor
enum ReturnApp {
    /// The bundle identifiers of the apps that test runs host: the Mac window
    /// tests' and shots' host, the app the UI tests launch, and the hosted
    /// iPhone app. The person's own bae has another.
    private static let testHosts: Set<String> = [
        "fm.bae.desktop.xcode",
        "fm.bae.desktop.uitests",
        "fm.bae.bae",
    ]

    /// The app in front now, or Finder when that is a test host or no app
    /// is in front.
    static func now() -> NSRunningApplication? {
        let front = NSWorkspace.shared.frontmostApplication
        guard let front, !isTestHost(front) else { return finder }
        return front
    }

    /// Finder, which macOS keeps running.
    static var finder: NSRunningApplication? {
        NSRunningApplication.runningApplications(
            withBundleIdentifier: "com.apple.finder"
        )
        .first
    }

    private static func isTestHost(_ app: NSRunningApplication) -> Bool {
        app == NSRunningApplication.current
            || app.bundleIdentifier.map(testHosts.contains) == true
    }
}

extension ForegroundTest {
    /// The app stayed active after a turn or its launch, so it would take the
    /// Mac's key focus from the run that holds the next turn.
    struct KeyFocusKept: Error, CustomStringConvertible {
        let returnApp: NSRunningApplication

        var description: String {
            "the test host stayed active after it handed the key focus to \(returnApp), so it would take the Mac's key focus from the run that holds the next turn"
        }
    }

    /// One of the app's windows stayed key after the turn, such as a layer's
    /// panel, which can be key in the inactive app and then takes the keys
    /// typed for the run that holds the next turn.
    struct KeyWindowKept: Error, CustomStringConvertible {
        let window: NSWindow

        var description: String {
            "a \(type(of: window)) stayed key after the turn, so it would take the keys typed for the run that holds the next turn: close it before the turn ends"
        }
    }

    /// No app could take the key focus: the app in front as the turn began
    /// has quit, and Finder is not running.
    struct NoReturnApp: Error, CustomStringConvertible {
        var description: String {
            "the app in front as the turn began has quit and Finder is not running, so the test host has no app to hand the key focus to"
        }
    }

    /// macOS refused to activate the app the turn's end handed the key
    /// focus to.
    struct HandBackRefused: Error, CustomStringConvertible {
        let returnApp: NSRunningApplication

        var description: String {
            "macOS refused to activate \(returnApp) as the turn ended, so the test host would keep the Mac's key focus"
        }
    }

    /// Makes the app inactive by activating `returnApp`, or Finder when that
    /// has quit, and returns once AppKit says the app is inactive: an active
    /// app holds the Mac's key focus. macOS activates the app as it launches,
    /// and a case activates it during its turn. Throws when macOS refuses
    /// the activation, when the app stays active, or when one of its windows
    /// stays key.
    @MainActor
    static func leaveKeyFocus(
        to returnApp: NSRunningApplication?,
        within seconds: Double = 5
    ) async throws {
        let app = NSApplication.shared
        if app.isActive {
            let running = returnApp.flatMap { $0.isTerminated ? nil : $0 }
            guard let handedTo = running ?? ReturnApp.finder else {
                throw NoReturnApp()
            }
            guard handedTo.activate(from: .current, options: []) else {
                throw HandBackRefused(returnApp: handedTo)
            }
            do {
                try await Wait.until(
                    notices: [
                        Wait.Notice(
                            NSApplication.didResignActiveNotification,
                            of: nil
                        )
                    ],
                    by: ContinuousClock.now.advanced(by: .seconds(seconds))
                ) {
                    !app.isActive
                }
            }
            catch is Wait.TimedOut {
                throw KeyFocusKept(returnApp: handedTo)
            }
        }
        if let key = app.keyWindow { throw KeyWindowKept(window: key) }
    }
}
