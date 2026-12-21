import BaeKitServices
import FakeCore
import HostForeground
import SwiftUI
import Testing

/// What the started bae gives the tests that host views in it, without these
/// support files importing the app's own module (`bae`), which depends on
/// every app module. XCTest starts the bundle through baeAppHost, which
/// installs the host before Swift Testing runs its cases.
@MainActor
enum RunningApp {
    static var registeredHost: (any RunningAppHost)?

    private static let unregistered =
        "The test bundle did not register its Mac app."

    static var host: any RunningAppHost {
        guard let registeredHost else {
            preconditionFailure(unregistered)
        }
        return registeredHost
    }

    /// The host for a caller that can throw: without one the running test
    /// fails, and the test process goes on.
    static func requireHost() throws -> any RunningAppHost {
        try #require(registeredHost, "\(unregistered)")
    }
}

/// The started bae, as the test support reads it.
@MainActor
protocol RunningAppHost {
    /// Whether the app has opened its library and started its services.
    var libraryIsOpen: Bool { get }

    /// Where the app stands while its library is not open, in words that a
    /// failure shows.
    var state: String { get }

    /// The file that the logger opened for this launch.
    var launchLogPath: String? { get }

    /// Writes what the logger still buffers to that file.
    func flushLaunchLog()

    /// The service over the open library, nil while none is open.
    var core: BaeKitServices.AppService? { get }

    /// What the app's loading screen waits on while the app opens, closes or
    /// resets a library, in words that a failure shows; nil while the app
    /// shows no loading screen.
    var libraryChange: String? { get }

    /// The bundle's connection to the runner that hands out the Mac's
    /// foreground turns (`ForegroundTurn`).
    var foreground: HostForeground { get }

    /// Build the app's environment for a component over a fresh empty library.
    func withFakeEnvironment<Result>(
        for view: some View,
        in surroundings: AppHostedWindow.Surroundings,
        _ body: @MainActor (AnyView, OwedAnswers) async throws -> Result
    ) async throws -> Result
}
