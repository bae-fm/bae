import AppKit
import BaeKit
import BaeKitViews
import SwiftUI

@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport

/// The started bae, which the test support reaches through `RunningApp` and
/// the tests of the app's own module through `GridHost`'s members here.
@MainActor
enum AppHost {
    /// Gives the test support what it reads of the app. A bundle's principal
    /// class calls it before the first test.
    static func register() {
        RunningApp.libraryIsOpen = { libraryIsOpen }
        RunningApp.state = {
            "the screen is \(delegate.screen), the load error \(String(describing: delegate.loadError))"
        }
        RunningApp.core = { delegate.appService }
        RunningApp.installer = Installer()
    }

    private struct Installer: AppEnvironmentInstaller {
        func install(
            _ view: some View,
            in surroundings: AppHostedWindow.Surroundings
        ) -> AnyView {
            guard let service = AppHost.delegate.appService else {
                preconditionFailure("the library closed while a test began")
            }
            return AppHost.installed(view, in: surroundings, over: service)
        }
    }

    static var delegate: AppDelegate {
        guard let delegate = NSApp.delegate as? AppDelegate else {
            preconditionFailure("the test host is not bae")
        }
        return delegate
    }

    private static var libraryIsOpen: Bool {
        guard case .home = delegate.screen else { return false }
        return delegate.appService?.mainAppMenuTarget != nil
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
    /// The app's delegate.
    static var delegate: AppDelegate { AppHost.delegate }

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

extension AppHostedWindow {
    /// `view` inside `surroundings` over the stores of `service`.
    static func installed(
        _ view: some View,
        in surroundings: Surroundings,
        over service: bae.AppService
    ) -> AnyView {
        AppHost.installed(view, in: surroundings, over: service)
    }
}

/// Registers the app with the test support and drops what the person does at
/// the Mac while an app-hosted test bundle runs, for the bundles that need no
/// wait for the library. The bundles name this class as their principal
/// class, so XCTest creates it as the bundle loads.
@objc(AppHostRegistered)
final class AppHostRegistered: NSObject {
    /// The drop, which lasts as long as the bundle's run.
    private let personInput: PersonInputDrop

    override init() {
        personInput = MainActor.assumeIsolated {
            AppHost.register()
            return IgnoresThePersonsInput.startDrop()
        }
        super.init()
    }
}
