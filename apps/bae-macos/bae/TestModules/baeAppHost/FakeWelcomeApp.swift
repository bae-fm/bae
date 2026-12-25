import AppKit
import BaeKit
import BaeKitServices
import BaeKitViews
import FakeCore
import MacComponents
import SettingsWindow
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The app's primary window over a test's fake host, which starts as the app
/// does before a library opens.
@MainActor
struct FakeWelcomeApp {
    typealias OpenHandle =
        @Sendable (String, Bool, BridgeLibraryOpening) throws -> AppHandle

    let window: NSWindow
    let counter: ViewWorkCounter
    let delegate: AppDelegate
    let host: FakeBridgeHost

    var libraryIsOpen: Bool { delegate.hasShell }
    var libraryChange: String? { delegate.libraryChange }

    /// Runs the File menu's New Library….
    func chooseNewLibrary() { delegate.newLibrary(nil) }

    /// Picks the library titled `title` in File ▸ Open Library.
    func chooseInOpenLibrary(_ title: String) throws {
        let menu = delegate.openLibraryMenu.menu
        let item = try #require(
            menu.item(withTitle: title),
            "Open Library lists \(menu.items.map(\.title))"
        )
        // The item's action goes to NSApp's delegate, which in a test is the
        // test host's own, so it goes to the delegate under test instead.
        item.target = delegate
        menu.update()
        try #require(item.isEnabled)
        menu.performActionForItem(at: menu.index(of: item))
    }

    /// Shows Restore this library, as after another of the person's devices
    /// replaced their keys.
    func restoreOver(libraryId: String) {
        delegate.presentDeviceRestore(libraryId: libraryId)
    }

    /// Returns once the app has settled, the open, close or reset of a
    /// library included, and `condition` holds.
    func settle(_ condition: @MainActor () throws -> Bool = { true })
        async throws
    {
        try await Wait.untilSettled(
            window: window,
            fake: host.line,
            condition,
            libraryChange: { libraryChange }
        )
    }

    /// `settle` while the app's loading screen stays up, as it does while a
    /// call the test holds runs: `settle` itself waits for that screen to go.
    func settleLoading(_ condition: @MainActor () throws -> Bool) async throws {
        try await Wait.untilSettled(
            window: window,
            fake: host.line,
            condition
        )
    }

    /// Runs `body` over the app after `launch` has started it, which shows
    /// the welcome screen unless a test launches the app another way.
    static func with<Result>(
        host: FakeBridgeHost,
        wiring: HostWiring,
        scannerCamera: @escaping ScannerCamera,
        openLocalHandle: @escaping OpenHandle,
        launch: (AppDelegate) -> Void = { $0.presentWelcome(mode: nil) },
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
            launch(delegate)
            return try await PrimaryWindow.with(
                over: delegate,
                afterShutdown: {
                    delegate.appService?.deactivateMediaControls()
                }
            ) { window, counter in
                try await body(
                    Self(
                        window: window,
                        counter: counter,
                        delegate: delegate,
                        host: host
                    )
                )
            }
        }
    }
}
