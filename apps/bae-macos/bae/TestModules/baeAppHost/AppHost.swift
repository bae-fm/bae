import AppKit
import BaeKitServices
import BaeKitViews
import FakeCore
import HostForeground
import SwiftUI
import XCTest

@testable import BaeKit
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport

/// The started bae, which the test support reaches through `RunningApp` and
/// the tests of the app's own module through `AppHost.delegate` and the
/// `GridHost` members here.
@MainActor
enum AppHost {
    nonisolated static var foreground: ForegroundTest {
        ForegroundTest()
    }

    /// Gives the test support what it reads of the app, turns off the slide of
    /// AppKit's sheets, and starts the check that fails a case whose window
    /// becomes key outside a turn. A bundle's principal class calls it before
    /// the first test.
    static func register(foreground: HostForeground) {
        turnOffSheetSlide()
        KeyFocusCheck.install()
        RunningApp.registeredHost = Host(
            foreground: foreground,
            launchLogPath: BaeLogger.launchLogPath
        )
    }

    /// Makes AppKit's sheets, alerts among them, open and close at once.
    ///
    /// AppKit slides each sheet for about 0.27 s as it opens and again as it
    /// closes, and holds the main thread meanwhile. `NSSheetAnimationTime` is
    /// an undocumented default that gives the slide's length in seconds, which
    /// AppKit reads at the first sheet of the launch. No documented setting of
    /// the app turns the slide off: AppKit reads neither a sheet's
    /// `animationBehavior` nor `NSWindowResizeTime` for it, and Reduce motion
    /// is a setting of the whole Mac. `SheetSlideTests` fails when AppKit
    /// stops reading the default.
    private static func turnOffSheetSlide() {
        UserDefaults.standard.register(defaults: ["NSSheetAnimationTime": 0])
    }

    private struct Host: RunningAppHost {
        let foreground: HostForeground
        let launchLogPath: String?

        func flushLaunchLog() { BaeLogger.flushLaunchLog() }

        var libraryIsOpen: Bool {
            guard case .home = AppHost.delegate.screen else { return false }
            return AppHost.delegate.appService?.mainAppMenuTarget != nil
        }

        var state: String {
            "the screen is \(AppHost.delegate.screen), the load error \(String(describing: AppHost.delegate.loadError))"
        }

        var core: BaeKitServices.AppService? { AppHost.delegate.appService }

        var libraryChange: String? { AppHost.delegate.libraryChange }

        func withFakeEnvironment<Result>(
            for view: some View,
            in surroundings: AppHostedWindow.Surroundings,
            _ body: @MainActor (AnyView, OwedAnswers) async throws -> Result
        ) async throws -> Result {
            try await FakeApp.with(albums: []) { app in
                try await body(
                    AppHost.installed(
                        view,
                        in: surroundings,
                        over: app.service
                    ),
                    app.line
                )
            }
        }
    }

    static var delegate: AppDelegate {
        guard let delegate = NSApp.delegate as? AppDelegate else {
            preconditionFailure("the test host is not bae")
        }
        return delegate
    }

    /// `view` inside `surroundings` over the stores of `service`.
    static func installed(
        _ view: some View,
        in surroundings: AppHostedWindow.Surroundings,
        over service: bae.AppService
    ) -> AnyView {
        // A view the window hosts apart from its own tree draws with what
        // the layer environment installs, as in the app's window.
        switch surroundings {
        case .stores:
            AnyView(
                service.installEnvironment(view)
                    .layerEnvironment { service.installEnvironment($0) }
            )
        case .mainWindow:
            AnyView(
                service.installEnvironment(view)
                    .mainWindowPreviewEnvironment()
                    .windowBackground()
                    .layerEnvironment {
                        service.installEnvironment($0)
                            .mainWindowPreviewEnvironment()
                    }
            )
        }
    }
}

extension GridHost {
    /// The open library's menu target, once the app has opened it.
    static func library() async throws -> MainAppMenuTarget {
        try await service().mainAppMenuTarget
    }

    /// The app's service over the open library, once the app has opened it
    /// (`core`).
    static func service() async throws -> bae.AppService {
        _ = try await core()
        guard let service = AppHost.delegate.appService else {
            preconditionFailure("the library closed while a test began")
        }
        return service
    }
}

/// The bundle's principal class registers its Mac app with the runner, turns
/// on the app's accessibility elements and drops the person's input while the
/// bundle runs.
@objc(AppHostRegistered)
class AppHostRegistered: NSObject, XCTestObservation {
    private let foreground: HostForeground

    /// The drop, which lasts as long as the bundle's run.
    private let personInput: PersonInputDrop

    override init() {
        foreground = MainActor.assumeIsolated {
            HostForeground(
                address: ProcessInfo.processInfo.environment["BAE_FOREGROUND"]
            )
        }
        personInput = MainActor.assumeIsolated {
            IgnoresThePersonsInput.startDrop()
        }
        super.init()
        XCTestObservationCenter.shared.addTestObserver(self)
    }

    func testBundleWillStart(_ testBundle: Bundle) {
        MainActor.assumeIsolated { [foreground] in
            AccessibilityElements.turnOn()
            AppHost.register(foreground: foreground)
        }
    }

    func testBundleDidFinish(_ testBundle: Bundle) {
        MainActor.assumeIsolated { [foreground] in
            foreground.finish()
            RunningApp.registeredHost = nil
        }
    }
}

extension AppDelegate {
    /// The open, close or reset of a library that the delegate runs, in words
    /// a test's failure shows; nil while it runs none. The delegate shows the
    /// loading screen from the moment it starts one until the screen that
    /// follows it replaces it.
    var libraryChange: String? {
        guard case .loading(let work) = screen else { return nil }
        return "the app's loading screen waits on \(work)"
    }
}
