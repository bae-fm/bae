import BaeKitServices
import HostForeground
import SwiftUI

/// What the started bae gives the tests that host views in it, without these
/// support files importing the app's own module (`bae`), which depends on
/// every app module. XCTest starts the bundle through baeAppHost, which
/// installs the host before Swift Testing runs its cases.
@MainActor
enum RunningApp {
    static var registeredHost: (any RunningAppHost)?

    static var host: any RunningAppHost {
        guard let registeredHost else {
            preconditionFailure(
                "The test bundle did not register its Mac app."
            )
        }
        return registeredHost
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

    /// Installs what the app installs in its views' environment, and what
    /// `surroundings` adds to it, on a view of any type, so that the view's
    /// type reaches SwiftUI as the test made it.
    func install(
        _ view: some View,
        in surroundings: AppHostedWindow.Surroundings
    ) -> AnyView
}
