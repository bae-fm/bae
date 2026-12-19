import AppKit
import Testing

@testable import ShotsHarness

/// The steps of a Mac case that need the Mac's key focus, run in a foreground
/// turn that lasts only as long as they do (`run`).
@MainActor
enum KeyFocusScope {
    /// Runs `body` with `window`, or `key` when it names another window,
    /// such as a sheet of `window`, as the key window of the active app, and
    /// returns what `body` returns. With `makesKey` false the scope only
    /// activates the app, as a borderless window, which never becomes key,
    /// needs.
    ///
    /// When the case holds no turn, the scope takes the Mac's foreground turn
    /// first, and as it leaves, it hands the key focus back
    /// (`ForegroundTurn.end`), gives the turn back, and runs `settle`, which
    /// returns once `window` has drawn again as an inactive app's, so that a
    /// count after the scope starts from a settled window. A sheet may stay
    /// open after the scope, and a layer's panel may not: it would stay key
    /// in the inactive app. Inside a turn
    /// the case already holds, an outer scope's or one that lasts the whole
    /// case (`ForegroundTest`), it only makes the window key.
    static func run<Result>(
        _ window: NSWindow,
        key: NSWindow? = nil,
        makesKey: Bool = true,
        settle: @MainActor () async throws -> Void,
        _ body: () async throws -> Result
    ) async throws -> Result {
        let focused = makesKey ? key ?? window : nil
        guard !KeyFocusCheck.turnHeld else {
            try await focus(focused)
            return try await body()
        }
        let session = try #require(
            RunningApp.registeredHost,
            "The test bundle did not register its Mac app."
        )
        .foreground
        try await ForegroundTurn.take(using: session)
        let result: Result
        do {
            try await focus(focused)
            result = try await body()
        }
        catch {
            await ForegroundTurn.endRecordingFailure(using: session)
            throw error
        }
        try await ForegroundTurn.end(using: session)
        try await settle()
        return result
    }

    /// Activates the app and makes `window` its key window, or only
    /// activates the app when `window` is nil. `run` calls it once the case
    /// holds a turn.
    private static func focus(_ window: NSWindow?) async throws {
        if let window {
            try await makeKeyInTurn(window)
        }
        else {
            try await ForegroundTest.activate()
        }
    }

    /// Activates the app and makes `window` its key window, which the main
    /// menu's commands and typed keys reach, for a step inside a scope that
    /// already holds the case's turn, such as a sheet that opens in the
    /// scope. Fails when the case holds no turn.
    static func makeKey(_ window: NSWindow) async throws {
        try #require(
            KeyFocusCheck.turnHeld,
            "a case takes the key focus only in a foreground turn: run the steps that need it in a key focus scope (HarnessWindow.withKeyFocus)"
        )
        try await makeKeyInTurn(window)
    }

    private static func makeKeyInTurn(_ window: NSWindow) async throws {
        try await ForegroundTest.activate()
        if window.isKeyWindow { return }
        window.makeKeyAndOrderFront(nil)
        do {
            try await Wait.until(
                notices: [
                    Wait.Notice(NSWindow.didBecomeKeyNotification, of: window)
                ],
                by: ContinuousClock.now.advanced(by: .seconds(5))
            ) {
                window.isKeyWindow
            }
        }
        catch is Wait.TimedOut {
            let key =
                NSApp.keyWindow.map {
                    "\($0.className) \($0.windowNumber) \($0.identifier?.rawValue ?? "")"
                } ?? "no key window"
            let state = [
                "app active \(NSApp.isActive)",
                "window visible \(window.isVisible)",
                "window can become key \(window.canBecomeKey)",
                "test window \(window.windowNumber)",
                "key window \(key)",
            ]
            .joined(separator: ", ")
            throw Wait.Unsettled(
                what: "the test window to become key",
                busy: state
            )
        }
    }
}
