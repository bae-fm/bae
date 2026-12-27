import AppKit

@testable import MacServices
@testable import bae
@testable import baeAppTestSupport

/// The steps of a case that need the Mac's key focus (`KeyFocusScope`).
extension HarnessWindow {
    /// Runs `body` with the window as the key window of the active app, and
    /// returns what `body` returns.
    /// Typed keys, the main menu's commands, a sheet's life, an open menu's
    /// life and a step whose behavior or budget differs in the inactive app
    /// go in such a scope; clicks, scrolls, reads and counts that behave the
    /// same in the inactive app stay outside it. A press on a table's row in
    /// a window that can become key needs a scope too, since the table drops
    /// it in one that is not key; a case that takes the key focus for nothing
    /// else opens its window with `takesKey: false`.
    ///
    /// When the case holds no turn, the scope takes the Mac's foreground
    /// turn first, and as it leaves, it hands the key focus to the app in
    /// front before the turn, gives the turn back, and waits until the window
    /// has drawn again as an inactive app's, so that a count after the scope
    /// starts from a settled window. A layer's panel
    /// closes inside the scope. Inside a turn the case already holds, it only
    /// makes the window key. A count runs whole inside one scope or whole
    /// outside every scope: `CountedInteraction` fails a count during which
    /// bae's activation changes.
    ///
    /// Each take waits in the Mac's queue for the turns of other runs. Making
    /// the window key took 0.01 to 0.14 s on an idle Mac and 0.44 s (median)
    /// on a loaded one, and handing the key focus back took 0.01 to 0.05 s
    /// and 0.37 s, before the window's redraw settles. Two steps that need
    /// the key focus with less than that between them go in one scope.
    func withKeyFocus<Result>(
        _ body: () async throws -> Result
    ) async throws -> Result {
        try await KeyFocusScope.run(
            window,
            settle: {
                try await settled("the window to draw as an inactive app's") {
                    !window.isKeyWindow
                }
            },
            body
        )
    }

    /// Runs `body`, which clicks a table's rows and may need the key focus
    /// for nothing else: in a key focus scope (`withKeyFocus`), or with none in
    /// a window that never takes the key focus, whose tables take each press
    /// as it is.
    func withKeyFocusIfWindowTakesKey<Result>(
        _ body: () async throws -> Result
    ) async throws -> Result {
        guard window.canBecomeKey else { return try await body() }
        return try await withKeyFocus(body)
    }

    /// Makes the window, or `sheet` while one is attached to it, the
    /// application's key window, which the main menu's commands and typed keys
    /// reach, inside a key focus scope (`withKeyFocus`) that already holds the
    /// case's turn, as when a sheet opens in the scope.
    func focus(_ sheet: NSWindow? = nil) async throws {
        try await KeyFocusScope.makeKey(sheet ?? window)
    }

    /// Closes the sheets and viewers a case left open, and returns once the
    /// window is key again, with no sheet or layer panel over it: a key
    /// focus scope that ends with a layer's panel open would leave that panel
    /// key in the inactive app (`ForegroundTest.leaveKeyFocus`). The viewers'
    /// layers close first, while the sheet they show over is still open.
    func closeSheetsAndViewerWithKeyFocus() async throws {
        target.uiStore.closeLightbox()
        target.uiStore.dismissDocument()
        try await settled("the viewers to close (key \(keyWindowName))") {
            NSApp.keyWindow === (window.attachedSheet ?? window)
        }
        await closeSheetsAndViewer()
        try await settled("the sheets to close (key \(keyWindowName))") {
            window.attachedSheet == nil && NSApp.keyWindow === window
        }
    }

    /// The type of the app's key window and of its content, for a failure.
    private var keyWindowName: String {
        guard let key = NSApp.keyWindow else { return "none" }
        let content = key.contentView.map { " \(Swift.type(of: $0))" } ?? ""
        return "\(Swift.type(of: key))\(content)"
    }
}
