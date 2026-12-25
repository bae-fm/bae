import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import FakeCore
import MacComponents
import SettingsWindow
import Testing

@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The app's primary window before a library opens, with a test's fake host.
@MainActor
struct FakeWelcomeApp {
    typealias OpenHandle =
        @Sendable (String, Bool, BridgeLibraryOpening) throws -> AppHandle

    let window: NSWindow
    let counter: ViewWorkCounter
    let delegate: AppDelegate

    var libraryIsOpen: Bool { delegate.hasShell }
    var libraryChange: String? { delegate.libraryChange }

    /// Runs the File menu's New Library….
    func chooseNewLibrary() { delegate.newLibrary(nil) }

    /// Shows Restore this library, as after another of the person's devices
    /// replaced their keys.
    func restoreOver(libraryId: String) {
        delegate.presentDeviceRestore(libraryId: libraryId)
    }

    static func with<Result>(
        host: FakeBridgeHost,
        wiring: HostWiring,
        scannerCamera: @escaping ScannerCamera,
        openLocalHandle: @escaping OpenHandle,
        _ body: (FakeWelcomeApp) async throws -> Result
    ) async throws -> Result {
        try await GridHost.alone {
            defer { host.line.close() }
            let delegate = AppDelegate.overFake(
                host,
                wiring: wiring,
                restoresPlaybackOnLaunch: true,
                scannerCamera: scannerCamera,
                openLocalHandle: openLocalHandle
            )
            delegate.presentWelcome(mode: nil)
            return try await PrimaryWindow.with(
                over: delegate,
                afterShutdown: {
                    delegate.appService?.deactivateMediaControls()
                }
            ) { window, counter in
                try await body(
                    Self(window: window, counter: counter, delegate: delegate)
                )
            }
        }
    }
}
