import BaeKitServices
import SwiftUI

/// What the started bae gives the tests that host views in it, without these
/// support files importing the app's own module (`bae`), which depends on
/// every app module. baeAppHost, which imports `bae`, sets `host` once the
/// bundle loads (`AppHost.register`), so a test module depends on the app
/// modules it tests alone.
@MainActor
enum RunningApp {
    /// The started bae, or a stand-in that fails every use until the bundle
    /// registers it.
    static var host: any RunningAppHost = NotRegistered()

    private struct NotRegistered: RunningAppHost {
        var libraryIsOpen: Bool { notRegistered() }
        var state: String { notRegistered() }
        var core: BaeKitServices.AppService? { notRegistered() }

        func install(
            _ view: some View,
            in surroundings: AppHostedWindow.Surroundings
        ) -> AnyView {
            notRegistered()
        }

        private func notRegistered() -> Never {
            preconditionFailure(
                "the bundle's principal class did not register the app (baeAppHost)"
            )
        }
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

    /// The service over the open library, nil while none is open.
    var core: BaeKitServices.AppService? { get }

    /// Installs what the app installs in its views' environment, and what
    /// `surroundings` adds to it, on a view of any type, so that the view's
    /// type reaches SwiftUI as the test made it.
    func install(
        _ view: some View,
        in surroundings: AppHostedWindow.Surroundings
    ) -> AnyView
}
