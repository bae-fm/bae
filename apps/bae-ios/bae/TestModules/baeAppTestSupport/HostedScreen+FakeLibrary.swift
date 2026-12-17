import BaeKit
import FakeCore
import SwiftUI
import XCTest

@testable import IosServices
@testable import IosSession

extension HostedScreen {
    /// A screen over the open library's services and session alerts.
    static func fakeView(
        _ root: some View,
        in library: FakeLibrary,
        for test: HostedTestCase
    ) async throws -> HostedScreen {
        try await shownOnFakeLibrary(
            library.service.installEnvironment(root.overlay { SessionAlertContainer() }),
            in: library,
            for: test
        )
    }

    /// The open library over the fake core with `route`'s screen pushed over
    /// its grid, once the screen shows `query`; closed when `test` ends.
    static func fakeLibrary(
        _ library: FakeLibrary,
        opening route: LibraryRoute,
        showing query: HostedQuery,
        for test: HostedTestCase
    ) async throws -> HostedScreen {
        let screen = try await shownOnFakeLibrary(
            LibraryOpenScreen(
                service: library.service,
                animatesFullPlayer: false,
                opening: [route]
            ),
            in: library,
            for: test
        )
        try await screen.untilSettled("\(query) to show") {
            screen.find(query) != nil
        }
        try await screen.untilSettled()
        return screen
    }

    /// Gives the fake library a window and device preferences for this case.
    static func shownOnFakeLibrary(
        _ root: some View,
        in library: FakeLibrary,
        customize: @escaping (AnyView) -> AnyView = { $0 },
        for test: HostedTestCase
    ) async throws -> HostedScreen {
        let defaults = preferencesStore(for: test)
        test.addTeardownBlock { @MainActor in library.service.deactivateMediaControls() }
        return try await shown(
            root,
            fake: library.line,
            defaults: defaults,
            installed: {
                customize(
                    AnyView(HostedApp.installed($0, over: library.host).defaultAppStorage(defaults))
                )
            },
            for: test
        )
    }
}
