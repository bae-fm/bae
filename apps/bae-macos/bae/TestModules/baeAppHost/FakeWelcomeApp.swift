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

    /// The primary window as the test began.
    let opened: NSWindow
    /// The primary window the app has open, or the one a test closed.
    var window: NSWindow { delegate.mainWindow?.window ?? opened }
    let counter: ViewWorkCounter
    let delegate: AppDelegate
    let host: FakeBridgeHost

    var libraryIsOpen: Bool { delegate.hasShell }
    var libraryChange: String? { delegate.libraryChange }

    /// Chooses the item `title` of the File menu, which runs on this app's
    /// delegate and the window's controller.
    func chooseInFileMenu(_ title: String) async throws {
        try await asApplicationDelegate(delegate) {
            try MenuLookup.choose(title, inMainMenu: "File")
        }
    }

    /// Whether the File menu's item `title` is on, as this app's delegate and
    /// the window's controller validate it.
    func isOnInFileMenu(_ title: String) async throws -> Bool {
        var isOn = false
        try await asApplicationDelegate(delegate) {
            isOn = try MenuLookup.validated(title, inMainMenu: "File")
                .isEnabled
        }
        return isOn
    }

    /// Shows Restore this library, as after another of the person's devices
    /// replaced their keys.
    func restoreOver(libraryId: String) {
        delegate.presentDeviceRestore(
            libraryId: libraryId,
            warning: .restoreFromCloudWarning
        )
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
    /// the welcome screen unless a test launches the app another way. `links`
    /// records the addresses that its window opens.
    static func with<Result>(
        host: FakeBridgeHost,
        wiring: HostWiring,
        scannerCamera: @escaping ScannerCamera,
        links: OpenedLinks = OpenedLinks(),
        openLocalHandle: @escaping OpenHandle,
        launch: (AppDelegate) -> Void = { $0.screen = .home },
        _ body: (FakeWelcomeApp) async throws -> Result
    ) async throws -> Result {
        try await GridHost.alone {
            defer { host.line.close() }
            let recorder = MotionRecorder()
            let delegate = AppDelegate.overFake(
                host,
                wiring: wiring,
                restoresPlaybackOnLaunch: true,
                scannerCamera: scannerCamera,
                openLocalHandle: openLocalHandle,
                makeMainWindow: PrimaryWindow.maker(
                    recorder: recorder,
                    links: links
                )
            )
            launch(delegate)
            return try await PrimaryWindow.opened(
                by: delegate,
                afterShutdown: {
                    delegate.appService?.deactivateMediaControls()
                }
            ) { window in
                try await body(
                    Self(
                        opened: window,
                        counter: recorder.viewWork,
                        delegate: delegate,
                        host: host
                    )
                )
            }
        }
    }
}
