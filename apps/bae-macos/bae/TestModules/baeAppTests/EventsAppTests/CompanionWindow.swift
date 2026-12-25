import AppKit
import SwiftUI
import Testing

@testable import BaeKitViews
@testable import bae
@testable import baeAppTestSupport

/// Runs `body` with `delegate` as the application's delegate, where the main
/// menu's commands for the app go, and then puts the running app's delegate
/// back. The test host's own delegate builds no application services, so its
/// Settings command is disabled.
@MainActor
func asApplicationDelegate(
    _ delegate: AppDelegate,
    _ body: () async throws -> Void
) async throws {
    let running = NSApp.delegate
    NSApp.delegate = delegate
    defer { NSApp.delegate = running }
    try await body()
}

/// A window of the test's own that stands for one the app opens beside the
/// main window, such as Settings or the Storage Manager. The app shows the
/// window its delegate already has, so a test puts this one there: a window
/// the app makes itself has no place on the test's display.
@MainActor
struct CompanionWindow {
    let controller: HostingWindowController
    let window: NSWindow

    init(modalWindows: ModalWindows, size: CGSize) throws {
        controller = HostingWindowController(
            content: EmptyView().modalWindows(modalWindows),
            contentSize: size,
            sizing: [],
            bridging: [],
            window: { PointerOutsideWindow(contentViewController: $0) },
            onClose: {}
        )
        window = try #require(controller.window)
        window.animationBehavior = .none
        try LeasedDisplay.put(window)
    }
}
