import BaeKitServices
import SwiftUI

/// What the started bae gives the tests that host views in it, without these
/// support files importing the app's own module (`bae`), which depends on
/// every app module. baeAppHost, which imports `bae`, sets each member once
/// the bundle loads (`AppHost.register`), so a test module depends on the app
/// modules it tests alone.
@MainActor
enum RunningApp {
    /// Whether the app has opened its library and started its services.
    static var libraryIsOpen: () -> Bool = { notRegistered() }

    /// Where the app stands while its library is not open, in words that a
    /// failure shows.
    static var state: () -> String = { notRegistered() }

    /// The service over the open library, nil while none is open.
    static var core: () -> BaeKitServices.AppService? = { notRegistered() }

    /// What installs the app's environment in a view.
    static var installer: any AppEnvironmentInstaller = NotRegistered()

    private struct NotRegistered: AppEnvironmentInstaller {
        func install(
            _ view: some View,
            in surroundings: AppHostedWindow.Surroundings
        ) -> AnyView {
            RunningApp.notRegistered()
        }
    }

    fileprivate static func notRegistered() -> Never {
        preconditionFailure(
            "the bundle's principal class did not register the app (baeAppHost)"
        )
    }
}

/// Installs what the app installs in its views' environment, and what
/// `surroundings` adds to it, on a view of any type, so that the view's type
/// reaches SwiftUI as the test made it.
@MainActor
protocol AppEnvironmentInstaller {
    func install(
        _ view: some View,
        in surroundings: AppHostedWindow.Surroundings
    ) -> AnyView
}
